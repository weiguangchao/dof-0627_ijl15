use std::ffi::c_void;
use std::fmt;
use std::ptr;

use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, PAGE_READWRITE, VirtualProtect};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PatchStatus {
    Applied,
    AlreadyApplied,
}

#[derive(Debug)]
pub(crate) enum PatchError {
    UnexpectedBytes {
        address: usize,
        expected: Vec<u8>,
        actual: Vec<u8>,
    },
    VirtualProtectFailed(usize),
}

impl fmt::Display for PatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedBytes {
                address,
                expected,
                actual,
            } => write!(
                f,
                "byte mismatch at {address:#010x}: expected {expected:02x?}, actual {actual:02x?}"
            ),
            Self::VirtualProtectFailed(address) => {
                write!(f, "VirtualProtect failed at {address:#010x}")
            }
        }
    }
}

/// Checks without writing whether `address` already holds `replacement` (`Ok(true)`) or still
/// starts with `expected_prefix` (`Ok(false)`).
///
/// # Safety
/// `address` must point to a valid mapped code range of at least `replacement.len()` bytes
/// inside the current process image.
pub(crate) unsafe fn is_patched(
    address: usize,
    expected_prefix: &[u8],
    replacement: &[u8],
) -> Result<bool, PatchError> {
    // SAFETY: Caller guarantees `address..address + replacement.len()` is readable in the image.
    let current = unsafe { std::slice::from_raw_parts(address as *const u8, replacement.len()) };

    if current == replacement {
        return Ok(true);
    }

    if !expected_prefix.is_empty() && !current.starts_with(expected_prefix) {
        return Err(PatchError::UnexpectedBytes {
            address,
            expected: expected_prefix.to_vec(),
            actual: current[..expected_prefix.len().min(current.len())].to_vec(),
        });
    }

    Ok(false)
}

/// Verifies `expected` prefix bytes at `address` and writes `replacement` with RWX protection.
///
/// # Safety
/// `address` must point to a valid mapped code range of at least `replacement.len()` bytes
/// inside the current process image.
pub(crate) unsafe fn verify_and_patch(
    address: usize,
    expected_prefix: &[u8],
    replacement: &[u8],
) -> Result<PatchStatus, PatchError> {
    // SAFETY: Caller guarantees `address` is a valid code range in the current process.
    if unsafe { is_patched(address, expected_prefix, replacement) }? {
        return Ok(PatchStatus::AlreadyApplied);
    }

    // SAFETY: Caller guarantees `address` is a valid code address in the current process.
    unsafe { write_code_bytes(address, replacement) }?;
    Ok(PatchStatus::Applied)
}

/// Writes raw bytes into executable memory and flushes the CPU instruction cache.
///
/// # Safety
/// `address` must point to a valid mapped region of at least `bytes.len()` bytes.
unsafe fn write_code_bytes(address: usize, bytes: &[u8]) -> Result<(), PatchError> {
    let target = address as *mut c_void;
    let mut old_protect = 0u32;

    // SAFETY: `target` and `bytes.len()` refer to a valid mapped region in the current process.
    let ok = unsafe {
        VirtualProtect(
            target,
            bytes.len(),
            PAGE_EXECUTE_READWRITE,
            &raw mut old_protect,
        )
    };
    if ok == 0 {
        return Err(PatchError::VirtualProtectFailed(address));
    }

    // SAFETY: Memory is now writable and non-overlapping with `bytes`.
    unsafe {
        ptr::copy_nonoverlapping(bytes.as_ptr(), address as *mut u8, bytes.len());
    }

    let mut unused_protect = 0u32;
    // SAFETY: Restoring original page protection on the same range.
    unsafe {
        let _ = VirtualProtect(target, bytes.len(), old_protect, &raw mut unused_protect);
        let _ = FlushInstructionCache(GetCurrentProcess(), target.cast_const(), bytes.len());
    }

    Ok(())
}

/// Replaces a pointer-sized IAT entry at `slot_address` with `detour`, returning the previous value.
///
/// # Safety
/// `slot_address` must be an aligned, mapped IAT slot inside the current process image.
pub(crate) unsafe fn patch_iat_slot(
    slot_address: usize,
    detour: usize,
) -> Result<usize, PatchError> {
    let slot = slot_address as *mut usize;
    let size = size_of::<usize>();
    let mut old_protect = 0u32;

    // SAFETY: Caller guarantees `slot_address` points to a mapped pointer-sized IAT slot.
    let ok = unsafe {
        VirtualProtect(
            slot.cast::<c_void>(),
            size,
            PAGE_READWRITE,
            &raw mut old_protect,
        )
    };
    if ok == 0 {
        return Err(PatchError::VirtualProtectFailed(slot_address));
    }

    // SAFETY: The IAT slot is readable and temporarily writable.
    let previous = unsafe { ptr::read(slot) };
    if previous != detour {
        // SAFETY: `slot` is aligned and writable after `VirtualProtect`.
        unsafe {
            ptr::write(slot, detour);
        }
    }

    let mut unused_protect = 0u32;
    // SAFETY: Restoring original protection on the IAT page.
    unsafe {
        let _ = VirtualProtect(
            slot.cast::<c_void>(),
            size,
            old_protect,
            &raw mut unused_protect,
        );
    }

    Ok(previous)
}
