/// Checks whether a UTF-16 code-unit slice contains any non-ASCII code unit.
pub(crate) fn has_non_ascii(units: &[u16]) -> bool {
    units.iter().any(|&ch| ch >= 0x0080)
}

/// Replaces Taiwan Traditional/variant characters that Windows `LCMapStringW`
/// leaves unconverted under `LCMAP_SIMPLIFIED_CHINESE`.
pub(crate) fn apply_variant_fixups(units: &mut [u16]) {
    for ch in units {
        *ch = match *ch {
            0x5F8C => 0x540E, // 後 -> 后
            0x65BC => 0x4E8E, // 於 -> 于
            0x58F9 => 0x4E00, // 壹 -> 一
            0x9EBD => 0x4E48, // 麽 -> 么
            0x95C7 => 0x6697, // 闇 -> 暗
            0x5925 => 0x4F19, // 夥 -> 伙
            other => other,
        };
    }
}

/// Strictly equal-length, unambiguous Taiwan -> Mainland Simplified Chinese phrase replacements.
/// Applied in-place after single-character conversion so text layout width never shifts.
const EQUAL_LEN_PHRASE_FIXUPS: &[(&[u16], &[u16])] = &[
    (&[0x4F3A, 0x670D, 0x5668], &[0x670D, 0x52A1, 0x5668]), // 伺服器 -> 服务器
    (&[0x6297, 0x9B54, 0x529B], &[0x6297, 0x9B54, 0x503C]), // 抗魔力 -> 抗魔值
    (
        &[0x521B, 0x7ACB, 0x89D2, 0x8272],
        &[0x521B, 0x5EFA, 0x89D2, 0x8272],
    ), // 创立角色 -> 创建角色
    (
        &[0x4FEE, 0x5357, 0x5730, 0x533A],
        &[0x7D20, 0x5583, 0x5730, 0x533A],
    ), // 修南地区 -> 素喃地区
    (&[0x89C6, 0x7A97], &[0x7A97, 0x53E3]),                 // 视窗 -> 窗口
    (&[0x6ED1, 0x9F20], &[0x9F20, 0x6807]),                 // 滑鼠 -> 鼠标
    (&[0x7F51, 0x8DEF], &[0x7F51, 0x7EDC]),                 // 网路 -> 网络
    (&[0x8FDE, 0x7EBF], &[0x8FDE, 0x63A5]),                 // 连线 -> 连接
    (&[0x8D44, 0x8BAF], &[0x4FE1, 0x606F]),                 // 资讯 -> 信息
    (&[0x8BBE, 0x5B9A], &[0x8BBE, 0x7F6E]),                 // 设定 -> 设置
    (&[0x9884, 0x8BBE], &[0x9ED8, 0x8BA4]),                 // 预设 -> 默认
    (&[0x8424, 0x5E55], &[0x5C4F, 0x5E55]),                 // 萤幕 -> 屏幕
    (&[0x7A0B, 0x5F0F], &[0x7A0B, 0x5E8F]),                 // 程式 -> 程序
    (&[0x8F6F, 0x4F53], &[0x8F6F, 0x4EF6]),                 // 软体 -> 软件
    (&[0x786C, 0x4F53], &[0x786C, 0x4EF6]),                 // 硬体 -> 硬件
    (&[0x5E10, 0x53F7], &[0x8D26, 0x53F7]),                 // 帐号 -> 账号
];

/// Applies equal-length Taiwan -> Mainland terminology fixups in place on already-simplified UTF-16.
pub(crate) fn apply_phrase_fixups(units: &mut [u16]) {
    if units.len() < 2 {
        return;
    }

    for &(from, to) in EQUAL_LEN_PHRASE_FIXUPS {
        debug_assert_eq!(from.len(), to.len());
        let pat_len = from.len();
        if units.len() < pat_len {
            continue;
        }
        let mut idx = 0;
        while idx + pat_len <= units.len() {
            if &units[idx..idx + pat_len] == from {
                units[idx..idx + pat_len].copy_from_slice(to);
                idx += pat_len;
            } else {
                idx += 1;
            }
        }
    }
}

