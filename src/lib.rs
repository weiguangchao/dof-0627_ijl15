#[cfg(any(windows, test))]
mod auto_pickup;
mod config;
#[cfg(windows)]
mod crash;
pub mod exports;
#[cfg(windows)]
mod log;
#[cfg(windows)]
mod memory;
#[cfg(any(windows, test))]
mod message;
#[cfg(any(windows, test))]
mod npk;
#[cfg(any(windows, test))]
mod overlay;
#[cfg(windows)]
mod patches;
#[cfg(any(windows, test))]
mod rapid_fire;
#[cfg(any(windows, test))]
mod text;

#[cfg(windows)]
mod entry {
    use std::ffi::c_void;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};

    use windows_sys::Win32::Foundation::{BOOL, HMODULE, MAX_PATH, TRUE};
    use windows_sys::Win32::System::LibraryLoader::{
        DisableThreadLibraryCalls, GetModuleFileNameW,
    };
    use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;

    use crate::{auto_pickup, config, crash, log, message, overlay, patches, rapid_fire, text};

    static INITIALIZED: AtomicBool = AtomicBool::new(false);

    fn module_dir(module: HMODULE) -> Option<PathBuf> {
        let mut buf = [0u16; MAX_PATH as usize];
        // SAFETY: `buf` is a valid writable UTF-16 buffer of length `buf.len()`.
        let len = unsafe { GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) };
        if len == 0 || (len as usize) >= buf.len() {
            return None;
        }
        let path = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
        path.parent().map(PathBuf::from)
    }

    fn init_once(module: HMODULE) {
        if INITIALIZED.swap(true, Ordering::AcqRel) {
            return;
        }

        let base_dir = module_dir(module).unwrap_or_else(|| PathBuf::from("."));
        log::init(&base_dir);
        crash::install();
        log::info(&format!("ijl15 attached in {}", base_dir.display()));

        match config::load_server_host(&base_dir) {
            Ok(host) => {
                log::info(&format!("server host loaded: {host}"));
                patches::apply_all(&host);
            }
            Err(err) => {
                log::info(&format!(
                    "server host not configured ({err}); skipping hosts redirect"
                ));
                patches::apply_without_hosts();
            }
        }

        let rapid_fire_cfg = config::load_rapid_fire_config(&base_dir);
        rapid_fire::install(&base_dir, &rapid_fire_cfg);
        auto_pickup::install(&base_dir, &config::load_auto_pickup_config(&base_dir));
        overlay::install(&base_dir);
        message::install();
        text::install();
    }

    #[unsafe(no_mangle)]
    extern "system" fn DllMain(
        hinst_dll: HMODULE,
        fdw_reason: u32,
        _lpv_reserved: *mut c_void,
    ) -> BOOL {
        if fdw_reason == DLL_PROCESS_ATTACH {
            // SAFETY: `hinst_dll` is the valid module handle passed by the Windows loader.
            unsafe {
                DisableThreadLibraryCalls(hinst_dll);
            }
            init_once(hinst_dll);
        }
        TRUE
    }
}
