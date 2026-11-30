#![cfg(windows)]

use agentbell_adapters::install_plan::{InstallPlan, Target};
use agentbell_transport::{
    keys::nonce,
    windows_installation::{State, Transaction},
};
use std::{
    fs::{self, OpenOptions},
    os::windows::fs::OpenOptionsExt,
    path::PathBuf,
    process::Command,
};

const INSTANCE: &str = "0123456789abcdef0123456789abcdef";
const EXE: &str = "C:/AgentBell/agentbell-hook.exe";
const ORIGINAL: &[u8] = b"{ \"description\": \"personal\", \"hooks\": {\"Stop\": []} }\r\n";

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let id: String = nonce().unwrap()[..16]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let path = std::env::temp_dir().join(format!("agentbell install {id}"));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn config(&self) -> PathBuf {
        self.0.join("hooks.json")
    }
    fn artifact(&self, id: &str, suffix: &str) -> PathBuf {
        self.0.join(format!("hooks.json.agentbell-{id}.{suffix}"))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn plan(before: Option<&[u8]>) -> InstallPlan {
    InstallPlan::new(before, Target::CodexCli, INSTANCE, EXE).unwrap()
}

fn acl(path: &std::path::Path, private: bool) -> Vec<u8> {
    let script = if private {
        "$a = Get-Acl -LiteralPath $env:AGENTBELL_TEST_CONFIG_PATH; $s = [Security.Principal.WindowsIdentity]::GetCurrent().User; $r = @($a.GetAccessRules($true,$true,[Security.Principal.SecurityIdentifier])); if (-not $a.AreAccessRulesProtected) { exit 11 }; if ($r.Count -ne 1) { exit 12 }; if (-not $r[0].IdentityReference.Equals($s)) { exit 13 }; if ($r[0].AccessControlType -ne [Security.AccessControl.AccessControlType]::Allow) { exit 14 }; if ($r[0].FileSystemRights -ne [Security.AccessControl.FileSystemRights]::FullControl) { exit 15 }"
    } else {
        "$a = Get-Acl -LiteralPath $env:AGENTBELL_TEST_CONFIG_PATH; $r = @($a.GetAccessRules($true,$true,[Security.Principal.SecurityIdentifier])); if (@($r | Where-Object { $_.AccessControlType -ne [Security.AccessControl.AccessControlType]::Allow }).Count) { exit 16 }; $a.AreAccessRulesProtected; $r | ForEach-Object { $_.IdentityReference.Value + '|' + [int]$_.FileSystemRights } | Sort-Object -Unique"
    };
    let output = Command::new("powershell.exe")
        .env_remove("PSModulePath")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("AGENTBELL_TEST_CONFIG_PATH", path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "ACL verification failed at check {:?}: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr[..output.stderr.len().min(1024)])
    );
    output.stdout
}

#[test]
fn existing_configuration_restores_exact_bytes_after_reopen_and_preserves_acl() {
    let fixture = Fixture::new();
    fs::write(fixture.config(), ORIGINAL).unwrap();
    let before_acl = acl(&fixture.config(), false);
    let plan = plan(Some(ORIGINAL));
    let transaction = Transaction::prepare(&fixture.config(), &plan).unwrap();
    assert_eq!(transaction.state().unwrap(), State::Original);
    assert!(fs::read(fixture.config()).unwrap() == ORIGINAL);
    for suffix in ["before", "after", "receipt"] {
        acl(&fixture.artifact(transaction.id(), suffix), true);
    }
    transaction.commit().unwrap();
    transaction.commit().unwrap();
    assert!(fs::read(fixture.config()).unwrap() == plan.preview());
    assert_eq!(acl(&fixture.config(), false), before_acl);
    let recovered = Transaction::open(&fixture.config(), transaction.id()).unwrap();
    assert_eq!(recovered.state().unwrap(), State::Applied);
    recovered.rollback().unwrap();
    recovered.rollback().unwrap();
    assert!(fs::read(fixture.config()).unwrap() == ORIGINAL);
    assert_eq!(acl(&fixture.config(), false), before_acl);
}

#[test]
fn replacement_preserves_a_protected_single_user_acl() {
    let fixture = Fixture::new();
    // Create an existing file with the production protected, single-user DACL.
    let initial = plan(None);
    Transaction::prepare(&fixture.config(), &initial)
        .unwrap()
        .commit()
        .unwrap();
    acl(&fixture.config(), true);
    let next = InstallPlan::new(
        Some(initial.preview()),
        Target::CodexCli,
        "fedcba9876543210fedcba9876543210",
        EXE,
    )
    .unwrap();
    let transaction = Transaction::prepare(&fixture.config(), &next).unwrap();
    transaction.commit().unwrap();
    acl(&fixture.config(), true);
    assert!(fs::read(fixture.config()).unwrap() == next.preview());
    transaction.rollback().unwrap();
    acl(&fixture.config(), true);
    assert!(fs::read(fixture.config()).unwrap() == initial.preview());
}

#[test]
fn newly_created_configuration_rolls_back_to_absence_without_discarding_backup() {
    let fixture = Fixture::new();
    let plan = plan(None);
    let transaction = Transaction::prepare(&fixture.config(), &plan).unwrap();
    assert!(!fixture.config().exists());
    transaction.commit().unwrap();
    acl(&fixture.config(), true);
    Transaction::open(&fixture.config(), transaction.id())
        .unwrap()
        .rollback()
        .unwrap();
    assert!(!fixture.config().exists());
    assert!(fs::read(fixture.artifact(transaction.id(), "removed")).unwrap() == plan.preview());
    // Reapplying the same reviewed receipt remains reversible.
    transaction.commit().unwrap();
    transaction.rollback().unwrap();
    assert!(!fixture.config().exists());
}

#[test]
fn later_edits_block_commit_and_rollback() {
    let fixture = Fixture::new();
    fs::write(fixture.config(), ORIGINAL).unwrap();
    let plan = plan(Some(ORIGINAL));
    let transaction = Transaction::prepare(&fixture.config(), &plan).unwrap();
    let edited = b"{\"description\":\"later user edit\"}";
    fs::write(fixture.config(), edited).unwrap();
    assert_eq!(transaction.state().unwrap(), State::Conflict);
    assert!(transaction.commit().is_err());
    assert!(fs::read(fixture.config()).unwrap() == edited);
    fs::write(fixture.config(), ORIGINAL).unwrap();
    transaction.commit().unwrap();
    fs::write(fixture.config(), edited).unwrap();
    assert!(transaction.rollback().is_err());
    assert!(fs::read(fixture.config()).unwrap() == edited);
}

#[test]
fn stale_preview_and_competing_installs_fail_without_overwriting() {
    let fixture = Fixture::new();
    let plan = plan(None);
    fs::write(fixture.config(), ORIGINAL).unwrap();
    assert!(Transaction::prepare(&fixture.config(), &plan).is_err());
    let first_plan = self::plan(Some(ORIGINAL));
    let second_plan = InstallPlan::new(
        Some(ORIGINAL),
        Target::CodexCli,
        "fedcba9876543210fedcba9876543210",
        EXE,
    )
    .unwrap();
    let first = Transaction::prepare(&fixture.config(), &first_plan).unwrap();
    let second = Transaction::prepare(&fixture.config(), &second_plan).unwrap();
    first.commit().unwrap();
    assert!(second.commit().is_err());
    assert!(fs::read(fixture.config()).unwrap() == first_plan.preview());
}

#[test]
fn tampered_backups_stages_and_receipts_fail_closed() {
    for suffix in ["before", "after", "receipt", "apply-stage"] {
        let fixture = Fixture::new();
        fs::write(fixture.config(), ORIGINAL).unwrap();
        let transaction = Transaction::prepare(&fixture.config(), &plan(Some(ORIGINAL))).unwrap();
        fs::write(fixture.artifact(transaction.id(), suffix), b"tampered").unwrap();
        assert!(transaction.commit().is_err());
        assert!(fs::read(fixture.config()).unwrap() == ORIGINAL);
    }
    let fixture = Fixture::new();
    fs::write(fixture.config(), ORIGINAL).unwrap();
    let plan = plan(Some(ORIGINAL));
    let transaction = Transaction::prepare(&fixture.config(), &plan).unwrap();
    transaction.commit().unwrap();
    fs::write(fixture.artifact(transaction.id(), "before"), b"tampered").unwrap();
    assert!(transaction.rollback().is_err());
    assert!(fs::read(fixture.config()).unwrap() == plan.preview());
}

#[test]
fn receipts_cannot_be_reused_for_other_paths_and_ids_cannot_traverse() {
    let first = Fixture::new();
    let second = Fixture::new();
    let transaction = Transaction::prepare(&first.config(), &plan(None)).unwrap();
    for suffix in ["after", "receipt"] {
        fs::copy(
            first.artifact(transaction.id(), suffix),
            second.artifact(transaction.id(), suffix),
        )
        .unwrap();
    }
    assert!(Transaction::open(&second.config(), transaction.id()).is_err());
    assert!(Transaction::open(&first.config(), "../receipt").is_err());
    assert!(Transaction::prepare(&PathBuf::from("hooks.json"), &plan(None)).is_err());
    assert!(Transaction::prepare(&first.0.join("other.json"), &plan(None)).is_err());
}

#[test]
fn exclusive_file_and_writer_locks_leave_configuration_intact() {
    let fixture = Fixture::new();
    fs::write(fixture.config(), ORIGINAL).unwrap();
    let transaction = Transaction::prepare(&fixture.config(), &plan(Some(ORIGINAL))).unwrap();
    let guard = OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(fixture.config())
        .unwrap();
    assert!(transaction.commit().is_err());
    drop(guard);
    assert!(fs::read(fixture.config()).unwrap() == ORIGINAL);
    let lock = OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(fixture.0.join("hooks.json.agentbell.lock"))
        .unwrap();
    assert!(transaction.commit().is_err());
    drop(lock);
    transaction.commit().unwrap();
    transaction.rollback().unwrap();
    assert!(fs::read(fixture.config()).unwrap() == ORIGINAL);
}

#[test]
fn prepared_receipt_and_complete_staging_file_resume_after_restart() {
    let fixture = Fixture::new();
    let plan = plan(None);
    let transaction = Transaction::prepare(&fixture.config(), &plan).unwrap();
    let id = transaction.id().to_owned();
    // Simulate interruption after staging but before the atomic rename.
    fs::write(fixture.artifact(&id, "apply-stage"), plan.preview()).unwrap();
    drop(transaction);
    let recovered = Transaction::open(&fixture.config(), &id).unwrap();
    assert_eq!(recovered.state().unwrap(), State::Original);
    recovered.commit().unwrap();
    assert_eq!(recovered.state().unwrap(), State::Applied);
    acl(&fixture.config(), true);
    assert!(fs::read(fixture.config()).unwrap() == plan.preview());
    recovered.rollback().unwrap();
}

#[test]
fn directory_junctions_cannot_redirect_an_installation() {
    let fixture = Fixture::new();
    let destination = Fixture::new();
    let junction = fixture.0.join("redirect");
    let output = Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-Command",
        "New-Item -ItemType Junction -Path $env:AGENTBELL_TEST_LINK -Target $env:AGENTBELL_TEST_DESTINATION -ErrorAction Stop | Out-Null"])
        .env("AGENTBELL_TEST_LINK", &junction).env("AGENTBELL_TEST_DESTINATION", &destination.0)
        .output().unwrap();
    assert!(output.status.success(), "junction fixture creation failed");
    assert!(Transaction::prepare(&junction.join("hooks.json"), &plan(None)).is_err());
    assert!(!destination.config().exists());
    fs::remove_dir(junction).unwrap();
}
