//! The only Windows FFI boundary in this crate.
use std::{io, mem, os::windows::io::FromRawHandle, os::windows::io::OwnedHandle, ptr};
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
use windows_sys::Win32::{
    Foundation::{LocalFree, ERROR_INSUFFICIENT_BUFFER},
    Security::{
        Authorization::{ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW},
        GetTokenInformation, TokenUser, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
    },
    System::Threading::{GetCurrentProcess, OpenProcessToken},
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
    let _owned_token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut size = 0;
    // SAFETY: A null zero-length buffer asks Windows to return the required size.
    unsafe { GetTokenInformation(token, TokenUser, ptr::null_mut(), 0, &mut size) };
    let error = io::Error::last_os_error();
    if error.raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER as i32) {
        return Err(error);
    }
    if (size as usize) < mem::size_of::<TOKEN_USER>() || size > 4096 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid token user size"));
    }
    let mut buffer = vec![0usize; (size as usize).div_ceil(mem::size_of::<usize>())];
    let mut written = 0;
    // SAFETY: The aligned buffer has at least size writable bytes.
    if unsafe { GetTokenInformation(token, TokenUser, buffer.as_mut_ptr().cast(), size, &mut written) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut sid = ptr::null_mut();
    // SAFETY: Successful TokenUser output contains a TOKEN_USER and a live SID in the buffer.
    if unsafe { ConvertSidToStringSidW((*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut sid) } == 0 {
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
    Err(io::Error::new(io::ErrorKind::InvalidData, "invalid token SID length"))
}

pub(super) fn bind(path: &str) -> io::Result<NamedPipeServer> {
    let mut sddl: Vec<u16> = "D:P(A;;GRGW;;;".encode_utf16().collect();
    sddl.extend(process_user_sid()?);
    sddl.extend([')' as u16, 0]);
    let mut descriptor = ptr::null_mut();
    // SAFETY: SDDL is NUL-terminated and the descriptor output is writable.
    if unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), 1, &mut descriptor, ptr::null_mut()) } == 0 {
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
            .create_with_security_attributes_raw(path, (&mut attributes as *mut SECURITY_ATTRIBUTES).cast())
    }
}
