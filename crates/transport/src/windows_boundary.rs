//! The only Windows FFI boundary in this crate.
use std::{
    io, mem,
    os::windows::io::OwnedHandle,
    os::windows::io::{AsRawHandle, FromRawHandle},
    ptr,
};
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
use windows_sys::Win32::{
    Foundation::{LocalFree, ERROR_INSUFFICIENT_BUFFER, ERROR_NO_TOKEN, HANDLE},
    Security::{
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        },
        GetTokenInformation, RevertToSelf, SecurityIdentification, TokenImpersonationLevel,
        TokenUser, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
    },
    System::{
        Pipes::ImpersonateNamedPipeClient,
        Threading::{GetCurrentProcess, GetCurrentThread, OpenProcessToken, OpenThreadToken},
    },
};

struct LocalAllocation(*mut core::ffi::c_void);

impl Drop for LocalAllocation {
    fn drop(&mut self) {
        // SAFETY: The constructor sites wrap successful LocalAlloc-owned Win32 outputs.
        unsafe { LocalFree(self.0) };
    }
}

fn process_user_sid() -> io::Result<Vec<u16>> {
    let mut token = ptr::null_mut();
    // SAFETY: The process pseudo-handle is valid and the output is writable.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: OpenProcessToken succeeded and transferred ownership of this handle.
    let owned_token = unsafe { OwnedHandle::from_raw_handle(token) };
    user_sid(owned_token.as_raw_handle())
}

fn user_sid(token: HANDLE) -> io::Result<Vec<u16>> {
    let mut size = 0;
    // SAFETY: A null zero-length buffer asks Windows to return the required size.
    unsafe { GetTokenInformation(token, TokenUser, ptr::null_mut(), 0, &mut size) };
    let error = io::Error::last_os_error();
    if error.raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER as i32) {
        return Err(error);
    }
    if (size as usize) < mem::size_of::<TOKEN_USER>() || size > 4096 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid token user size",
        ));
    }
    let mut buffer = vec![0usize; (size as usize).div_ceil(mem::size_of::<usize>())];
    let mut written = 0;
    // SAFETY: The aligned buffer has at least size writable bytes.
    if unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            size,
            &mut written,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let mut sid = ptr::null_mut();
    // SAFETY: Successful TokenUser output contains a TOKEN_USER and a live SID in the buffer.
    if unsafe { ConvertSidToStringSidW((*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut sid) }
        == 0
    {
        return Err(io::Error::last_os_error());
    }
    let _sid_allocation = LocalAllocation(sid.cast());
    let mut units = Vec::new();
    // SAFETY: Windows returned a NUL-terminated string, owned until this loop completes.
    for index in 0..192 {
        let unit = unsafe { *sid.add(index) };
        if unit == 0 {
            return Ok(units);
        }
        units.push(unit);
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid token SID length",
    ))
}

pub(super) fn bind(path: &str) -> io::Result<NamedPipeServer> {
    let mut sddl: Vec<u16> = "D:P(A;;GRGW;;;".encode_utf16().collect();
    sddl.extend(process_user_sid()?);
    sddl.extend([')' as u16, 0]);
    let mut descriptor = ptr::null_mut();
    // SAFETY: SDDL is NUL-terminated and the descriptor output is writable.
    if unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            1,
            &mut descriptor,
            ptr::null_mut(),
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let _descriptor = LocalAllocation(descriptor);
    let mut attributes = SECURITY_ATTRIBUTES {
        nLength: mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor,
        bInheritHandle: 0,
    };
    // SAFETY: The attributes and descriptor stay alive throughout synchronous creation.
    unsafe {
        ServerOptions::new()
            .first_pipe_instance(true)
            .reject_remote_clients(true)
            .max_instances(1)
            .create_with_security_attributes_raw(
                path,
                (&mut attributes as *mut SECURITY_ATTRIBUTES).cast(),
            )
    }
}

struct Revert;

