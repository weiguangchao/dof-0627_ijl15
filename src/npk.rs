//! Lightweight runtime reader for DNF 0627 `ImagePacks2\*.NPK` (`NeoplePack_Bill` +
//! `Neople Img File` v2/v4) UI sprites.

#[cfg(any(windows, test))]
use std::fs;
#[cfg(any(windows, test))]
use std::path::Path;

#[cfg(any(windows, test))]
const NPK_MAGIC: &[u8; 16] = b"NeoplePack_Bill\0";
#[cfg(any(windows, test))]
const IMG_MAGIC: &[u8; 16] = b"Neople Img File\0";
#[cfg(any(windows, test))]
const NPK_NAME_KEY_PREFIX: &[u8] = b"puchikon@neople dungeon and fighter ";

#[cfg(any(windows, test))]
#[derive(Debug, Clone)]
pub(crate) struct Sprite {
    pub(crate) width: usize,
    pub(crate) height: usize,
    /// Top-down `0xAA_RR_GG_BB` (little-endian BGRA) pixels matching Win32 DIB / `D3DFMT_A8R8G8B8`.
    pub(crate) pixels: Vec<u32>,
}

/// Extracted native `windowcommon.img` UI sprites from `ImagePacks2\sprite_interface2_common.NPK`.
#[cfg(any(windows, test))]
pub(crate) struct NativeUiSprites {
    // 9-slice native rounded window frame (`#3`..`#11`)
    pub(crate) win_ml: Sprite,
    pub(crate) win_mm: Sprite,
    pub(crate) win_mr: Sprite,
    pub(crate) win_bl: Sprite,
    pub(crate) win_bm: Sprite,
    pub(crate) win_br: Sprite,
    pub(crate) win_tl: Sprite,
    pub(crate) win_tm: Sprite,
    pub(crate) win_tr: Sprite,
    /// `#12`: 56x23 crystal-blue button (normal).
    pub(crate) btn_normal: Sprite,
    /// `#13`: 56x23 crystal-blue button (hover / active glow).
    pub(crate) btn_hover: Sprite,
    /// `#15`: 56x23 metallic gunmetal-gray button (used for set rapid-fire keycaps).
    pub(crate) btn_gray: Sprite,
    /// `#27`: 216x40 cyan-bordered focus box (used for key capture prompt).
    pub(crate) focus_box: Sprite,
    /// `#38`/`#39`: 15x15 ice-blue right-arrow fold button (collapsed).
    pub(crate) fold_right: Sprite,
    pub(crate) fold_right_hover: Sprite,
    /// `#59`/`#60`: 17x16 ice-blue down-arrow fold button (expanded).
    pub(crate) fold_down: Sprite,
    pub(crate) fold_down_hover: Sprite,
    /// `#276`: 12x12 native warm-gold `×` close icon.
    pub(crate) close_normal: Sprite,
    /// `#277`: 18x17 native cyan-framed `×` close icon (hover).
    pub(crate) close_hover: Sprite,
    /// `#280`: 28x28 native amber-gold active slot (used for `?` capture placeholder).
    pub(crate) slot_gold: Sprite,
    /// `#358`/`#360`: 19x19 native gold-bordered checkbox (unchecked / checked).
    pub(crate) checkbox_off: Sprite,
    pub(crate) checkbox_on: Sprite,
}

#[cfg(any(windows, test))]
impl NativeUiSprites {
    pub(crate) fn load_from_game_dir(base_dir: &Path) -> Result<Self, String> {
        let npk_path = base_dir
            .join("ImagePacks2")
            .join("sprite_interface2_common.NPK");
        let data = fs::read(&npk_path)
            .map_err(|err| format!("failed to read {}: {err}", npk_path.display()))?;
        Self::from_npk_bytes(&data)
    }

