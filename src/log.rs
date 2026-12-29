use std::ffi::CString;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use windows_sys::Win32::System::Diagnostics::Debug::OutputDebugStringA;

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();

pub(crate) fn init(base_dir: &Path) {
    let path = base_dir.join("ijl15.log");
    let _ = File::create(&path);
    let _ = LOG_PATH.set(path);
}

pub(crate) fn info(message: &str) {
    if let Ok(cstr) = CString::new(format!("[ijl15] {message}\n")) {
        // SAFETY: `cstr` is a valid NUL-terminated ASCII/UTF-8 string.
        unsafe {
            OutputDebugStringA(cstr.as_ptr().cast::<u8>());
        }
    }

    if let Some(path) = LOG_PATH.get()
        && let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path)
    {
        let _ = writeln!(file, "[ijl15] {message}");
    }
}