impl Drop for Revert {
    fn drop(&mut self) {
        // SAFETY: This guard is only created after successful impersonation on this thread.
        if unsafe { RevertToSelf() } == 0 {
            std::process::abort();
        }
    }
}

fn thread_token() -> io::Result<OwnedHandle> {
    let mut token = ptr::null_mut();
    // SAFETY: The current thread pseudo-handle and writable output are valid.
    if unsafe { OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, 1, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: Successful OpenThreadToken returns an owned handle.
    Ok(unsafe { OwnedHandle::from_raw_handle(token) })
}

pub(super) fn authorize_peer(pipe: &NamedPipeServer) -> io::Result<()> {
    let expected = process_user_sid()?;
    match thread_token() {
        Err(error) if error.raw_os_error() == Some(ERROR_NO_TOKEN as i32) => {}
        Err(error) => return Err(error),
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "thread already impersonating",
            ))
        }
    }
    // SAFETY: The connected pipe handle stays live throughout this synchronous function.
    if unsafe { ImpersonateNamedPipeClient(pipe.as_raw_handle()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let _revert = Revert;
    let token = thread_token()?;
    let mut level = 0i32;
    let mut written = 0;
    // SAFETY: The token is live and the buffer is the Win32 enum's size and alignment.
    if unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenImpersonationLevel,
            (&mut level as *mut i32).cast(),
            mem::size_of_val(&level) as u32,
            &mut written,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    if level != SecurityIdentification || user_sid(token.as_raw_handle())? != expected {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "invalid pipe peer identity",
        ));
    }
    Ok(())
}

const MAX_PROTECTED_ROOT: usize = 4096;

// Credential Manager can lose changes to distinct entries when writes/deletes
// overlap. All AgentBell processes for this account use the same OS mutex.
struct VaultLock {
    handle: OwnedHandle,
    // Windows mutex ownership belongs to a thread. Never move this guard across
    // threads or an await point, even though the underlying handle is Send.
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl Drop for VaultLock {
    fn drop(&mut self) {
        // SAFETY: Construction follows a successful wait on this same thread.
        if unsafe {
            windows_sys::Win32::System::Threading::ReleaseMutex(self.handle.as_raw_handle())
        } == 0
        {
            std::process::abort();
        }
    }
}

fn vault_lock() -> io::Result<VaultLock> {
    use windows_sys::Win32::{
        Foundation::{WAIT_ABANDONED, WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT},
        System::Threading::{
            CreateMutexExW, WaitForSingleObject, MUTEX_MODIFY_STATE, SYNCHRONIZATION_SYNCHRONIZE,
        },
    };
    match thread_token() {
        Err(error) if error.raw_os_error() == Some(ERROR_NO_TOKEN as i32) => {}
        Err(error) => return Err(error),
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "credential access while impersonating",
            ))
        }
    }
    let sid = process_user_sid()?;
    let mut name: Vec<u16> = "Global\\AgentBell-Vault-v1-".encode_utf16().collect();
    name.extend_from_slice(&sid);
    name.push(0);
    let mut sddl: Vec<u16> = "D:P(A;;0x00100001;;;".encode_utf16().collect();
    sddl.extend_from_slice(&sid);
    sddl.extend([')' as u16, 0]);
    let mut descriptor = ptr::null_mut();
    // SAFETY: Both strings are bounded, NUL-terminated; the output is writable.
    if unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            1,
            &mut descriptor,
            ptr::null_mut(),
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let _descriptor = LocalAllocation(descriptor);
    let attributes = SECURITY_ATTRIBUTES {
        nLength: mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor,
        bInheritHandle: 0,
    };
    // SAFETY: Attributes, descriptor and name remain live through this call.
    let handle = unsafe {
        CreateMutexExW(
            &attributes,
            name.as_ptr(),
            0,
            MUTEX_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE,
        )
    };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: Successful creation transfers one owned handle to us.
    let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
    // SAFETY: The handle stays open for the entire bounded wait.
    match unsafe { WaitForSingleObject(handle.as_raw_handle(), 1_000) } {
        WAIT_OBJECT_0 => Ok(VaultLock {
            handle,
            _thread: std::marker::PhantomData,
        }),
        WAIT_ABANDONED => {
            // An abandoned wait also transfers ownership. Release it but reject
            // this operation; do not assume the previous mutation completed.
            drop(VaultLock {
                handle,
                _thread: std::marker::PhantomData,
            });
            Err(io::Error::other("credential operation interrupted"))
        }
        WAIT_TIMEOUT => Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "credential store busy",
        )),
        WAIT_FAILED => Err(io::Error::last_os_error()),
        _ => Err(io::Error::other("credential lock unavailable")),
    }
}

