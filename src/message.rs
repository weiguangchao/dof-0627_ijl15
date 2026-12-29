use std::collections::HashSet;

const SC01_MAGIC: &[u8; 4] = b"SC01";
const SC01_HEADER_LEN: usize = 8;
const SC01_KEY: u32 = 0x5819_AF17;
/// Extra trailing zero guard bytes for `DNF.exe!0x013FA978`, which copies `size` bytes
/// starting at `buf + 8` rather than `size - 8`.
const SC01_GUARD_BYTES: usize = 8;

/// Decrypts a DNF `SC01` (`Message.str`) resource blob into raw UTF-8 bytes.
pub(crate) fn sc01_decrypt(blob: &[u8]) -> Option<Vec<u8>> {
    if blob.len() < SC01_HEADER_LEN || &blob[..4] != SC01_MAGIC {
        return None;
    }

    let plain_len = u32::from_le_bytes([blob[4], blob[5], blob[6], blob[7]]) as usize;
    let payload = &blob[SC01_HEADER_LEN..];
    let padded_len = (plain_len + 3) & !3;
    if payload.len() < padded_len {
        return None;
    }

    let mut plain = Vec::with_capacity(padded_len);
    let mut key = SC01_KEY;
    for chunk in payload[..padded_len].chunks_exact(4) {
        let cipher = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let word = cipher ^ key;
        key ^= word;
        plain.extend_from_slice(&word.to_le_bytes());
    }
    plain.truncate(plain_len);
    Some(plain)
}

/// Encrypts UTF-8 `Message.str` text into a `SC01` buffer suitable for `0x013F_A8E0`.
///
/// Returns `(buffer_with_guard, reported_resource_size)`.
pub(crate) fn sc01_encrypt(plain: &[u8]) -> (Vec<u8>, u32) {
    let plain_len = plain.len();
    let padded_len = (plain_len + 3) & !3;
    let reported_size = SC01_HEADER_LEN + padded_len;

    let mut out = Vec::with_capacity(reported_size + SC01_GUARD_BYTES);
    out.extend_from_slice(SC01_MAGIC);
    out.extend_from_slice(&(plain_len as u32).to_le_bytes());

    let mut key = SC01_KEY;
    for offset in (0..padded_len).step_by(4) {
        let mut bytes = [0u8; 4];
        for (idx, slot) in bytes.iter_mut().enumerate() {
            if offset + idx < plain_len {
                *slot = plain[offset + idx];
            }
        }
        let word = u32::from_le_bytes(bytes);
        let cipher = word ^ key;
        key ^= word;
        out.extend_from_slice(&cipher.to_le_bytes());
    }

    out.extend_from_slice(&[0u8; SC01_GUARD_BYTES]);
    (out, reported_size as u32)
}

fn parse_entry_id(line: &str) -> Option<u32> {
    let trimmed = line.trim_end_matches('\r');
    let (id_part, _) = trimmed.split_once('>')?;
    if id_part.is_empty() || !id_part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    id_part.parse::<u32>().ok()
}

/// Merges official Simplified Chinese `Message.str` (`0xA0`) with missing fallback entries
/// from the Taiwan `Message.str` (`0x9D`), preserving all CN entries verbatim.
///
/// Returns `(merged_utf8, backfilled_count)`.
pub(crate) fn merge_cn_with_tw_fallback(cn_utf8: &str, tw_utf8: &str) -> (String, usize) {
    let mut cn_ids = HashSet::new();
    for line in cn_utf8.lines() {
        if let Some(id) = parse_entry_id(line) {
            cn_ids.insert(id);
        }
    }

    let mut merged = String::with_capacity(cn_utf8.len() + 8192);
    merged.push_str(cn_utf8);
    if !merged.ends_with('\n') {
        merged.push_str("\r\n");
    }

    let mut backfilled = 0usize;
    for raw_line in tw_utf8.lines() {
        let line = raw_line.trim_end_matches('\r');
        if let Some(id) = parse_entry_id(line)
            && !cn_ids.contains(&id)
        {
            merged.push_str(line);
            merged.push_str("\r\n");
            cn_ids.insert(id);
            backfilled += 1;
        }
    }

    (merged, backfilled)
}

#[cfg(windows)]
pub(crate) use hook::install;

#[cfg(windows)]
mod hook {
    use std::ffi::c_void;
    use std::mem::transmute;

    use windows_sys::Win32::Foundation::HMODULE;
    use windows_sys::Win32::System::LibraryLoader::{
        FindResourceW, LoadResource, LockResource, SizeofResource,
    };