/// Adjusts GDI `ABC` character widths for `DNF.exe`'s glyph rasterizer (`0x011EE280..0x011EE354`).
///
/// DNF draws each glyph at `x = -max(abcA, 0)` and scans ink strictly within `[0, abcB)` before
/// tight-cropping to `[min_x, max_x]`. Folding `max(abcA, 0)` into `abcB` with a +2px scan margin
/// prevents both left-shift clipping and right-edge truncation without widening rendered glyphs.
pub(crate) const fn adjust_abc_width(abc_a: i32, abc_b: u32, abc_c: i32) -> (i32, u32, i32) {
    if abc_b == 0 {
        return (abc_a, abc_b, abc_c);
    }
    let left_pad = if abc_a > 0 { abc_a as u32 } else { 0 };
    (0, abc_b.saturating_add(left_pad).saturating_add(2), abc_c)
}

/// Normalizes 0627 Taiwan `CreateFontW` dimensions and weight for crisp `SimSun` rendering.
pub(crate) const fn adjust_font_params(height: i32, width: i32, weight: i32) -> (i32, i32, i32) {
    let mut out_height = height;
    let mut out_width = width;
    let mut out_weight = weight;

    if out_weight == 100 && out_height == 13 {
        out_height = 12;
    }
    if out_weight == 600 {
        out_weight = 100;
        out_height = 17;
        out_width = 0;
    }

    (out_height, out_width, out_weight)
}

#[cfg(windows)]
pub(crate) use hooks::install;

#[cfg(windows)]
mod hooks {
    use std::mem::transmute;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use windows_sys::Win32::Foundation::BOOL;
    use windows_sys::Win32::Globalization::{LCMAP_SIMPLIFIED_CHINESE, LCMapStringW};
    use windows_sys::Win32::Graphics::Gdi::{ABC, GB2312_CHARSET, HDC, HFONT};
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

    use super::{
        adjust_abc_width, adjust_font_params, apply_phrase_fixups, apply_variant_fixups,
        has_non_ascii,
    };
    use crate::{log, memory};

    /// `DNF.exe` (0627 `1.180.2.1`) `gdi32.dll` IAT slots.
    const IAT_TEXT_OUT_W: usize = 0x0154_E04C;
    const IAT_CREATE_FONT_W: usize = 0x0154_E05C;
    const IAT_GET_CHAR_ABC_WIDTHS_W: usize = 0x0154_E07C;

    /// Simplified Chinese (PRC) LCID (`zh-CN`).
    const LOCALE_ZH_CN: u32 = 0x0804;

    /// Stack buffer threshold for zero-allocation `TextOutW` conversion.
    const STACK_BUF_LEN: usize = 256;

    /// Canonical UTF-16 face name `"SimSun\0"` (works across all Windows locales).
    const SIMSUN_FACE: [u16; 7] = [
        b'S' as u16,
        b'i' as u16,
        b'm' as u16,
        b'S' as u16,
        b'u' as u16,
        b'n' as u16,
        0,
    ];

    type CreateFontWFn = unsafe extern "system" fn(
        i32,
        i32,
        i32,
        i32,
        i32,
        u32,
        u32,
        u32,
        u32,
        u32,
        u32,
        u32,
        u32,
        *const u16,
    ) -> HFONT;

    type TextOutWFn = unsafe extern "system" fn(HDC, i32, i32, *const u16, i32) -> BOOL;
    type GetCharAbcWidthsWFn = unsafe extern "system" fn(HDC, u32, u32, *mut ABC) -> BOOL;

    static ORIG_CREATE_FONT_W: AtomicUsize = AtomicUsize::new(0);
    static ORIG_TEXT_OUT_W: AtomicUsize = AtomicUsize::new(0);
    static ORIG_GET_CHAR_ABC_WIDTHS_W: AtomicUsize = AtomicUsize::new(0);

