#![cfg(windows)]

use agentbell_transport::{keys::nonce, windows, windows_credentials::Integration};
use std::{fs, path::PathBuf, process::Command, time::Duration};
use tokio::net::windows::named_pipe::ClientOptions;

// Privileged fixture only: CI explicitly selects this test on its disposable
// Windows VM. Ordinary cargo test never creates local Windows accounts.
const ACCOUNT_PROBE: &str = r#"
$ErrorActionPreference = 'Stop'
$account = $null; $directory = $null; $process = $null; $ok = $false; $stage = 'create-account'
try {
    $name = 'abtest_' + $env:AGENTBELL_TEST_INSTANCE.Substring(0, 8)
    $secret = ConvertTo-SecureString (([guid]::NewGuid().ToString('N')) + 'aA!9') -AsPlainText -Force
    $account = New-LocalUser -Name $name -Password $secret -AccountNeverExpires
    Add-LocalGroupMember -SID 'S-1-5-32-545' -Member $account
    $stage = 'prepare-helper'
    $directory = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ('AgentBell-peer-' + $env:AGENTBELL_TEST_INSTANCE))
    $destination = Join-Path $directory.FullName ('agentbell-probe-' + $env:AGENTBELL_TEST_INSTANCE + '-' + $name + '.exe')
    Copy-Item -LiteralPath $env:AGENTBELL_TEST_HELPER -Destination $destination
    $blob = [IO.Path]::ChangeExtension($destination, 'dpapi')
    Copy-Item -LiteralPath $env:AGENTBELL_TEST_WRAPPED_ROOT -Destination $blob
    $stage = 'grant-helper-read'
    foreach ($path in @($directory.FullName, $destination, $blob)) {
        $acl = Get-Acl -LiteralPath $path
        $rule = New-Object System.Security.AccessControl.FileSystemAccessRule($account.SID, 'ReadAndExecute', 'Allow')
        $acl.AddAccessRule($rule)
        Set-Acl -LiteralPath $path -AclObject $acl
    }
    $stage = 'launch-peer'
    $start = New-Object System.Diagnostics.ProcessStartInfo
    $start.FileName = $destination
    $start.Arguments = '--ignored --exact other_account_pipe_probe'
    $start.WorkingDirectory = $directory.FullName
    $start.UseShellExecute = $false
    $start.UserName = $name
    $start.Domain = $env:COMPUTERNAME
    $start.Password = $secret
    $start.LoadUserProfile = $false
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $process = New-Object System.Diagnostics.Process
    $process.StartInfo = $start
    if (-not $process.Start()) { throw 'Peer start failed' }
    $stage = 'wait-peer'
    if (-not $process.WaitForExit(15000)) { throw 'Peer deadline' }
    if ($process.ExitCode -ne 0) {
        Write-Output $process.StandardOutput.ReadToEnd()
        Write-Output $process.StandardError.ReadToEnd()
        throw 'Peer assertions failed'
    }
    $ok = $true
} catch { Write-Output ('probe-stage=' + $stage + '; error-type=' + $_.Exception.GetType().Name) }
finally {
    if ($process -and -not $process.HasExited) { $process.Kill(); $process.WaitForExit(5000) | Out-Null }
    if ($process) { $process.Dispose() }
    if ($account) {
        try { Remove-LocalUser -SID $account.SID -ErrorAction Stop }
        catch { $ok = $false; Write-Output 'account cleanup failed' }
    }
    if ($directory) {
        try { Remove-Item -LiteralPath $directory.FullName -Recurse -Force -ErrorAction Stop }
        catch { $ok = $false; Write-Output 'helper cleanup failed' }
    }
}
if (-not $ok) { exit 1 }
"#;

struct Fixture {
    instance: String,
    directory: PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Integration::CodexCli.revoke(&self.instance);
        let _ = fs::remove_dir_all(&self.directory);
    }
}

#[tokio::test]
#[ignore = "Creates a temporary Windows account; explicitly selected only on a disposable elevated CI VM"]
async fn different_account_cannot_open_pipe_or_unwrap_root() {
    let instance: String = nonce().unwrap()[..16]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let directory = std::env::temp_dir().join(format!("agentbell-peer-root-{instance}"));
    fs::create_dir(&directory).unwrap();
    let fixture = Fixture {
        instance,
        directory,
    };
    Integration::CodexCli.rotate(&fixture.instance).unwrap();
    let root = Integration::CodexCli.load(&fixture.instance).unwrap();
    let protected = fixture.directory.join("root.dpapi");
    fs::write(&protected, windows::protect_root(&root).unwrap()).unwrap();
    let pipe = windows::bind_local(&fixture.instance).unwrap();
    let same_user = ClientOptions::new()
        .open(format!(r"\\.\pipe\AgentBell-{}", fixture.instance))
        .unwrap();
    pipe.connect().await.unwrap();
    drop(same_user);
    pipe.disconnect().unwrap();
    let public_instance = fixture.instance.clone();
    let child = tokio::task::spawn_blocking(move || {
        Command::new("powershell.exe")
            .env_remove("PSModulePath")
            .args(["-NoProfile", "-NonInteractive", "-Command", ACCOUNT_PROBE])
            .env("AGENTBELL_TEST_INSTANCE", public_instance)
            .env("AGENTBELL_TEST_HELPER", std::env::current_exe().unwrap())
            .env("AGENTBELL_TEST_WRAPPED_ROOT", protected)
            .output()
            .unwrap()
    });
    let output = tokio::time::timeout(Duration::from_secs(45), async {
        tokio::select! {
            output = child => output.unwrap(),
            result = pipe.connect() => panic!("unexpected cross-account connection: {result:?}"),
        }
    })
    .await
    .expect("account fixture deadline");
    assert!(
        output.status.success(),
        "cross-account fixture failed: {} {}",
        String::from_utf8_lossy(&output.stdout[..output.stdout.len().min(2048)]),
        String::from_utf8_lossy(&output.stderr[..output.stderr.len().min(1024)])
    );
}

#[tokio::test]
#[ignore = "Only executed inside the temporary-account child process"]
async fn other_account_pipe_probe() {
    let executable = std::env::current_exe().unwrap();
    let identity = executable
        .file_stem()
        .unwrap()
        .to_str()
        .unwrap()
        .strip_prefix("agentbell-probe-")
        .expect("isolated helper name");
    let (instance, expected_user) = identity.split_once('-').expect("isolated identity");
    let whoami = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32/whoami.exe");
    let identity = Command::new(whoami).output().unwrap();
    assert!(identity.status.success());
    assert!(
        String::from_utf8_lossy(&identity.stdout)
            .trim()
            .to_ascii_lowercase()
            .ends_with(&format!("\\{expected_user}")),
        "probe did not change Windows account"
    );
    let result = ClientOptions::new().open(format!(r"\\.\pipe\AgentBell-{instance}"));
    assert_eq!(result.unwrap_err().raw_os_error(), Some(5)); // ERROR_ACCESS_DENIED
    assert!(
        Integration::CodexCli.load(instance).is_err(),
        "another account's credential was readable"
    );
    let wrapped = fs::read(executable.with_extension("dpapi")).unwrap();
    assert!(
        windows::unprotect_root(&wrapped).is_err(),
        "another account's DPAPI root was readable"
    );
}
