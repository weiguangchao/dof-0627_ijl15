use std::cell::UnsafeCell;

use crate::config::MAX_HOST_LEN;
use crate::log;
use crate::memory::{PatchStatus, is_patched, verify_and_patch};

struct HostBuffer(UnsafeCell<[u8; MAX_HOST_LEN + 1]>);

// SAFETY: `SERVER_HOST_BUF` is written exactly once during `DLL_PROCESS_ATTACH`
// before `DNF.exe`'s entry point runs, and is read-only thereafter.
unsafe impl Sync for HostBuffer {}

static SERVER_HOST_BUF: HostBuffer = HostBuffer(UnsafeCell::new([0u8; MAX_HOST_LEN + 1]));

struct StaticPatch {
    name: &'static str,
    address: usize,
    expected: &'static [u8],
    replacement: &'static [u8],
}

/// Essential 0627 (`1.180.2.1`) patches for `花枝(sartsky)` `DNF.exe`.
const ESSENTIAL_PATCHES: &[StaticPatch] = &[
    // The desktop manager stores this mode for both construction and destruction.
    // Modes 0..=2 act on other windows. Mode 3 takes both default branches, keeping
    // normal object initialization and cleanup. Check the object address as well.
    StaticPatch {
        name: "preserve_desktop_windows",
        address: 0x014E_EA20,
        expected: &[0x6A, 0x01, 0xB9, 0x1C, 0xE3, 0xA5, 0x01],
        replacement: &[0x6A, 0x03, 0xB9, 0x1C, 0xE3, 0xA5, 0x01],
    },
    // Bypass `_IsNonwritableInCurrentImage` check around `_FPinit` (`0x013CC631`) in MSVC CRT `_cinit`.
    // Without this, entering a dungeon terminates with exit code 255 (R6002 floating point support not loaded).
    StaticPatch {
        name: "crt_startup_bypass",
        address: 0x013D_21BE,
        expected: &[0x74, 0x0A],
        replacement: &[0x90, 0x90],
    },
    // Restore original `ret 8` (`C2 08 00`) at the end of channel-connect function `0x01127CE0`.
    // `花枝(sartsky)` `DNF.exe` replaced it with `C3 90 90` as an anti-theft trap, causing an 8-byte
    // stack corruption crash (`0x010EE0AD`) immediately upon entering any channel.
    StaticPatch {
        name: "fix_channel_connect_ret",
        address: 0x0112_7D5B,
        expected: &[0xC3, 0x90, 0x90],
        replacement: &[0xC2, 0x08, 0x00],
    },
    // Restore original code overwritten by unpacked VM stub jumps into 0x020DFxxx.
    StaticPatch {
        name: "restore_buffer_check",
        address: 0x0112_7D8F,
        expected: &[0xE9, 0xC9, 0x7C, 0xFB, 0x00, 0x00, 0x00],
        replacement: &[0x83, 0xBE, 0x60, 0xC2, 0x2B, 0x00, 0x00],
    },
    StaticPatch {
        name: "fix_memory_overflow_1",
        address: 0x0074_4CD0,
        expected: &[0xE9, 0xC5, 0xA6, 0x99, 0x01, 0xB6, 0xAE, 0x01],
        replacement: &[0x55, 0x8B, 0xEC, 0xA1, 0xE4, 0xB6, 0xAE, 0x01],
    },
    StaticPatch {
        name: "fix_memory_overflow_2",
        address: 0x0110_F07F,
        expected: &[0xE9, 0x59, 0x04, 0xFD, 0x00, 0x01],
        replacement: &[0x8B, 0x0D, 0x4C, 0xFB, 0xA5, 0x01],
    },
    StaticPatch {
        name: "fix_dungeon_vm",
        address: 0x0050_BAF5,
        expected: &[0xE9, 0xB6, 0x38, 0xBD, 0x01],
        replacement: &[0x68, 0xC9, 0x9A, 0x40, 0x01],
    },
    // Skip Taiwan IME setup & prevent IME freeze on Simplified Chinese Windows.
    StaticPatch {
        name: "skip_tw_ime",
        address: 0x011C_555B,
        expected: &[0x75, 0x1D],
        replacement: &[0xEB, 0x1D],
    },
    StaticPatch {
        name: "fix_ime_freeze",
        address: 0x011D_A6F7,
        expected: &[0x75, 0x3E],
        replacement: &[0x90, 0x90],
    },
    // Fix 2nd awakening class name garbled text: `cmp esi, 2; jge +0xe8` -> `jg +0xe8`.
    StaticPatch {
        name: "fix_2nd_awakening_text",
        address: 0x0084_9959,
        expected: &[0x0F, 0x8D, 0xE8, 0x00, 0x00, 0x00],
        replacement: &[0x0F, 0x8F, 0xE8, 0x00, 0x00, 0x00],
    },
    // Fix 'I' (0x49) special-case character rendering misalignment under Simplified Chinese fonts.
    StaticPatch {
        name: "fix_i_char_1",
        address: 0x011E_EDF5,
        expected: &[0x0F, 0x84, 0x23, 0x02, 0x00, 0x00],
        replacement: &[0xE9, 0x24, 0x02, 0x00, 0x00, 0x90],
    },
    StaticPatch {
        name: "fix_i_char_2",
        address: 0x011E_E391,
        expected: &[0x75, 0x07],
        replacement: &[0xEB, 0x07],
    },
];