    pub(crate) fn install() {
        install_iat_hook(
            "gdi32!CreateFontW",
            IAT_CREATE_FONT_W,
            c"CreateFontW".as_ptr().cast(),
            hooked_create_font_w as *const () as usize,
            &ORIG_CREATE_FONT_W,
        );
        install_iat_hook(
            "gdi32!TextOutW",
            IAT_TEXT_OUT_W,
            c"TextOutW".as_ptr().cast(),
            hooked_text_out_w as *const () as usize,
            &ORIG_TEXT_OUT_W,
        );
        install_iat_hook(
            "gdi32!GetCharABCWidthsW",
            IAT_GET_CHAR_ABC_WIDTHS_W,
            c"GetCharABCWidthsW".as_ptr().cast(),
            hooked_get_char_abc_widths_w as *const () as usize,
            &ORIG_GET_CHAR_ABC_WIDTHS_W,
        );
    }

    fn install_iat_hook(
        label: &str,
        iat_slot: usize,
        proc_name: *const u8,
        detour: usize,
        orig_store: &AtomicUsize,
    ) {
        // SAFETY: `"gdi32.dll"` is a NUL-terminated static C string.
        let gdi32 = unsafe { GetModuleHandleA(c"gdi32.dll".as_ptr().cast()) };
        let expected = if gdi32.is_null() {
            0
        } else {
            // SAFETY: `gdi32` is a valid loaded module handle and `proc_name` is a static C string.
            unsafe { GetProcAddress(gdi32, proc_name) }.map_or(0, |f| f as usize)
        };

        // SAFETY: `iat_slot` is a verified 0627 `DNF.exe` IAT slot address.
        let current = unsafe { *(iat_slot as *const usize) };
        if current == 0 {
            log::info(&format!(
                "hook [{label}] skipped: IAT @ {iat_slot:#010x} is null"
            ));
            return;
        }
        if current == detour {
            log::info(&format!(
                "hook [{label}] already installed @ {iat_slot:#010x}"
            ));
            return;
        }

        // Store the target before swapping the IAT slot so concurrent callers always observe a valid pointer.
        orig_store.store(current, Ordering::Release);

        // SAFETY: `iat_slot` is a mapped, aligned IAT entry inside `DNF.exe`.
        match unsafe { memory::patch_iat_slot(iat_slot, detour) } {
            Ok(prev) => {
                let match_note = if expected != 0 && prev != expected {
                    format!(" (chained; gdi32 export={expected:#010x})")
                } else {
                    String::new()
                };
                log::info(&format!(
                    "hook [{label}] installed @ {iat_slot:#010x} ({prev:#010x} -> {detour:#010x}){match_note}"
                ));
            }
            Err(err) => {
                log::info(&format!("hook [{label}] failed: {err}"));
            }
        }
    }

    unsafe extern "system" fn hooked_create_font_w(
        n_height: i32,
        n_width: i32,
        n_escapement: i32,
        n_orientation: i32,
        fn_weight: i32,
        fdw_italic: u32,
        fdw_underline: u32,
        fdw_strike_out: u32,
        _fdw_char_set: u32,
        fdw_output_precision: u32,
        fdw_clip_precision: u32,
        fdw_quality: u32,
        fdw_pitch_and_family: u32,
        _lpsz_face: *const u16,
    ) -> HFONT {
        let orig_addr = ORIG_CREATE_FONT_W.load(Ordering::Acquire);
        if orig_addr == 0 {
            return std::ptr::null_mut();
        }

        let (height, width, weight) = adjust_font_params(n_height, n_width, fn_weight);

        // SAFETY: `orig_addr` was captured directly from `DNF.exe`'s `gdi32!CreateFontW` IAT slot.
        let orig: CreateFontWFn = unsafe { transmute(orig_addr) };
        // SAFETY: Forwarding to the original `CreateFontW` with valid static UTF-16 `"SimSun\0"`.
        unsafe {
            orig(
                height,
                width,
                n_escapement,
                n_orientation,
                weight,
                fdw_italic,
                fdw_underline,
                fdw_strike_out,
                u32::from(GB2312_CHARSET),
                fdw_output_precision,
                fdw_clip_precision,
                fdw_quality,
                fdw_pitch_and_family,
                SIMSUN_FACE.as_ptr(),
            )
        }
    }