    pub(crate) fn from_npk_bytes(data: &[u8]) -> Result<Self, String> {
        let img_slice = first_img_slice(data)?;
        let wanted = [
            3usize, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 27, 38, 39, 59, 60, 276, 277, 280, 358,
            360,
        ];
        let mut decoded = decode_selected_frames(img_slice, &wanted)?;

        let take = |target: usize, list: &mut Vec<(usize, Sprite)>| -> Result<Sprite, String> {
            let pos = list
                .iter()
                .position(|(idx, _)| *idx == target)
                .ok_or_else(|| format!("missing frame #{target} in windowcommon.img"))?;
            Ok(list.swap_remove(pos).1)
        };

        Ok(Self {
            win_ml: take(3, &mut decoded)?,
            win_mm: take(4, &mut decoded)?,
            win_mr: take(5, &mut decoded)?,
            win_bl: take(6, &mut decoded)?,
            win_bm: take(7, &mut decoded)?,
            win_br: take(8, &mut decoded)?,
            win_tl: take(9, &mut decoded)?,
            win_tm: take(10, &mut decoded)?,
            win_tr: take(11, &mut decoded)?,
            btn_normal: take(12, &mut decoded)?,
            btn_hover: take(13, &mut decoded)?,
            btn_gray: take(15, &mut decoded)?,
            focus_box: take(27, &mut decoded)?,
            fold_right: take(38, &mut decoded)?,
            fold_right_hover: take(39, &mut decoded)?,
            fold_down: take(59, &mut decoded)?,
            fold_down_hover: take(60, &mut decoded)?,
            close_normal: take(276, &mut decoded)?,
            close_hover: take(277, &mut decoded)?,
            slot_gold: take(280, &mut decoded)?,
            checkbox_off: take(358, &mut decoded)?,
            checkbox_on: take(360, &mut decoded)?,
        })
    }

    /// Loads the default `32x32` DNF glove cursor (frame `#0` of `cursor.img`) from
    /// `ImagePacks2\sprite_interface_newstyle_windows.NPK` so the overlay can composite
    /// the cursor on top of itself without being obscured by `Flip`-stage drawing.
    pub(crate) fn load_cursor_from_game_dir(base_dir: &Path) -> Result<Sprite, String> {
        let npk_path = base_dir
            .join("ImagePacks2")
            .join("sprite_interface_newstyle_windows.NPK");
        let data = fs::read(&npk_path)
            .map_err(|err| format!("failed to read {}: {err}", npk_path.display()))?;
        Self::cursor_from_npk_bytes(&data)
    }

    pub(crate) fn cursor_from_npk_bytes(data: &[u8]) -> Result<Sprite, String> {
        let img_slice = find_img_slice(data, "/cursor.img")?;
        let mut decoded = decode_selected_frames(img_slice, &[0])?;
        decoded
            .pop()
            .map(|(_, sp)| sp)
            .ok_or_else(|| "missing frame #0 in cursor.img".to_owned())
    }
}

#[cfg(any(windows, test))]
fn decode_npk_entry_name(raw: &[u8]) -> String {
    let mut out = Vec::with_capacity(raw.len());
    for (i, &b) in raw.iter().enumerate() {
        let key_byte = if i < NPK_NAME_KEY_PREFIX.len() {
            NPK_NAME_KEY_PREFIX[i]
        } else if i == 255 {
            0
        } else {
            b"DNF"[(i - NPK_NAME_KEY_PREFIX.len()) % 3]
        };
        let dec = b ^ key_byte;
        if dec == 0 {
            break;
        }
        out.push(dec);
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(any(windows, test))]
fn find_img_slice<'a>(npk: &'a [u8], suffix: &str) -> Result<&'a [u8], String> {
    if npk.len() < 20 || &npk[..16] != NPK_MAGIC {
        return Err("invalid NPK header".to_owned());
    }
    let count = read_u32(npk, 16).ok_or("truncated NPK count")? as usize;
    let mut pos = 20usize;
    for _ in 0..count {
        let off = read_u32(npk, pos).ok_or("truncated entry offset")? as usize;
        let size = read_u32(npk, pos + 4).ok_or("truncated entry size")? as usize;
        let name_bytes = npk
            .get(pos + 8..pos + 264)
            .ok_or("truncated entry name table")?;
        pos += 264;
        let name = decode_npk_entry_name(name_bytes);
        if name.ends_with(suffix) {
            let end = off.checked_add(size).ok_or("NPK entry overflow")?;
            return npk
                .get(off..end)
                .ok_or_else(|| "NPK entry out of bounds".to_owned());
        }
    }
    Err(format!("NPK entry ending with {suffix} not found"))
}