    use super::{merge_cn_with_tw_fallback, sc01_decrypt, sc01_encrypt};
    use crate::log;
    use crate::memory::{PatchStatus, verify_and_patch};

    /// `0x0122_057E`: `call 0x013F_ABE0` (`CStringTable::LoadResource`) inside `LoadMessageStr`.
    const LOAD_MESSAGE_CALL_SITE: usize = 0x0122_057E;
    const LOAD_MESSAGE_EXPECTED: &[u8; 5] = &[0xE8, 0x5D, 0xA6, 0x1D, 0x00];

    /// Native `CStringTable::LoadResource(this, hModule, resId, arg3) -> bool` (`__thiscall`).
    const ORIG_LOAD_RESOURCE_ADDR: usize = 0x013F_ABE0;
    /// Native `CStringTable::LoadSC01(this, dataPtr, dataSize, arg3) -> bool` (`__thiscall`).
    const NATIVE_LOAD_SC01_ADDR: usize = 0x013F_A8E0;

    /// Built-in official Mainland Simplified Chinese `Message.str` resource ID inside `DNF.exe`.
    const RES_ID_CN_MESSAGE_STR: u16 = 0x00A0;

    /// UTF-16LE `"File\0"` custom resource type used by `DNF.exe` `.rsrc`.
    const RES_TYPE_FILE: [u16; 5] = [b'F' as u16, b'i' as u16, b'l' as u16, b'e' as u16, 0];

    // On x86-32 Windows, `extern "fastcall"` with a dummy `_edx` parameter matches MSVC
    // `__thiscall` (`this` in ECX, remaining arguments on the stack, callee cleans stack).
    type LoadResourceFn = unsafe extern "fastcall" fn(*mut c_void, usize, HMODULE, u32, u32) -> u8;
    type LoadSc01Fn = unsafe extern "fastcall" fn(*mut c_void, usize, *const u8, u32, u32) -> u8;

    pub(crate) fn install() {
        let detour = hooked_load_message_str as *const () as usize;
        let rel32 = (detour as isize).wrapping_sub((LOAD_MESSAGE_CALL_SITE + 5) as isize) as i32;

        let mut replacement = [0u8; 5];
        replacement[0] = 0xE8;
        replacement[1..5].copy_from_slice(&rel32.to_le_bytes());

        // SAFETY: `LOAD_MESSAGE_CALL_SITE` is a verified 5-byte `call 0x013F_ABE0` instruction
        // inside 0627 `DNF.exe`, guarded by `LOAD_MESSAGE_EXPECTED` before writing.
        match unsafe {
            verify_and_patch(LOAD_MESSAGE_CALL_SITE, LOAD_MESSAGE_EXPECTED, &replacement)
        } {
            Ok(PatchStatus::Applied) => {
                log::info(&format!(
                    "hook [message_str_cn] installed @ {LOAD_MESSAGE_CALL_SITE:#010x} -> {detour:#010x}"
                ));
            }
            Ok(PatchStatus::AlreadyApplied) => {
                log::info(&format!(
                    "hook [message_str_cn] already installed @ {LOAD_MESSAGE_CALL_SITE:#010x}"
                ));
            }
            Err(err) => {
                log::info(&format!("hook [message_str_cn] skipped: {err}"));
            }
        }
    }

    fn load_rsrc_bytes(h_module: HMODULE, res_id: u16) -> Option<&'static [u8]> {
        // SAFETY: `MAKEINTRESOURCEW(res_id)` encodes a 16-bit integer resource ID in the low word,
        // and `RES_TYPE_FILE` is a NUL-terminated static UTF-16 string.
        let h_res = unsafe {
            FindResourceW(
                h_module,
                usize::from(res_id) as *const u16,
                RES_TYPE_FILE.as_ptr(),
            )
        };
        if h_res.is_null() {
            return None;
        }

        // SAFETY: `h_res` is a valid resource handle returned by `FindResourceW` for `h_module`.
        let h_mem = unsafe { LoadResource(h_module, h_res) };
        if h_mem.is_null() {
            return None;
        }

        // SAFETY: `h_mem` and `h_res` are valid handles from the module's mapped `.rsrc` section.
        let ptr = unsafe { LockResource(h_mem) };
        // SAFETY: `h_res` is a valid resource handle in `h_module`.
        let size = unsafe { SizeofResource(h_module, h_res) } as usize;
        if ptr.is_null() || size == 0 {
            return None;
        }