    fn simplify_single_char(ch: u16) -> u16 {
        let src = [ch];
        let mut dst = [ch];
        // SAFETY: `src` and `dst` are valid 1-element UTF-16 buffers.
        let written = unsafe {
            LCMapStringW(
                LOCALE_ZH_CN,
                LCMAP_SIMPLIFIED_CHINESE,
                src.as_ptr(),
                1,
                dst.as_mut_ptr(),
                1,
            )
        };
        if written != 1 {
            dst[0] = ch;
        }
        apply_variant_fixups(&mut dst);
        dst[0]
    }

    unsafe extern "system" fn hooked_get_char_abc_widths_w(
        hdc: HDC,
        first_char: u32,
        last_char: u32,
        lp_abc: *mut ABC,
    ) -> BOOL {
        let orig_addr = ORIG_GET_CHAR_ABC_WIDTHS_W.load(Ordering::Acquire);
        if orig_addr == 0 {
            return 0;
        }
        // SAFETY: `orig_addr` was captured directly from `DNF.exe`'s `gdi32!GetCharABCWidthsW` IAT slot.
        let orig: GetCharAbcWidthsWFn = unsafe { transmute(orig_addr) };

        let (mapped_first, mapped_last) =
            if first_char == last_char && (0x0080..=0xFFFF).contains(&first_char) {
                let simplified = u32::from(simplify_single_char(first_char as u16));
                (simplified, simplified)
            } else {
                (first_char, last_char)
            };

        // SAFETY: Forwarding to the original `GetCharABCWidthsW` with caller's `hdc` and `lp_abc`.
        let ok = unsafe { orig(hdc, mapped_first, mapped_last, lp_abc) };
        if ok != 0 && !lp_abc.is_null() && mapped_last >= mapped_first {
            let count = (mapped_last - mapped_first + 1) as usize;
            // SAFETY: `GetCharABCWidthsW` succeeded, so `lp_abc` holds `count` initialized `ABC` entries.
            let entries = unsafe { std::slice::from_raw_parts_mut(lp_abc, count) };
            for entry in entries {
                let (new_a, new_b, new_c) = adjust_abc_width(entry.abcA, entry.abcB, entry.abcC);
                entry.abcA = new_a;
                entry.abcB = new_b;
                entry.abcC = new_c;
            }
        }
        ok
    }