#[cfg(any(windows, test))]
fn read_u32(bytes: &[u8], off: usize) -> Option<u32> {
    let chunk: [u8; 4] = bytes.get(off..off + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(chunk))
}

#[cfg(any(windows, test))]
fn first_img_slice(npk: &[u8]) -> Result<&[u8], String> {
    if npk.len() < 28 || &npk[..16] != NPK_MAGIC {
        return Err("invalid NPK header".to_owned());
    }
    let count = read_u32(npk, 16).ok_or("truncated NPK count")?;
    if count == 0 {
        return Err("empty NPK".to_owned());
    }
    let off = read_u32(npk, 20).ok_or("truncated entry offset")? as usize;
    let size = read_u32(npk, 24).ok_or("truncated entry size")? as usize;
    let end = off.checked_add(size).ok_or("NPK entry overflow")?;
    npk.get(off..end)
        .ok_or_else(|| "NPK entry out of bounds".to_owned())
}

#[cfg(any(windows, test))]
enum FrameHeader {
    Link,
    Raw {
        fmt: u32,
        comp: u32,
        w: usize,
        h: usize,
        size: usize,
    },
}

#[cfg(any(windows, test))]
fn decode_selected_frames(img: &[u8], wanted: &[usize]) -> Result<Vec<(usize, Sprite)>, String> {
    if img.len() < 32 || &img[..16] != IMG_MAGIC {
        return Err("invalid IMG header".to_owned());
    }
    let version = read_u32(img, 24).ok_or("truncated IMG version")?;
    let count = read_u32(img, 28).ok_or("truncated IMG frame count")? as usize;

    let mut pos = 32usize;
    if version == 4 {
        let pal_cnt = read_u32(img, pos).ok_or("truncated v4 palette")? as usize;
        pos = pos.checked_add(4 + pal_cnt * 4).ok_or("palette overflow")?;
    }

    let mut headers = Vec::with_capacity(count);
    for _ in 0..count {
        let fmt = read_u32(img, pos).ok_or("truncated frame format")?;
        pos += 4;
        if fmt == 0x11 {
            pos += 4;
            headers.push(FrameHeader::Link);
        } else {
            let comp = read_u32(img, pos).ok_or("truncated comp")?;
            let w = read_u32(img, pos + 4).ok_or("truncated width")? as usize;
            let h = read_u32(img, pos + 8).ok_or("truncated height")? as usize;
            let size = read_u32(img, pos + 12).ok_or("truncated size")? as usize;
            pos += 32;
            headers.push(FrameHeader::Raw {
                fmt,
                comp,
                w,
                h,
                size,
            });
        }
    }

    let mut data_pos = pos;
    let mut out = Vec::with_capacity(wanted.len());
    for (idx, hdr) in headers.into_iter().enumerate() {
        let FrameHeader::Raw {
            fmt,
            comp,
            w,
            h,
            size,
        } = hdr
        else {
            continue;
        };
        let end = data_pos.checked_add(size).ok_or("frame data overflow")?;
        let raw_slice = img
            .get(data_pos..end)
            .ok_or_else(|| format!("frame #{idx} out of bounds"))?;
        data_pos = end;

        if !wanted.contains(&idx) {
            continue;
        }

        let owned;
        let bytes = if comp == 6 {
            owned = miniz_oxide::inflate::decompress_to_vec_zlib(raw_slice)
                .map_err(|err| format!("zlib inflate failed on frame #{idx}: {err:?}"))?;
            owned.as_slice()
        } else {
            raw_slice
        };

        let pixels = decode_pixels(fmt, w, h, bytes)?;
        out.push((
            idx,
            Sprite {
                width: w,
                height: h,
                pixels,
            },
        ));
    }

    Ok(out)
}

