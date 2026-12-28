use std::{
    ffi::{CStr, CString, OsStr, c_char, c_int, c_void},
    os::unix::ffi::OsStrExt,
    path::PathBuf,
    ptr,
    sync::atomic::{AtomicBool, Ordering},
};

use anyhow::{Result, bail};
use bluecrafting_server::Input;

unsafe extern "C" {
    fn bc_guard_quit(view: *mut c_void, check: *const c_char);
    fn bc_request_quit();
    fn bc_reopen() -> bool;
    fn bc_pick(
        kind: c_int,
        version: *const c_char,
        context: *const c_void,
        cancelled: extern "C" fn(*const c_void) -> bool,
        result: *mut *mut c_char,
    ) -> c_int;
    fn bc_alert(title: *const c_char, detail: *const c_char);
    fn free(ptr: *mut c_void);
}

pub fn guard_quit(window: &tauri::WebviewWindow, check: &str) -> Result<()> {
    let check = CString::new(check)?;
    window.with_webview(move |webview| {
        // safety: on the main thread, AppKit copies the script and takes a weak reference
        unsafe { bc_guard_quit(webview.inner().cast(), check.as_ptr()) };
    })?;
    Ok(())
}

pub fn request_quit() {
    // safety: the handler schedules the quit on AppKit's main queue
    unsafe { bc_request_quit() }
}

pub fn reopen() -> bool {
    // safety: called on the app thread after WebKit reports a terminated page
    unsafe { bc_reopen() }
}

extern "C" fn cancelled(context: *const c_void) -> bool {
    // safety: pick keeps the flag borrowed until the sheet ends and its timer is invalidated
    unsafe { (*context.cast::<AtomicBool>()).load(Ordering::Relaxed) }
}

pub fn pick(input: Input, stop: &AtomicBool) -> Result<Option<PathBuf>> {
    let (kind, version) = match input {
        Input::World => (0, ""),
        Input::Client(version) => (1, version.id()),
        Input::Library => (2, ""),
    };
    let version = CString::new(version)?;
    let mut result = ptr::null_mut();
    // safety: the arguments live through the synchronous wait for AppKit's completion handler
    let response = unsafe {
        bc_pick(
            kind,
            version.as_ptr(),
            ptr::from_ref(stop).cast(),
            cancelled,
            &mut result,
        )
    };
    match response {
        0 => Ok(None),
        1 if !result.is_null() => {
            // safety: a successful selection returns a single owned, nul-terminated copy from strdup
            let bytes = unsafe { CStr::from_ptr(result) }.to_bytes();
            let path = PathBuf::from(OsStr::from_bytes(bytes));
            unsafe { free(result.cast()) };
            Ok(Some(path))
        }
        _ => bail!("Cannot open the file chooser. Close any open dialog and try again."),
    }
}

pub fn alert(title: &str, detail: &str) {
    let title = CString::new(title.replace('\0', "")).unwrap();
    let detail = CString::new(detail.replace('\0', "")).unwrap();
    // safety: called on the app thread with strings valid until the dialog returns
    unsafe { bc_alert(title.as_ptr(), detail.as_ptr()) }
}