/// Unhide server groups 4..6 (prey, casillas, hilder) in the channel-select window.
///
/// Applied all-or-nothing and in this order: showing the extra buttons without the grid layout
/// would put prey on top of diregie at `(0x201, 0x101)`, while the grid layout alone is harmless.
const SERVER_GROUP_PATCHES: &[StaticPatch] = &[
    // `jmp 0x00FC99BA`: skip the three `SetPosition` calls that move cain/diregie/siroco out of
    // the constructor's two-column grid. Each call is self-contained (`ret 0xC`), and `ecx` is
    // not read at the jump target.
    StaticPatch {
        name: "server_group_grid_layout",
        address: 0x00FC_9975,
        expected: &[0x8B, 0x8E, 0x88, 0x01, 0x00, 0x00],
        replacement: &[0xEB, 0x43, 0x88, 0x01, 0x00, 0x00],
    },
    // Per-frame visibility loop: `cmp esi, 2; je` -> `cmp esi, 5; jle`.
    StaticPatch {
        name: "show_server_groups_4_to_6",
        address: 0x00FC_9769,
        expected: &[0x83, 0xFE, 0x02, 0x74, 0x04],
        replacement: &[0x83, 0xFE, 0x05, 0x7E, 0x04],
    },
];

/// Primary channel/login `gethostbyname` lookup site (`0x006FBCAB..0x006FBCBF`, 20 bytes).
const HOSTS_REDIRECT_ADDR: usize = 0x006F_BCAB;
const HOSTS_REDIRECT_EXPECTED: &[u8] = &[0x68, 0xA0, 0x73, 0x5A, 0x01, 0xE8];
const HOSTS_REDIRECT_LEN: usize = 20;

pub(crate) fn apply_all(server_host: &str) {
    apply_without_hosts();
    apply_hosts_redirect(server_host);
}

pub(crate) fn apply_without_hosts() {
    for patch in ESSENTIAL_PATCHES {
        apply_patch(patch);
    }
    apply_server_group_patches();
}

/// Applies one patch, logs the outcome and returns whether it is in effect.
fn apply_patch(patch: &StaticPatch) -> bool {
    // SAFETY: All addresses are verified 0627 (`1.180.2.1`) `DNF.exe` code addresses
    // guarded by `expected` byte verification before writing.
    match unsafe { verify_and_patch(patch.address, patch.expected, patch.replacement) } {
        Ok(PatchStatus::Applied) => {
            log::info(&format!(
                "patch [{}] applied @ {:#010x}",
                patch.name, patch.address
            ));
            true
        }
        Ok(PatchStatus::AlreadyApplied) => {
            log::info(&format!(
                "patch [{}] already applied @ {:#010x}",
                patch.name, patch.address
            ));
            true
        }
        Err(err) => {
            log::info(&format!("patch [{}] skipped: {err}", patch.name));
            false
        }
    }
}

fn apply_server_group_patches() {
    for patch in SERVER_GROUP_PATCHES {
        // SAFETY: Same verified 0627 `DNF.exe` code addresses as in `apply_patch`; read-only.
        if let Err(err) = unsafe { is_patched(patch.address, patch.expected, patch.replacement) } {
            log::info(&format!(
                "server group patches skipped: [{}] {err}",
                patch.name
            ));
            return;
        }
    }

    // `all` stops at the first failure, so the buttons are never shown without the grid layout.
    let _ = SERVER_GROUP_PATCHES.iter().all(apply_patch);
}

fn apply_hosts_redirect(server_host: &str) {
    let host_bytes = server_host.as_bytes();
    if host_bytes.is_empty() || host_bytes.len() > MAX_HOST_LEN {
        log::info("patch [hosts_redirect] skipped: invalid host length");
        return;
    }

    // SAFETY: Called once during `DLL_PROCESS_ATTACH` before `DNF.exe` executes.
    let buf_ptr = unsafe {
        let buf = &mut *SERVER_HOST_BUF.0.get();
        buf.fill(0);
        buf[..host_bytes.len()].copy_from_slice(host_bytes);
        buf.as_ptr() as u32
    };

    // Replace the 20-byte official hostname decryption block with:
    //   push <buf_ptr>   (68 <u32>)
    //   nop * 15         (90 * 15)
    // falling directly into `0x006FBCBF: call dword ptr [ws2_32!gethostbyname]`.
    let mut replacement = [0x90u8; HOSTS_REDIRECT_LEN];
    replacement[0] = 0x68;
    replacement[1..5].copy_from_slice(&buf_ptr.to_le_bytes());

    // SAFETY: `HOSTS_REDIRECT_ADDR` is verified against `HOSTS_REDIRECT_EXPECTED` before writing,
    // and `buf_ptr` points to a static NUL-terminated buffer valid for the entire process lifetime.
    match unsafe { verify_and_patch(HOSTS_REDIRECT_ADDR, HOSTS_REDIRECT_EXPECTED, &replacement) } {
        Ok(PatchStatus::Applied) => {
            log::info(&format!(
                "patch [hosts_redirect] applied @ {HOSTS_REDIRECT_ADDR:#010x} -> \"{server_host}\" ({buf_ptr:#010x})"
            ));
        }
        Ok(PatchStatus::AlreadyApplied) => {
            log::info("patch [hosts_redirect] already applied");
        }
        Err(err) => {
            log::info(&format!("patch [hosts_redirect] skipped: {err}"));
        }
    }
}