    unsafe extern "system" fn hooked_text_out_w(
        hdc: HDC,
        x: i32,
        y: i32,
        lp_string: *const u16,
        cch_string: i32,
    ) -> BOOL {
        let orig_addr = ORIG_TEXT_OUT_W.load(Ordering::Acquire);
        if orig_addr == 0 {
            return 0;
        }
        // SAFETY: `orig_addr` was captured directly from `DNF.exe`'s `gdi32!TextOutW` IAT slot.
        let orig: TextOutWFn = unsafe { transmute(orig_addr) };

        if lp_string.is_null() || cch_string <= 0 {
            // SAFETY: Forwarding unchanged arguments to the original `TextOutW`.
            return unsafe { orig(hdc, x, y, lp_string, cch_string) };
        }

        let len = cch_string as usize;
        // SAFETY: Caller of `TextOutW` guarantees `lp_string` points to `cch_string` readable UTF-16 units.
        let src = unsafe { std::slice::from_raw_parts(lp_string, len) };

        if !has_non_ascii(src) {
            // SAFETY: Fast-path forwarding for pure-ASCII text with zero conversion overhead.
            return unsafe { orig(hdc, x, y, lp_string, cch_string) };
        }

        if len <= STACK_BUF_LEN {
            let mut stack_buf = [0u16; STACK_BUF_LEN];
            // SAFETY: `src` and `stack_buf` are valid UTF-16 buffers of at least `len` elements.
            let written = unsafe {
                LCMapStringW(
                    LOCALE_ZH_CN,
                    LCMAP_SIMPLIFIED_CHINESE,
                    src.as_ptr(),
                    cch_string,
                    stack_buf.as_mut_ptr(),
                    len as i32,
                )
            };
            if written > 0 {
                let out_len = (written as usize).min(STACK_BUF_LEN);
                apply_variant_fixups(&mut stack_buf[..out_len]);
                apply_phrase_fixups(&mut stack_buf[..out_len]);
                // SAFETY: `stack_buf[..out_len]` contains valid converted UTF-16 code units.
                return unsafe { orig(hdc, x, y, stack_buf.as_ptr(), out_len as i32) };
            }
        } else {
            // SAFETY: Querying required output size with `cchDest = 0`.
            let needed = unsafe {
                LCMapStringW(
                    LOCALE_ZH_CN,
                    LCMAP_SIMPLIFIED_CHINESE,
                    src.as_ptr(),
                    cch_string,
                    std::ptr::null_mut(),
                    0,
                )
            };
            if needed > 0 {
                let mut heap_buf = vec![0u16; needed as usize];
                // SAFETY: `heap_buf` has capacity `needed` UTF-16 units as returned by `LCMapStringW`.
                let written = unsafe {
                    LCMapStringW(
                        LOCALE_ZH_CN,
                        LCMAP_SIMPLIFIED_CHINESE,
                        src.as_ptr(),
                        cch_string,
                        heap_buf.as_mut_ptr(),
                        needed,
                    )
                };
                if written > 0 {
                    let out_len = (written as usize).min(heap_buf.len());
                    apply_variant_fixups(&mut heap_buf[..out_len]);
                    apply_phrase_fixups(&mut heap_buf[..out_len]);
                    // SAFETY: `heap_buf[..out_len]` contains valid converted UTF-16 code units.
                    return unsafe { orig(hdc, x, y, heap_buf.as_ptr(), out_len as i32) };
                }
            }
        }

        // SAFETY: Fallback to original unmodified string if `LCMapStringW` fails.
        unsafe { orig(hdc, x, y, lp_string, cch_string) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_non_ascii_correctly() {
        let ascii: Vec<u16> = "DNF 12345 !@#".encode_utf16().collect();
        let cjk: Vec<u16> = "Lv.70 鬼劍士".encode_utf16().collect();
        assert!(!has_non_ascii(&ascii));
        assert!(has_non_ascii(&cjk));
        assert!(!has_non_ascii(&[]));
    }

    #[test]
    fn applies_taiwan_variant_fixups() {
        let mut units: Vec<u16> = "最後 关於 壹个 什麽 闇影 夥伴".encode_utf16().collect();
        apply_variant_fixups(&mut units);
        assert_eq!(
            String::from_utf16_lossy(&units),
            "最后 关于 一个 什么 暗影 伙伴"
        );
    }

    #[test]
    fn adjusts_font_params_for_simsun() {
        assert_eq!(adjust_font_params(13, 0, 100), (12, 0, 100));
        assert_eq!(adjust_font_params(14, 0, 100), (14, 0, 100));
        assert_eq!(adjust_font_params(15, 7, 600), (17, 0, 100));
        assert_eq!(adjust_font_params(12, 0, 400), (12, 0, 400));
    }

    #[test]
    fn applies_equal_length_phrase_fixups() {
        let mut units: Vec<u16> =
            "请选择进行游戏的伺服器。视窗设定与预设网路连线资讯，抗魔力与创立角色，帐号软体硬体滑鼠萤幕程式修南地区"
                .encode_utf16()
                .collect();
        let orig_len = units.len();
        apply_phrase_fixups(&mut units);
        assert_eq!(units.len(), orig_len);
        assert_eq!(
            String::from_utf16_lossy(&units),
            "请选择进行游戏的服务器。窗口设置与默认网络连接信息，抗魔值与创建角色，账号软件硬件鼠标屏幕程序素喃地区"
        );
    }

    #[test]
    fn adjusts_abc_width_without_clipping() {
        assert_eq!(adjust_abc_width(0, 0, 0), (0, 0, 0));
        assert_eq!(adjust_abc_width(1, 11, 0), (0, 14, 0));
        assert_eq!(adjust_abc_width(-1, 10, -1), (0, 12, -1));
        assert_eq!(adjust_abc_width(0, 12, 0), (0, 14, 0));
    }
}