pub(super) fn protect_root(root: &[u8; 32]) -> io::Result<Vec<u8>> {
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    if *root == [0; 32] {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid root"));
    }
    let input = CRYPT_INTEGER_BLOB {
        cbData: 32,
        pbData: root.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: DPAPI reads the input and returns a LocalFree-owned output.
    if unsafe {
        CryptProtectData(
            &input,
            ptr::null(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let _allocation = LocalAllocation(output.pbData.cast());
    if output.pbData.is_null() || !(1..=MAX_PROTECTED_ROOT).contains(&(output.cbData as usize)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid protected root",
        ));
    }
    // SAFETY: DPAPI reports the allocation length and the guard keeps it live.
    Ok(unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec())
}

pub(super) fn unprotect_root(protected: &[u8]) -> io::Result<zeroize::Zeroizing<[u8; 32]>> {
    use windows_sys::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    use zeroize::{Zeroize, Zeroizing};
    if !(1..=MAX_PROTECTED_ROOT).contains(&protected.len()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid protected root",
        ));
    }
    let input = CRYPT_INTEGER_BLOB {
        cbData: protected.len() as u32,
        pbData: protected.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: DPAPI reads the input and returns a LocalFree-owned output.
    if unsafe {
        CryptUnprotectData(
            &input,
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let _allocation = LocalAllocation(output.pbData.cast());
    if output.pbData.is_null() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "missing root"));
    }
    // SAFETY: DPAPI reports the length of its writable, exclusively owned output.
    let plain = unsafe { std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize) };
    let mut root = Zeroizing::new([0; 32]);
    if plain.len() == root.len() {
        root.copy_from_slice(plain);
    }
    plain.zeroize();
    if *root == [0; 32] {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid root"));
    }
    Ok(root)
}

pub(super) fn write_credential(target: &[u16], protected: &[u8]) -> io::Result<()> {
    use windows_sys::Win32::Security::Credentials::{
        CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
    };
    let _lock = vault_lock()?;
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: target.as_ptr().cast_mut(),
        CredentialBlobSize: protected
            .len()
            .try_into()
            .map_err(|_| io::Error::other("credential too large"))?,
        CredentialBlob: protected.as_ptr().cast_mut(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..CREDENTIALW::default()
    };
    // SAFETY: The internal caller supplies a NUL-terminated target and valid input bytes.
    if unsafe { CredWriteW(&credential, 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub(super) fn read_credential(target: &[u16]) -> io::Result<zeroize::Zeroizing<[u8; 32]>> {
    use windows_sys::Win32::Security::Credentials::{
        CredFree, CredReadW, CREDENTIALW, CRED_TYPE_GENERIC,
    };
    let _lock = vault_lock()?;

    struct Credential(*mut CREDENTIALW);
    impl Drop for Credential {
        fn drop(&mut self) {
            // SAFETY: The guard owns a successful CredReadW allocation.
            unsafe { CredFree(self.0.cast()) };
        }
    }

    let mut credential = ptr::null_mut();
    // SAFETY: The target is NUL-terminated and credential is a writable output.
    if unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut credential) } == 0 {
        return Err(io::Error::last_os_error());
    }
    if credential.is_null() {
        return Err(io::Error::other("missing credential"));
    }
    let allocation = Credential(credential);
    // SAFETY: CredReadW succeeded and the allocation remains live.
    let entry = unsafe { &*allocation.0 };
    let size = entry.CredentialBlobSize as usize;
    if entry.CredentialBlob.is_null() || !(1..=MAX_PROTECTED_ROOT).contains(&size) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid credential size",
        ));
    }
    // SAFETY: CredReadW provides size bytes and the guard owns their allocation.
    let protected = unsafe { std::slice::from_raw_parts(entry.CredentialBlob, size) };
    unprotect_root(protected)
}

