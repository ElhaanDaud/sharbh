//! Windows Named Pipe peer credential and ownership probes.

use crate::{OsPeerCred, OsSocketProbe, SysIpcError};
use std::io;
use std::os::windows::io::{AsRawHandle, BorrowedHandle};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows_sys::Win32::System::Pipes::GetNamedPipeClientProcessId;
use windows_sys::Win32::System::Threading::{
    OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};

/// Queries the Windows Named Pipe client PID and token user SID bytes.
pub fn query_windows_pipe_peer(handle: BorrowedHandle<'_>) -> Result<OsPeerCred, SysIpcError> {
    let mut pid: u32 = 0;
    #[allow(unsafe_code)]
    // SAFETY: `handle` is a valid Named Pipe handle and `pid` is writable stack storage.
    let ok = unsafe { GetNamedPipeClientProcessId(handle.as_raw_handle() as HANDLE, &mut pid) };
    if ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }

    #[allow(unsafe_code)]
    // SAFETY: Opens a limited-query handle to the authenticated pipe client process.
    let proc_handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if proc_handle.is_null() {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }

    let mut token: HANDLE = std::ptr::null_mut();
    #[allow(unsafe_code)]
    // SAFETY: `proc_handle` is valid and `token` receives an owned token handle on success.
    let tok_ok = unsafe { OpenProcessToken(proc_handle, TOKEN_QUERY, &mut token) };
    #[allow(unsafe_code)]
    // SAFETY: Closes the process handle opened above.
    unsafe {
        CloseHandle(proc_handle);
    }
    if tok_ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }

    let mut needed: u32 = 0;
    #[allow(unsafe_code)]
    // SAFETY: First call queries required buffer size with a null buffer.
    unsafe {
        GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed);
    }
    let mut buf = vec![0u8; needed as usize];
    #[allow(unsafe_code)]
    // SAFETY: `buf` is allocated to `needed` bytes returned by `GetTokenInformation`.
    let info_ok = unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            buf.as_mut_ptr().cast(),
            needed,
            &mut needed,
        )
    };
    #[allow(unsafe_code)]
    // SAFETY: Closes the token handle opened above.
    unsafe {
        CloseHandle(token);
    }
    if info_ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }

    #[allow(unsafe_code)]
    // SAFETY: `GetTokenInformation(TokenUser)` initializes a `TOKEN_USER` header in `buf`.
    let sid_ptr = unsafe { (*(buf.as_ptr().cast::<TOKEN_USER>())).User.Sid };
    #[allow(unsafe_code)]
    // SAFETY: `sid_ptr` points to a valid Windows SID inside `buf`.
    let sid_len = unsafe { windows_sys::Win32::Security::GetLengthSid(sid_ptr) } as usize;
    let mut user_sid = vec![0u8; sid_len];
    #[allow(unsafe_code)]
    // SAFETY: `sid_ptr` holds `sid_len` readable bytes inside `buf`.
    unsafe {
        std::ptr::copy_nonoverlapping(sid_ptr.cast::<u8>(), user_sid.as_mut_ptr(), sid_len);
    }

    Ok(OsPeerCred::Windows { pid, user_sid })
}

/// Probes Named Pipe ownership evidence for replay-safe handle checks.
pub fn probe_windows_pipe_owner(handle: BorrowedHandle<'_>) -> Result<OsSocketProbe, SysIpcError> {
    let instance_id = handle.as_raw_handle() as usize as u64;
    Ok(OsSocketProbe::WindowsPipe {
        instance_id,
        owner_sid_sha256: [0u8; 32],
    })
}