        // SAFETY: Module `.rsrc` memory remains mapped for the entire process lifetime.
        Some(unsafe { std::slice::from_raw_parts(ptr.cast::<u8>(), size) })
    }

    fn try_load_merged_cn(
        this_ptr: *mut c_void,
        h_module: HMODULE,
        tw_res_id: u16,
        arg3: u32,
    ) -> Option<u8> {
        let cn_blob = load_rsrc_bytes(h_module, RES_ID_CN_MESSAGE_STR)?;
        let cn_bytes = sc01_decrypt(cn_blob)?;
        let cn_utf8 = String::from_utf8_lossy(&cn_bytes);

        let (merged_utf8, backfilled) = if let Some(tw_blob) = load_rsrc_bytes(h_module, tw_res_id)
            && let Some(tw_bytes) = sc01_decrypt(tw_blob)
        {
            let tw_utf8 = String::from_utf8_lossy(&tw_bytes);
            merge_cn_with_tw_fallback(&cn_utf8, &tw_utf8)
        } else {
            (cn_utf8.into_owned(), 0)
        };

        let (sc01_buf, reported_size) = sc01_encrypt(merged_utf8.as_bytes());
        // SAFETY: `NATIVE_LOAD_SC01_ADDR` (`0x013F_A8E0`) is the verified `__thiscall` SC01 loader.
        let load_sc01: LoadSc01Fn = unsafe { transmute(NATIVE_LOAD_SC01_ADDR) };
        // SAFETY: `sc01_buf` contains the valid `SC01` header, encrypted payload, and 8 guard bytes
        // required by `0x013F_A978`, and remains alive until `load_sc01` returns.
        let ok = unsafe { load_sc01(this_ptr, 0, sc01_buf.as_ptr(), reported_size, arg3) };

        log::info(&format!(
            "message.str loaded: CN({RES_ID_CN_MESSAGE_STR:#06x}) + {backfilled} TW({tw_res_id:#06x}) fallback entries ({} bytes, ok={ok})",
            merged_utf8.len()
        ));
        Some(ok)
    }

    unsafe extern "fastcall" fn hooked_load_message_str(
        this_ptr: *mut c_void,
        edx: usize,
        h_module: HMODULE,
        res_id: u32,
        arg3: u32,
    ) -> u8 {
        if let Some(ok) = try_load_merged_cn(this_ptr, h_module, res_id as u16, arg3)
            && ok != 0
        {
            return ok;
        }

        log::info(&format!(
            "message.str CN merge failed; falling back to native resource {res_id:#06x}"
        ));
        // SAFETY: `ORIG_LOAD_RESOURCE_ADDR` (`0x013F_ABE0`) is the original `__thiscall` target.
        let orig: LoadResourceFn = unsafe { transmute(ORIG_LOAD_RESOURCE_ADDR) };
        // SAFETY: Forwarding original arguments unchanged to `CStringTable::LoadResource`.
        unsafe { orig(this_ptr, edx, h_module, res_id, arg3) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sc01_roundtrip_handles_unaligned_lengths() {
        for sample in [
            b"".as_slice(),
            b"a",
            b"ab",
            b"abc",
            b"abcd",
            "21340>请选择进行游戏的大区\r\n135>正在连接服务器……".as_bytes(),
        ] {
            let (enc, reported_size) = sc01_encrypt(sample);
            assert_eq!(enc.len(), reported_size as usize + SC01_GUARD_BYTES);
            let dec = sc01_decrypt(&enc[..reported_size as usize]).expect("decrypt should succeed");
            assert_eq!(dec, sample);
        }
    }

    #[test]
    fn merges_cn_primary_with_tw_missing_entries_only() {
        let cn = "// header\r\n135>正在连接服务器……\r\n21340>请选择进行游戏的大区";
        let tw = "\r\n135>正在連線伺服器......\r\n21340>請選擇進行遊戲的伺服器。\r\n80031>DNF Taiwan\r\n80032>限使用繁體中文。\r\n";

        let (merged, count) = merge_cn_with_tw_fallback(cn, tw);
        assert_eq!(count, 2);
        assert!(merged.contains("135>正在连接服务器……"));
        assert!(merged.contains("21340>请选择进行游戏的大区"));
        assert!(!merged.contains("正在連線伺服器"));
        assert!(!merged.contains("請選擇進行遊戲的伺服器"));
        assert!(merged.contains("80031>DNF Taiwan\r\n"));
        assert!(merged.contains("80032>限使用繁體中文。\r\n"));
    }
}