pub(super) fn delete_credential(target: &[u16]) -> io::Result<()> {
    use windows_sys::Win32::{
        Foundation::ERROR_NOT_FOUND,
        Security::Credentials::{CredDeleteW, CRED_TYPE_GENERIC},
    };
    let _lock = vault_lock()?;
    // SAFETY: The target points to the internal NUL-terminated UTF-16 key.
    if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(ERROR_NOT_FOUND as i32) {
            return Err(error);
        }
    }
    Ok(())
}

fn file_name(path: &std::path::Path) -> io::Result<Vec<u16>> {
    use std::os::windows::ffi::OsStrExt;
    let mut name: Vec<u16> = path.as_os_str().encode_wide().collect();
    if name.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid file name",
        ));
    }
    name.push(0);
    Ok(name)
}

/// Create a private artifact, or open the persistent exclusive lock file. The
/// safe caller validates local paths and checks the returned handle's metadata.
pub(super) fn private_file(path: &std::path::Path, lock: bool) -> io::Result<std::fs::File> {
    use windows_sys::Win32::{
        Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE},
        Storage::FileSystem::{
            CreateFileW, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_OPEN_REPARSE_POINT,
            OPEN_ALWAYS,
        },
    };
    match thread_token() {
        Err(error) if error.raw_os_error() == Some(ERROR_NO_TOKEN as i32) => {}
        Err(error) => return Err(error),
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "file access while impersonating",
            ))
        }
    }
    let name = file_name(path)?;
    let mut sddl: Vec<u16> = "D:P(A;;FA;;;".encode_utf16().collect();
    sddl.extend(process_user_sid()?);
    sddl.extend([')' as u16, 0]);
    let mut descriptor = ptr::null_mut();
    // SAFETY: The SDDL is NUL-terminated and the output is writable.
    if unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            1,
            &mut descriptor,
            ptr::null_mut(),
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let _descriptor = LocalAllocation(descriptor);
    let attributes = SECURITY_ATTRIBUTES {
        nLength: mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor,
        bInheritHandle: 0,
    };
    // SAFETY: All inputs remain live. CREATE_NEW never replaces an existing
    // artifact. OPEN_ALWAYS is used only for the zero-content lock file.
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            &attributes,
            if lock { OPEN_ALWAYS } else { CREATE_NEW },
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
            ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: A successful call returns an exclusively owned file handle.
    Ok(std::fs::File::from(unsafe {
        OwnedHandle::from_raw_handle(handle)
    }))
}

/// Same-directory rename/replacement. Never ignore ACL merge errors, permit a
/// cross-volume copy fallback, or schedule work for the next reboot.
pub(super) fn replace_file(
    target: &std::path::Path,
    staged: &std::path::Path,
    exists: bool,
) -> io::Result<()> {
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, ReplaceFileW, MOVEFILE_WRITE_THROUGH,
    };
    let target = file_name(target)?;
    let staged = file_name(staged)?;
    // SAFETY: Both names are NUL-terminated and remain live. Optional pointers
    // are null; no ignored ACL/merge error flags are supplied.
    let result = unsafe {
        if exists {
            ReplaceFileW(
                target.as_ptr(),
                staged.as_ptr(),
                ptr::null(),
                0,
                ptr::null(),
                ptr::null(),
            )
        } else {
            MoveFileExW(staged.as_ptr(), target.as_ptr(), MOVEFILE_WRITE_THROUGH)
        }
    };
    if result == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