#[cfg(any(windows, test))]
fn decode_pixels(fmt: u32, width: usize, height: usize, raw: &[u8]) -> Result<Vec<u32>, String> {
    let total = width.checked_mul(height).ok_or("pixel count overflow")?;
    let mut pixels = vec![0u32; total];
    match fmt {
        0x10 => {
            // ARGB8888 stored as little-endian BGRA bytes -> u32 0xAA_RR_GG_BB directly.
            for (i, dst) in pixels.iter_mut().enumerate() {
                let off = i * 4;
                if off + 4 <= raw.len() {
                    *dst = u32::from_le_bytes([raw[off], raw[off + 1], raw[off + 2], raw[off + 3]]);
                }
            }
        }
        0x0F => {
            // ARGB4444
            for (i, dst) in pixels.iter_mut().enumerate() {
                let off = i * 2;
                if off + 2 <= raw.len() {
                    let val = u32::from(u16::from_le_bytes([raw[off], raw[off + 1]]));
                    let blue = (val & 0xF) * 17;
                    let green = ((val >> 4) & 0xF) * 17;
                    let red = ((val >> 8) & 0xF) * 17;
                    let alpha = ((val >> 12) & 0xF) * 17;
                    *dst = (alpha << 24) | (red << 16) | (green << 8) | blue;
                }
            }
        }
        0x0E => {
            // ARGB1555
            for (i, dst) in pixels.iter_mut().enumerate() {
                let off = i * 2;
                if off + 2 <= raw.len() {
                    let val = u32::from(u16::from_le_bytes([raw[off], raw[off + 1]]));
                    let blue = (val & 0x1F) * 255 / 31;
                    let green = ((val >> 5) & 0x1F) * 255 / 31;
                    let red = ((val >> 10) & 0x1F) * 255 / 31;
                    let alpha = if (val >> 15) != 0 { 0xFF } else { 0x00 };
                    *dst = (alpha << 24) | (red << 16) | (green << 8) | blue;
                }
            }
        }
        other => return Err(format!("unsupported IMG pixel format {other:#x}")),
    }
    Ok(pixels)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::NativeUiSprites;

    #[test]
    fn decodes_extracted_windowcommon_npk_if_present() {
        let sample = Path::new("/tmp/dnf_npk/sprite_interface2_common.NPK");
        if !sample.exists() {
            return;
        }
        let data = std::fs::read(sample).expect("read sample NPK");
        let sprites = NativeUiSprites::from_npk_bytes(&data).expect("decode native sprites");
        assert_eq!((sprites.win_tl.width, sprites.win_tl.height), (100, 26));
        assert_eq!((sprites.win_tm.width, sprites.win_tm.height), (12, 26));
        assert_eq!((sprites.win_tr.width, sprites.win_tr.height), (66, 26));
        assert_eq!((sprites.win_bl.width, sprites.win_bl.height), (10, 11));
        assert_eq!((sprites.win_br.width, sprites.win_br.height), (10, 11));
        assert_eq!(
            (sprites.btn_normal.width, sprites.btn_normal.height),
            (56, 23)
        );
        assert_eq!((sprites.btn_gray.width, sprites.btn_gray.height), (56, 23));
        assert_eq!(
            (sprites.fold_down.width, sprites.fold_down.height),
            (17, 16)
        );
        assert_eq!(
            (sprites.fold_right.width, sprites.fold_right.height),
            (15, 15)
        );
        assert_eq!(
            (sprites.checkbox_on.width, sprites.checkbox_on.height),
            (19, 19)
        );
        assert_eq!(
            (sprites.checkbox_off.width, sprites.checkbox_off.height),
            (19, 19)
        );
        assert_eq!(
            (sprites.close_normal.width, sprites.close_normal.height),
            (12, 12)
        );
        assert_eq!(
            (sprites.close_hover.width, sprites.close_hover.height),
            (18, 17)
        );
        assert_eq!(
            (sprites.slot_gold.width, sprites.slot_gold.height),
            (28, 28)
        );

        let cursor_npk = Path::new("/tmp/dnf_npk/sprite_interface_newstyle_windows.NPK");
        if cursor_npk.exists() {
            let cdata = std::fs::read(cursor_npk).expect("read cursor NPK");
            let cursor =
                NativeUiSprites::cursor_from_npk_bytes(&cdata).expect("decode cursor frame #0");
            assert_eq!((cursor.width, cursor.height), (32, 32));
        }
    }
}
