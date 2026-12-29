#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rect {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) w: i32,
    pub(crate) h: i32,
}

#[cfg(any(windows, test))]
impl Rect {
    pub(crate) const fn contains(self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

/// Logical anchor of the overlay texture in 800x600 game viewport coordinates (directly below `活动`).
#[cfg(any(windows, test))]
pub(crate) const OVERLAY_ORIGIN_X: i32 = 4;
#[cfg(any(windows, test))]
pub(crate) const OVERLAY_ORIGIN_Y: i32 = 28;
#[cfg(windows)]
pub(crate) const TEX_W: i32 = 228;
#[cfg(any(windows, test))]
pub(crate) const TEX_H: i32 = 344;

/// Native `windowcommon.img` frame `#12`/`#13` button size (`56x23`).
#[cfg(any(windows, test))]
pub(crate) const BTN_RECT: Rect = Rect {
    x: OVERLAY_ORIGIN_X,
    y: OVERLAY_ORIGIN_Y,
    w: 56,
    h: 23,
};

#[cfg(any(windows, test))]
pub(crate) const PANEL_X: i32 = OVERLAY_ORIGIN_X;
#[cfg(any(windows, test))]
pub(crate) const PANEL_Y: i32 = OVERLAY_ORIGIN_Y + 26;
#[cfg(any(windows, test))]
pub(crate) const PANEL_W: i32 = 222;
#[cfg(any(windows, test))]
const TITLE_H: i32 = 26;
#[cfg(any(windows, test))]
const INNER_X: i32 = PANEL_X + 12;
#[cfg(any(windows, test))]
const INNER_Y: i32 = PANEL_Y + TITLE_H + 3;
#[cfg(any(windows, test))]
const INNER_W: i32 = PANEL_W - 24;
#[cfg(any(windows, test))]
const ITEM_HEAD_H: i32 = 26;
#[cfg(any(windows, test))]
const CHIP_W: i32 = 26;
#[cfg(any(windows, test))]
const CHIP_H: i32 = 23;
#[cfg(any(windows, test))]
const CHIP_GAP_X: i32 = 6;
#[cfg(any(windows, test))]
const CHIP_GAP_Y: i32 = 6;
#[cfg(any(windows, test))]
use crate::config::{MAX_PICKUP_CODES, MAX_RAPID_FIRE_KEYS, PickupRange};

#[cfg(any(windows, test))]
const CHIPS_PER_ROW: usize = 6;

#[cfg(any(windows, test))]
pub(crate) const CLOSE_RECT: Rect = Rect {
    x: PANEL_X + PANEL_W - 23,
    y: PANEL_Y + 4,
    w: 18,
    h: 17,
};

#[cfg(any(windows, test))]
pub(crate) const RF_HEAD_RECT: Rect = Rect {
    x: INNER_X + 1,
    y: INNER_Y + 2,
    w: INNER_W - 2,
    h: ITEM_HEAD_H,
};

#[cfg(any(windows, test))]
pub(crate) const RF_CHECK_RECT: Rect = Rect {
    x: INNER_X + 7,
    y: INNER_Y + 6,
    w: 17,
    h: 17,
};

#[cfg(any(windows, test))]
pub(crate) fn chip_rect(index: usize) -> Rect {
    let row = index / CHIPS_PER_ROW;
    let col = index % CHIPS_PER_ROW;
    Rect {
        x: INNER_X + 6 + (col as i32) * (CHIP_W + CHIP_GAP_X),
        y: INNER_Y + ITEM_HEAD_H + 10 + (row as i32) * (CHIP_H + CHIP_GAP_Y),
        w: CHIP_W,
        h: CHIP_H,
    }
}

#[cfg(any(windows, test))]
pub(crate) fn add_btn_rect(key_count: usize) -> Rect {
    chip_rect(key_count)
}

/// Foldable feature groups; at most one is unfolded so the panel stays short.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Section {
    RapidFire,
    AutoPickup,
}

/// What the keyboard is currently typing into, if anything.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InputMode {
    None,
    RapidFireKey,
    PickupCode,
}

/// Everything that decides where the panel controls are.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy)]
pub(crate) struct PanelView<'a> {
    pub(crate) expanded: Option<Section>,
    pub(crate) input: InputMode,
    pub(crate) keys: &'a [char],
    pub(crate) codes_only: bool,
    pub(crate) codes: &'a [u32],
}

#[cfg(any(windows, test))]
const FOLDED_BOX_H: i32 = ITEM_HEAD_H + 5;
#[cfg(any(windows, test))]
const BOX_GAP: i32 = 4;
#[cfg(any(windows, test))]
const CODES_PER_ROW: usize = 3;
#[cfg(any(windows, test))]
const CODE_W: i32 = 58;
/// Offsets below the top of the auto pickup box.
#[cfg(any(windows, test))]
const AP_RANGE_Y: i32 = ITEM_HEAD_H + 10;
#[cfg(any(windows, test))]
const AP_CODES_ONLY_Y: i32 = AP_RANGE_Y + CHIP_H + 7;
#[cfg(any(windows, test))]
const AP_CODES_Y: i32 = AP_CODES_ONLY_Y + 17 + 7;

#[cfg(any(windows, test))]
impl PanelView<'_> {
    fn has_key_slot(&self) -> bool {
        self.input == InputMode::RapidFireKey || self.keys.len() < MAX_RAPID_FIRE_KEYS
    }

    pub(crate) fn rf_box(&self) -> Rect {
        let h = if self.expanded == Some(Section::RapidFire) {
            let slot_count = (self.keys.len() + usize::from(self.has_key_slot())).max(1);
            let rows = slot_count.div_ceil(CHIPS_PER_ROW) as i32;
            let chips_h = rows * CHIP_H + (rows - 1) * CHIP_GAP_Y;
            let bottom_h = if self.input == InputMode::RapidFireKey {
                28
            } else {
                32
            };
            ITEM_HEAD_H + 10 + chips_h + 7 + bottom_h + 6
        } else {
            FOLDED_BOX_H
        };
        Rect {
            x: INNER_X,
            y: INNER_Y,
            w: INNER_W,
            h,
        }
    }

    pub(crate) fn ap_box(&self) -> Rect {
        let rf = self.rf_box();
        let y = rf.y + rf.h + BOX_GAP;
        let h = if self.expanded == Some(Section::AutoPickup) {
            self.ap_hint_y(y) - y + 24 + 4
        } else {
            FOLDED_BOX_H
        };
        Rect {
            x: INNER_X,
            y,
            w: INNER_W,
            h,
        }
    }

    /// Top of the hint line / code input box closing the auto pickup group.
    fn ap_hint_y(&self, box_y: i32) -> i32 {
        if !self.codes_only {
            return box_y + AP_CODES_Y;
        }
        let slots = self.codes.len() + usize::from(self.codes.len() < MAX_PICKUP_CODES);
        let rows = slots.div_ceil(CODES_PER_ROW) as i32;
        box_y + AP_CODES_Y + rows * (CHIP_H + CHIP_GAP_Y)
    }

    pub(crate) fn ap_hint_rect(&self) -> Rect {
        Rect {
            x: INNER_X + 6,
            y: self.ap_hint_y(self.ap_box().y),
            w: INNER_W - 12,
            h: 24,
        }
    }

    pub(crate) fn ap_head_rect(&self) -> Rect {
        let b = self.ap_box();
        Rect {
            x: b.x + 1,
            y: b.y + 2,
            w: b.w - 2,
            h: ITEM_HEAD_H,
        }
    }

    pub(crate) fn ap_check_rect(&self) -> Rect {
        let b = self.ap_box();
        Rect {
            x: b.x + 7,
            y: b.y + 6,
            w: 17,
            h: 17,
        }
    }

    pub(crate) fn range_rect(&self, range: PickupRange) -> Rect {
        let col = match range {
            PickupRange::Room => 0,
            PickupRange::Foot => 1,
        };
        Rect {
            x: INNER_X + 6 + col * (56 + CHIP_GAP_X),
            y: self.ap_box().y + AP_RANGE_Y,
            w: 56,
            h: CHIP_H,
        }
    }

    pub(crate) fn codes_only_check_rect(&self) -> Rect {
        Rect {
            x: INNER_X + 7,
            y: self.ap_box().y + AP_CODES_ONLY_Y,
            w: 17,
            h: 17,
        }
    }

    /// Clickable checkbox plus its label.
    pub(crate) fn codes_only_row_rect(&self) -> Rect {
        Rect {
            w: INNER_W - 14,
            ..self.codes_only_check_rect()
        }
    }

    /// Slot `index` of the code list; the slot after the last code holds the `+` button.
    pub(crate) fn code_rect(&self, index: usize) -> Rect {
        let row = (index / CODES_PER_ROW) as i32;
        let col = (index % CODES_PER_ROW) as i32;
        Rect {
            x: INNER_X + 6 + col * (CODE_W + CHIP_GAP_X),
            y: self.ap_box().y + AP_CODES_Y + row * (CHIP_H + CHIP_GAP_Y),
            w: CODE_W,
            h: CHIP_H,
        }
    }

    pub(crate) fn panel_rect(&self) -> Rect {
        let ap = self.ap_box();
        Rect {
            x: PANEL_X,
            y: PANEL_Y,
            w: PANEL_W,
            // Boxes + bottom gap (2) + bottom cap (11)
            h: ap.y + ap.h - PANEL_Y + 2 + 11,
        }
    }
}

#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HitTarget {
    None,
    TogglePanelBtn,
    CloseBtn,
    RapidFireCheckbox,
    RapidFireHeader,
    RemoveKey(char),
    AddKeyBtn,
    PickupCheckbox,
    PickupHeader,
    PickupRange(PickupRange),
    PickupCodesOnly,
    RemoveCode(u32),
    AddCodeBtn,
    PanelBackground,
}

#[cfg(any(windows, test))]
pub(crate) fn hit_test(panel_open: bool, view: &PanelView<'_>, x: i32, y: i32) -> HitTarget {
    if BTN_RECT.contains(x, y) {
        return HitTarget::TogglePanelBtn;
    }
    if !panel_open || !view.panel_rect().contains(x, y) {
        return HitTarget::None;
    }
    if CLOSE_RECT.contains(x, y) {
        return HitTarget::CloseBtn;
    }
    if RF_CHECK_RECT.contains(x, y) {
        return HitTarget::RapidFireCheckbox;
    }
    if RF_HEAD_RECT.contains(x, y) {
        return HitTarget::RapidFireHeader;
    }
    if view.ap_check_rect().contains(x, y) {
        return HitTarget::PickupCheckbox;
    }
    if view.ap_head_rect().contains(x, y) {
        return HitTarget::PickupHeader;
    }
    match view.expanded {
        Some(Section::RapidFire) => hit_test_rapid_fire(view, x, y),
        Some(Section::AutoPickup) => hit_test_auto_pickup(view, x, y),
        None => HitTarget::PanelBackground,
    }
}

#[cfg(any(windows, test))]
fn hit_test_rapid_fire(view: &PanelView<'_>, x: i32, y: i32) -> HitTarget {
    for (idx, &ch) in view.keys.iter().enumerate() {
        if chip_rect(idx).contains(x, y) {
            return HitTarget::RemoveKey(ch);
        }
    }
    if view.input != InputMode::RapidFireKey
        && view.keys.len() < MAX_RAPID_FIRE_KEYS
        && add_btn_rect(view.keys.len()).contains(x, y)
    {
        return HitTarget::AddKeyBtn;
    }
    HitTarget::PanelBackground
}

#[cfg(any(windows, test))]
fn hit_test_auto_pickup(view: &PanelView<'_>, x: i32, y: i32) -> HitTarget {
    for range in [PickupRange::Room, PickupRange::Foot] {
        if view.range_rect(range).contains(x, y) {
            return HitTarget::PickupRange(range);
        }
    }
    if view.codes_only_row_rect().contains(x, y) {
        return HitTarget::PickupCodesOnly;
    }
    if view.codes_only {
        for (idx, &code) in view.codes.iter().enumerate() {
            if view.code_rect(idx).contains(x, y) {
                return HitTarget::RemoveCode(code);
            }
        }
        if view.input != InputMode::PickupCode
            && view.codes.len() < MAX_PICKUP_CODES
            && view.code_rect(view.codes.len()).contains(x, y)
        {
            return HitTarget::AddCodeBtn;
        }
    }
    HitTarget::PanelBackground
}

/// Longest item code that can be typed; nine digits always fit both `u32` and the button.
#[cfg(any(windows, test))]
const MAX_CODE_DIGITS: usize = 9;

#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CodeKey {
    Digit(char),
    Backspace,
    Confirm,
    Cancel,
}

/// Edits the typed item code. Returns `false` once typing is finished.
#[cfg(any(windows, test))]
fn edit_code_input(input: &mut String, key: CodeKey) -> bool {
    match key {
        CodeKey::Digit(ch) => {
            if input == "0" {
                input.clear();
            }
            if input.len() < MAX_CODE_DIGITS {
                input.push(ch);
            }
            true
        }
        CodeKey::Backspace => {
            input.pop();
            true
        }
        CodeKey::Confirm => false,
        CodeKey::Cancel => {
            input.clear();
            false
        }
    }
}

#[cfg(any(windows, test))]
pub(crate) const fn is_in_game_state(state: i32) -> bool {
    // Verified on live 0627 client: 17 = splash, 6 = server/channel select, 0 = char select,
    // 1 = town / Seria's room, 2 = dungeon select, 3 = dungeon, 4/5 = PvP, etc.
    state >= 1 && state != 6 && state != 17
}

/// Returns `true` only in active combat scenes (Dungeon, PvP, Fair PvP, special battle modes),
/// matching `DNF.exe` `0x00753bc0`'s jump table (`0x00753c28`). Excludes Town (`1`),
/// Dungeon Select (`2`), Lobby (`0`/`6`/`17`), and non-combat transitions (`8`/`15`).
#[cfg(any(windows, test))]
pub(crate) const fn is_combat_game_state(state: i32) -> bool {
    matches!(state, 3..=5 | 7 | 9..=14 | 16)
}

/// Combat scenes that can have item drops: every scene above except PvP (`4`/`5`).
#[cfg(any(windows, test))]
pub(crate) const fn is_pickup_game_state(state: i32) -> bool {
    is_combat_game_state(state) && !matches!(state, 4 | 5)
}

#[cfg(any(windows, test))]
pub(crate) const fn vk_to_rapid_fire_char(vk: u32) -> Option<char> {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => Some((vk as u8) as char), // '0'..'9' | 'A'..'Z'
        _ => None,
    }
}

#[cfg(windows)]
pub(crate) use impl_win::{current_game_state, finish_key_capture, install, type_code_key};

#[cfg(windows)]
mod impl_win {
    use std::ffi::c_void;
    use std::mem::{size_of, transmute, zeroed};
    use std::path::Path;
    use std::ptr;
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicUsize, Ordering};
    use std::sync::{Mutex, OnceLock};

    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, CreateFontW,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, FW_BOLD, FW_NORMAL, GB2312_CHARSET, GdiFlush, HDC,
        HFONT, NONANTIALIASED_QUALITY, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
        TextOutW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, GWL_WNDPROC, GetClientRect, SetWindowLongW, WM_CHAR, WM_KEYDOWN, WM_KEYUP,
        WM_KILLFOCUS, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONDOWN,
        WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WNDPROC,
    };

    use super::{
        BTN_RECT, CHIP_H, CLOSE_RECT, CodeKey, HitTarget, InputMode, MAX_PICKUP_CODES,
        MAX_RAPID_FIRE_KEYS, OVERLAY_ORIGIN_X, OVERLAY_ORIGIN_Y, PanelView, RF_CHECK_RECT, Rect,
        Section, TEX_H, TEX_W, add_btn_rect, chip_rect, edit_code_input, hit_test,
        is_in_game_state, vk_to_rapid_fire_char,
    };
    use crate::auto_pickup;
    use crate::config::{AutoPickupConfig, PickupRange, RapidFireConfig};
    use crate::log;
    use crate::memory::patch_iat_slot;
    use crate::npk::{NativeUiSprites, Sprite};
    use crate::rapid_fire;

    /// `g_D3D9Renderer` vtable (`0x0184_C398`) slot `+0x0C`: `Flip`/`Present` wrapper.
    const RENDERER_VTABLE_FLIP_SLOT: usize = 0x0184_C3A4;
    const ORIG_RENDERER_FLIP_ADDR: usize = 0x011A_84F0;

    /// Verified 0627 (`1.180.2.1`) globals.
    const GLOBAL_D3D_DEVICE_PTR: usize = 0x01B4_5AB8;
    const GLOBAL_D3DPP_WIDTH: usize = 0x01B4_5A80;
    const GLOBAL_D3DPP_HEIGHT: usize = 0x01B4_5A84;
    const GLOBAL_MAIN_HWND: usize = 0x01B4_7358;
    const GLOBAL_GAME_MANAGER_PTR: usize = 0x01A5_E258;
    const GAME_STATE_ENC_OFFSET: usize = 0xA4;
    const GAME_STATE_SBOX_ADDR: usize = 0x0184_4458;

    const VK_ESCAPE: u32 = 0x1B;
    const VK_RETURN: u32 = 0x0D;

    /// D3D9 constants.
    const D3DFMT_A8R8G8B8: u32 = 21;
    const D3DPOOL_MANAGED: u32 = 1;
    const D3DPT_TRIANGLESTRIP: u32 = 5;
    const D3DFVF_XYZRHW_TEX1: u32 = 0x004 | 0x100;
    const D3DSBT_ALL: u32 = 1;

    const D3DRS_ZENABLE: u32 = 7;
    const D3DRS_ALPHATESTENABLE: u32 = 15;
    const D3DRS_SRCBLEND: u32 = 19;
    const D3DRS_DESTBLEND: u32 = 20;
    const D3DRS_CULLMODE: u32 = 22;
    const D3DRS_ALPHABLENDENABLE: u32 = 27;
    const D3DRS_LIGHTING: u32 = 137;
    const D3DRS_SCISSORTESTENABLE: u32 = 174;

    const D3DBLEND_SRCALPHA: u32 = 5;
    const D3DBLEND_INVSRCALPHA: u32 = 6;
    const D3DCULL_NONE: u32 = 1;

    const D3DTSS_COLOROP: u32 = 1;
    const D3DTSS_COLORARG1: u32 = 2;
    const D3DTSS_ALPHAOP: u32 = 4;
    const D3DTSS_ALPHAARG1: u32 = 5;
    const D3DTOP_SELECTARG1: u32 = 2;
    const D3DTA_TEXTURE: u32 = 2;

    const D3DSAMP_MAGFILTER: u32 = 5;
    const D3DSAMP_MINFILTER: u32 = 6;
    const D3DTEXF_POINT: u32 = 1;

    type RendererFlipFn =
        unsafe extern "fastcall" fn(*mut c_void, usize, usize, usize, usize) -> u32;

    #[repr(C)]
    struct D3dLockedRect {
        pitch: i32,
        bits: *mut u8,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Vertex {
        x: f32,
        y: f32,
        z: f32,
        rhw: f32,
        u: f32,
        v: f32,
    }

    struct UiState {
        panel_open: bool,
        expanded: Option<Section>,
        input: InputMode,
        code_input: String,
        suppress_vk: u32,
        hover: HitTarget,
        cursor_pos: Option<(i32, i32)>,
        dirty: bool,
        cached_device: usize,
        texture: usize,
        cursor_texture: usize,
        logged_first_render: bool,
    }

    impl UiState {
        const fn new() -> Self {
            Self {
                panel_open: false,
                expanded: Some(Section::RapidFire),
                input: InputMode::None,
                code_input: String::new(),
                suppress_vk: 0,
                hover: HitTarget::None,
                cursor_pos: None,
                dirty: true,
                cached_device: 0,
                texture: 0,
                cursor_texture: 0,
                logged_first_render: false,
            }
        }

        fn view<'a>(&self, rf: &'a RapidFireConfig, ap: &'a AutoPickupConfig) -> PanelView<'a> {
            PanelView {
                expanded: self.expanded,
                input: self.input,
                keys: &rf.keys,
                codes_only: ap.codes_only,
                codes: &ap.codes,
            }
        }

        fn toggle_section(&mut self, section: Section) {
            cancel_input(self);
            self.expanded = (self.expanded != Some(section)).then_some(section);
            self.dirty = true;
        }
    }

    static ORIG_FLIP: AtomicUsize = AtomicUsize::new(0);
    static ORIG_WNDPROC: AtomicIsize = AtomicIsize::new(0);
    static SUBCLASSED_HWND: AtomicUsize = AtomicUsize::new(0);
    static LAST_GAME_STATE: AtomicIsize = AtomicIsize::new(-1);
    static IN_GAME: AtomicBool = AtomicBool::new(false);
    static UI_STATE: OnceLock<Mutex<UiState>> = OnceLock::new();
    static NATIVE_SPRITES: OnceLock<Option<NativeUiSprites>> = OnceLock::new();
    static CURSOR_SPRITE: OnceLock<Option<Sprite>> = OnceLock::new();

    pub(crate) fn install(base_dir: &Path) {
        let sprites = match NativeUiSprites::load_from_game_dir(base_dir) {
            Ok(s) => {
                log::info(
                    "overlay_ui loaded native sprites from ImagePacks2\\sprite_interface2_common.NPK",
                );
                Some(s)
            }
            Err(err) => {
                log::info(&format!(
                    "overlay_ui native NPK load fallback ({err}); using procedural styling"
                ));
                None
            }
        };
        let _ = NATIVE_SPRITES.set(sprites);
        let cursor = match NativeUiSprites::load_cursor_from_game_dir(base_dir) {
            Ok(sp) => Some(sp),
            Err(err) => {
                log::info(&format!("overlay_ui cursor NPK load skipped ({err})"));
                None
            }
        };
        let _ = CURSOR_SPRITE.set(cursor);
        let _ = UI_STATE.set(Mutex::new(UiState::new()));

        let detour = hooked_renderer_flip as *const () as usize;

        // SAFETY: `RENDERER_VTABLE_FLIP_SLOT` is a verified 0627 `DNF.exe` vtable entry.
        let current = unsafe { *(RENDERER_VTABLE_FLIP_SLOT as *const usize) };
        if current == detour {
            log::info(&format!(
                "hook [overlay_ui] already installed @ {RENDERER_VTABLE_FLIP_SLOT:#010x}"
            ));
            return;
        }
        if current != ORIG_RENDERER_FLIP_ADDR {
            log::info(&format!(
                "hook [overlay_ui] skipped: unexpected vtable slot @ {RENDERER_VTABLE_FLIP_SLOT:#010x} (expected {ORIG_RENDERER_FLIP_ADDR:#010x}, actual {current:#010x})"
            ));
            return;
        }

        ORIG_FLIP.store(current, Ordering::Release);

        // SAFETY: Verified vtable slot inside 0627 `DNF.exe`; `detour` matches `__thiscall` ABI.
        match unsafe { patch_iat_slot(RENDERER_VTABLE_FLIP_SLOT, detour) } {
            Ok(prev) => {
                log::info(&format!(
                    "hook [overlay_ui] installed @ {RENDERER_VTABLE_FLIP_SLOT:#010x} ({prev:#010x} -> {detour:#010x})"
                ));
            }
            Err(err) => {
                log::info(&format!("hook [overlay_ui] skipped: {err}"));
            }
        }
    }

    fn read_in_game_state() -> bool {
        // SAFETY: `GLOBAL_GAME_MANAGER_PTR` and `GAME_STATE_SBOX_ADDR` are verified 0627 globals.
        unsafe {
            let gm = *(GLOBAL_GAME_MANAGER_PTR as *const *const u8);
            if gm.is_null() {
                return false;
            }
            let enc = ptr::read_unaligned(gm.add(GAME_STATE_ENC_OFFSET).cast::<[u8; 4]>());
            let sbox = std::slice::from_raw_parts(GAME_STATE_SBOX_ADDR as *const u8, 256);
            let dec = [
                sbox[usize::from(enc[0])],
                sbox[usize::from(enc[1])].wrapping_sub(1),
                sbox[usize::from(enc[2])].wrapping_sub(2),
                sbox[usize::from(enc[3])].wrapping_sub(3),
            ];
            let state = i32::from_le_bytes(dec);
            let prev = LAST_GAME_STATE.swap(state as isize, Ordering::AcqRel);
            if prev != state as isize {
                log::info(&format!(
                    "overlay game_state changed: {prev} -> {state} (in_game={})",
                    is_in_game_state(state)
                ));
            }
            is_in_game_state(state)
        }
    }

    fn ensure_wndproc_subclassed() {
        // SAFETY: `GLOBAL_MAIN_HWND` is a verified 0627 global holding the main window `HWND`.
        let hwnd = unsafe { *(GLOBAL_MAIN_HWND as *const HWND) };
        if hwnd.is_null() {
            return;
        }
        let hwnd_addr = hwnd as usize;
        if SUBCLASSED_HWND.load(Ordering::Acquire) == hwnd_addr {
            return;
        }

        // SAFETY: Subclassing the game's main window on the UI/render thread with a valid WndProc.
        let prev = unsafe {
            SetWindowLongW(
                hwnd,
                GWL_WNDPROC,
                hooked_wndproc as *const () as usize as i32,
            )
        };
        if prev != 0 {
            ORIG_WNDPROC.store(prev as isize, Ordering::Release);
            SUBCLASSED_HWND.store(hwnd_addr, Ordering::Release);
            log::info(&format!(
                "hook [overlay_wndproc] subclassed hwnd={hwnd_addr:#010x} (prev={prev:#010x})"
            ));
        }
    }

    fn client_to_logical(hwnd: HWND, lparam: LPARAM) -> (i32, i32) {
        let raw_x = i32::from((lparam & 0xFFFF) as i16);
        let raw_y = i32::from(((lparam >> 16) & 0xFFFF) as i16);

        let mut rc = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: `hwnd` is the valid subclassed window and `rc` is a valid stack `RECT`.
        let ok = unsafe { GetClientRect(hwnd, &raw mut rc) };
        let cw = rc.right - rc.left;
        let ch = rc.bottom - rc.top;

        // SAFETY: Verified 0627 `D3DPRESENT_PARAMETERS` width/height globals.
        let (bb_w, bb_h) = unsafe {
            let w = *(GLOBAL_D3DPP_WIDTH as *const u32) as i32;
            let h = *(GLOBAL_D3DPP_HEIGHT as *const u32) as i32;
            (if w > 0 { w } else { 800 }, if h > 0 { h } else { 600 })
        };

        if ok != 0 && cw > 0 && ch > 0 {
            (raw_x * bb_w / cw, raw_y * bb_h / ch)
        } else {
            (raw_x, raw_y)
        }
    }

    pub(crate) fn current_game_state() -> i32 {
        LAST_GAME_STATE.load(Ordering::Acquire) as i32
    }

    pub(crate) fn finish_key_capture(captured: Option<char>) {
        if let Some(mutex) = UI_STATE.get()
            && let Ok(mut ui) = mutex.lock()
        {
            ui.input = InputMode::None;
            ui.suppress_vk =
                captured.map_or(VK_ESCAPE, |ch| u32::from(ch.to_ascii_uppercase() as u8));
            ui.dirty = true;
        }
    }

    /// Feeds one key press into the item code input box. Returns `false` once it closed.
    pub(crate) fn type_code_key(key: CodeKey) -> bool {
        let Some(mutex) = UI_STATE.get() else {
            return false;
        };
        let Ok(mut ui) = mutex.lock() else {
            return false;
        };
        ui.dirty = true;
        if edit_code_input(&mut ui.code_input, key) {
            return true;
        }
        let code = ui.code_input.parse().ok();
        ui.suppress_vk = if key == CodeKey::Confirm {
            VK_RETURN
        } else {
            VK_ESCAPE
        };
        cancel_input(&mut ui);
        drop(ui);
        if let Some(code) = code {
            auto_pickup::add_code(code);
        }
        false
    }

    fn cancel_input(ui: &mut UiState) {
        match ui.input {
            InputMode::None => return,
            InputMode::RapidFireKey => rapid_fire::set_key_capture(false),
            InputMode::PickupCode => rapid_fire::set_code_input(false),
        }
        ui.input = InputMode::None;
        ui.code_input.clear();
        ui.dirty = true;
    }

    fn mark_dirty() {
        if let Some(mutex) = UI_STATE.get()
            && let Ok(mut ui) = mutex.lock()
        {
            ui.dirty = true;
        }
    }

    unsafe extern "system" fn hooked_wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if IN_GAME.load(Ordering::Acquire) {
            match msg {
                WM_KILLFOCUS => {
                    if let Some(mutex) = UI_STATE.get()
                        && let Ok(mut ui) = mutex.lock()
                    {
                        ui.suppress_vk = 0;
                        cancel_input(&mut ui);
                    }
                }
                WM_KEYDOWN | WM_SYSKEYDOWN => {
                    if let Some(mutex) = UI_STATE.get()
                        && let Ok(mut ui) = mutex.lock()
                    {
                        let vk = wparam as u32;
                        if ui.input == InputMode::PickupCode {
                            // Typed through DirectInput; see `rapid_fire`.
                            return 0;
                        }
                        if ui.input == InputMode::RapidFireKey {
                            if vk == VK_ESCAPE {
                                ui.suppress_vk = VK_ESCAPE;
                                rapid_fire::suppress_dik_until_release(0x01);
                                cancel_input(&mut ui);
                                log::info("overlay key capture cancelled (ESC)");
                                return 0;
                            }
                            if let Some(ch) = vk_to_rapid_fire_char(vk) {
                                ui.suppress_vk = vk;
                                if let Some(dik) = rapid_fire::char_to_dik(ch) {
                                    rapid_fire::suppress_dik_until_release(dik);
                                }
                                cancel_input(&mut ui);
                                drop(ui);
                                let cfg = rapid_fire::add_key(ch);
                                let labels: Vec<String> =
                                    cfg.keys.iter().map(char::to_string).collect();
                                log::info(&format!(
                                    "overlay captured rapid_fire key={ch}, keys=[{}]",
                                    labels.join(",")
                                ));
                                if let Ok(mut ui2) = mutex.lock() {
                                    ui2.dirty = true;
                                }
                                return 0;
                            }
                            // Swallow other keys while capturing so they don't trigger game actions.
                            return 0;
                        }
                        if ui.suppress_vk != 0 && vk == ui.suppress_vk {
                            return 0;
                        }
                    }
                }
                WM_CHAR => {
                    if let Some(mutex) = UI_STATE.get()
                        && let Ok(ui) = mutex.lock()
                        && (ui.input != InputMode::None || ui.suppress_vk != 0)
                    {
                        return 0;
                    }
                }
                WM_KEYUP | WM_SYSKEYUP => {
                    if let Some(mutex) = UI_STATE.get()
                        && let Ok(mut ui) = mutex.lock()
                    {
                        let vk = wparam as u32;
                        if ui.input != InputMode::None {
                            return 0;
                        }
                        if ui.suppress_vk != 0 && vk == ui.suppress_vk {
                            ui.suppress_vk = 0;
                            return 0;
                        }
                    }
                }
                WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP
                | WM_MOUSEWHEEL => {
                    let (x, y) = client_to_logical(hwnd, lparam);
                    let rf_cfg = rapid_fire::snapshot();
                    let ap_cfg = auto_pickup::snapshot();
                    if let Some(mutex) = UI_STATE.get()
                        && let Ok(mut ui) = mutex.lock()
                    {
                        ui.cursor_pos = Some((x, y));
                        let target = hit_test(ui.panel_open, &ui.view(&rf_cfg, &ap_cfg), x, y);
                        if msg == WM_MOUSEMOVE {
                            if ui.hover != target {
                                ui.hover = target;
                                ui.dirty = true;
                            }
                            // Never swallow WM_MOUSEMOVE: DNF.exe tracks its in-game cursor
                            // position from WM_MOUSEMOVE in the original WndProc.
                        } else if msg == WM_LBUTTONDOWN {
                            if target == HitTarget::None {
                                cancel_input(&mut ui);
                            } else {
                                match target {
                                    HitTarget::TogglePanelBtn => {
                                        ui.panel_open = !ui.panel_open;
                                        if !ui.panel_open {
                                            cancel_input(&mut ui);
                                        }
                                        ui.dirty = true;
                                        log::info(&format!(
                                            "overlay panel toggled: open={}",
                                            ui.panel_open
                                        ));
                                    }
                                    HitTarget::CloseBtn => {
                                        ui.panel_open = false;
                                        cancel_input(&mut ui);
                                        ui.dirty = true;
                                    }
                                    HitTarget::RapidFireCheckbox => {
                                        cancel_input(&mut ui);
                                        drop(ui);
                                        let cfg = rapid_fire::toggle_enabled();
                                        log::info(&format!(
                                            "overlay rapid_fire enabled={}",
                                            cfg.enabled
                                        ));
                                        if let Ok(mut ui2) = mutex.lock() {
                                            ui2.dirty = true;
                                        }
                                        return 0;
                                    }
                                    HitTarget::RapidFireHeader => {
                                        ui.toggle_section(Section::RapidFire);
                                    }
                                    HitTarget::RemoveKey(ch) => {
                                        cancel_input(&mut ui);
                                        drop(ui);
                                        let cfg = rapid_fire::remove_key(ch);
                                        let labels: Vec<String> =
                                            cfg.keys.iter().map(char::to_string).collect();
                                        log::info(&format!(
                                            "overlay removed rapid_fire key={ch}, keys=[{}]",
                                            labels.join(",")
                                        ));
                                        if let Ok(mut ui2) = mutex.lock() {
                                            ui2.dirty = true;
                                        }
                                        return 0;
                                    }
                                    HitTarget::AddKeyBtn => {
                                        cancel_input(&mut ui);
                                        ui.input = InputMode::RapidFireKey;
                                        ui.dirty = true;
                                        rapid_fire::set_key_capture(true);
                                        log::info("overlay entered rapid_fire key capture mode");
                                    }
                                    HitTarget::PickupHeader => {
                                        ui.toggle_section(Section::AutoPickup);
                                    }
                                    HitTarget::AddCodeBtn => {
                                        cancel_input(&mut ui);
                                        ui.input = InputMode::PickupCode;
                                        ui.dirty = true;
                                        rapid_fire::set_code_input(true);
                                    }
                                    HitTarget::PickupCheckbox
                                    | HitTarget::PickupRange(_)
                                    | HitTarget::PickupCodesOnly
                                    | HitTarget::RemoveCode(_) => {
                                        cancel_input(&mut ui);
                                        drop(ui);
                                        match target {
                                            HitTarget::PickupRange(range) => {
                                                auto_pickup::set_range(range)
                                            }
                                            HitTarget::PickupCodesOnly => {
                                                auto_pickup::toggle_codes_only()
                                            }
                                            HitTarget::RemoveCode(code) => {
                                                auto_pickup::remove_code(code)
                                            }
                                            _ => auto_pickup::toggle_enabled(),
                                        };
                                        mark_dirty();
                                        return 0;
                                    }
                                    HitTarget::PanelBackground | HitTarget::None => {}
                                }
                                return 0;
                            }
                        } else if target != HitTarget::None {
                            return 0;
                        }
                    }
                }
                _ => {}
            }
        }

        let prev = ORIG_WNDPROC.load(Ordering::Acquire);
        if prev != 0 {
            // SAFETY: Forwarding unhandled messages to the original `DNF.exe` WndProc.
            let orig: WNDPROC = unsafe { transmute(prev as usize) };
            // SAFETY: Calling original WndProc with exact forwarded arguments.
            return unsafe { CallWindowProcW(orig, hwnd, msg, wparam, lparam) };
        }
        0
    }

    unsafe extern "fastcall" fn hooked_renderer_flip(
        this_ptr: *mut c_void,
        edx: usize,
        dest_hwnd_override: usize,
        a2: usize,
        a3: usize,
    ) -> u32 {
        ensure_wndproc_subclassed();

        // Only render on the main viewport (skip detached auxiliary windows like external chat).
        // SAFETY: `GLOBAL_MAIN_HWND` is a verified 0627 global holding the main window `HWND`.
        let main_hwnd = unsafe { *(GLOBAL_MAIN_HWND as *const usize) };
        let is_main_viewport = dest_hwnd_override == 0 || dest_hwnd_override == main_hwnd;

        if is_main_viewport {
            let in_game = read_in_game_state();
            let was_in_game = IN_GAME.swap(in_game, Ordering::AcqRel);
            if was_in_game
                && !in_game
                && let Some(mutex) = UI_STATE.get()
                && let Ok(mut ui) = mutex.lock()
            {
                cancel_input(&mut ui);
                if ui.panel_open {
                    ui.panel_open = false;
                    ui.hover = HitTarget::None;
                    ui.dirty = true;
                }
            }

            if in_game && !this_ptr.is_null() {
                // SAFETY: `[this_ptr + 0x04]` is the renderer's initialized flag;
                // `GLOBAL_D3D_DEVICE_PTR` holds `IDirect3DDevice9*`.
                let (ready, device) = unsafe {
                    let ready = *this_ptr.cast::<u8>().add(4) != 0;
                    let device = *(GLOBAL_D3D_DEVICE_PTR as *const *mut c_void);
                    (ready, device)
                };
                if ready && !device.is_null() {
                    // SAFETY: `device` is the live `IDirect3DDevice9*` on the game's render thread.
                    unsafe { render_overlay(device) };
                }
            }
        }

        let orig_addr = ORIG_FLIP.load(Ordering::Acquire);
        if orig_addr != 0 {
            // SAFETY: `orig_addr` is the original `0x011A_84F0` renderer Flip function.
            let orig: RendererFlipFn = unsafe { transmute(orig_addr) };
            // SAFETY: Forwarding exact `this` and stack arguments to original Flip.
            return unsafe { orig(this_ptr, edx, dest_hwnd_override, a2, a3) };
        }
        0
    }

    // -----------------------------------------------------------------------
    // Minimal D3D9 COM vtable helpers
    // -----------------------------------------------------------------------

    #[inline]
    unsafe fn com_vtable(obj: *mut c_void) -> *const usize {
        // SAFETY: Every live COM object starts with a pointer to its vtable.
        unsafe { *(obj.cast::<*const usize>()) }
    }

    unsafe fn com_release(obj: *mut c_void) {
        if obj.is_null() {
            return;
        }
        // SAFETY: `IUnknown::Release` is vtable slot 2 (`__stdcall`).
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void) -> u32 =
                transmute(*com_vtable(obj).add(2));
            let _ = f(obj);
        }
    }

    unsafe fn d3d_create_texture(dev: *mut c_void, w: u32, h: u32) -> *mut c_void {
        type Fn = unsafe extern "system" fn(
            *mut c_void,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            *mut *mut c_void,
            *mut c_void,
        ) -> i32;
        let mut tex: *mut c_void = ptr::null_mut();
        // SAFETY: `IDirect3DDevice9::CreateTexture` is vtable slot 23.
        let hr = unsafe {
            let f: Fn = transmute(*com_vtable(dev).add(23));
            f(
                dev,
                w,
                h,
                1,
                0,
                D3DFMT_A8R8G8B8,
                D3DPOOL_MANAGED,
                &raw mut tex,
                ptr::null_mut(),
            )
        };
        if hr >= 0 { tex } else { ptr::null_mut() }
    }

    unsafe fn d3d_begin_scene(dev: *mut c_void) -> bool {
        // SAFETY: `IDirect3DDevice9::BeginScene` is vtable slot 41.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void) -> i32 =
                transmute(*com_vtable(dev).add(41));
            f(dev) >= 0
        }
    }

    unsafe fn d3d_end_scene(dev: *mut c_void) {
        // SAFETY: `IDirect3DDevice9::EndScene` is vtable slot 42.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void) -> i32 =
                transmute(*com_vtable(dev).add(42));
            let _ = f(dev);
        }
    }

    unsafe fn d3d_create_state_block(dev: *mut c_void) -> *mut c_void {
        let mut sb: *mut c_void = ptr::null_mut();
        // SAFETY: `IDirect3DDevice9::CreateStateBlock` is vtable slot 59.
        let hr = unsafe {
            let f: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
                transmute(*com_vtable(dev).add(59));
            f(dev, D3DSBT_ALL, &raw mut sb)
        };
        if hr >= 0 { sb } else { ptr::null_mut() }
    }

    unsafe fn sb_capture(sb: *mut c_void) {
        // SAFETY: `IDirect3DStateBlock9::Capture` is vtable slot 4.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void) -> i32 =
                transmute(*com_vtable(sb).add(4));
            let _ = f(sb);
        }
    }

    unsafe fn sb_apply(sb: *mut c_void) {
        // SAFETY: `IDirect3DStateBlock9::Apply` is vtable slot 5.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void) -> i32 =
                transmute(*com_vtable(sb).add(5));
            let _ = f(sb);
        }
    }

    unsafe fn d3d_set_rs(dev: *mut c_void, state: u32, val: u32) {
        // SAFETY: `IDirect3DDevice9::SetRenderState` is vtable slot 57.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, u32, u32) -> i32 =
                transmute(*com_vtable(dev).add(57));
            let _ = f(dev, state, val);
        }
    }

    unsafe fn d3d_set_tex(dev: *mut c_void, stage: u32, tex: *mut c_void) {
        // SAFETY: `IDirect3DDevice9::SetTexture` is vtable slot 65.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, u32, *mut c_void) -> i32 =
                transmute(*com_vtable(dev).add(65));
            let _ = f(dev, stage, tex);
        }
    }

    unsafe fn d3d_set_tss(dev: *mut c_void, stage: u32, ty: u32, val: u32) {
        // SAFETY: `IDirect3DDevice9::SetTextureStageState` is vtable slot 67.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, u32, u32, u32) -> i32 =
                transmute(*com_vtable(dev).add(67));
            let _ = f(dev, stage, ty, val);
        }
    }

    unsafe fn d3d_set_samp(dev: *mut c_void, sampler: u32, ty: u32, val: u32) {
        // SAFETY: `IDirect3DDevice9::SetSamplerState` is vtable slot 69.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, u32, u32, u32) -> i32 =
                transmute(*com_vtable(dev).add(69));
            let _ = f(dev, sampler, ty, val);
        }
    }

    unsafe fn d3d_draw_primitive_up(dev: *mut c_void, verts: &[Vertex; 4]) {
        // SAFETY: `IDirect3DDevice9::DrawPrimitiveUP` is vtable slot 83.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void, u32) -> i32 =
                transmute(*com_vtable(dev).add(83));
            let _ = f(
                dev,
                D3DPT_TRIANGLESTRIP,
                2,
                verts.as_ptr().cast::<c_void>(),
                size_of::<Vertex>() as u32,
            );
        }
    }

    unsafe fn d3d_set_fvf(dev: *mut c_void, fvf: u32) {
        // SAFETY: `IDirect3DDevice9::SetFVF` is vtable slot 89.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, u32) -> i32 =
                transmute(*com_vtable(dev).add(89));
            let _ = f(dev, fvf);
        }
    }

    unsafe fn d3d_set_vs(dev: *mut c_void, vs: *mut c_void) {
        // SAFETY: `IDirect3DDevice9::SetVertexShader` is vtable slot 92.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32 =
                transmute(*com_vtable(dev).add(92));
            let _ = f(dev, vs);
        }
    }

    unsafe fn d3d_set_ps(dev: *mut c_void, ps: *mut c_void) {
        // SAFETY: `IDirect3DDevice9::SetPixelShader` is vtable slot 107.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32 =
                transmute(*com_vtable(dev).add(107));
            let _ = f(dev, ps);
        }
    }

    unsafe fn tex_upload(tex: *mut c_void, pixels: &[u32], width: usize, height: usize) {
        let mut locked = D3dLockedRect {
            pitch: 0,
            bits: ptr::null_mut(),
        };
        // SAFETY: `IDirect3DTexture9::LockRect` is vtable slot 19.
        let hr = unsafe {
            let f: unsafe extern "system" fn(
                *mut c_void,
                u32,
                *mut D3dLockedRect,
                *const c_void,
                u32,
            ) -> i32 = transmute(*com_vtable(tex).add(19));
            f(tex, 0, &raw mut locked, ptr::null(), 0)
        };
        if hr < 0 || locked.bits.is_null() || locked.pitch <= 0 {
            return;
        }
        let pitch = locked.pitch as usize;
        for y in 0..height {
            let src = pixels[y * width..(y + 1) * width].as_ptr().cast::<u8>();
            // SAFETY: Destination row lies inside the locked `width x height` surface.
            unsafe {
                let dst = locked.bits.add(y * pitch);
                ptr::copy_nonoverlapping(src, dst, width * 4);
            }
        }
        // SAFETY: `IDirect3DTexture9::UnlockRect` is vtable slot 20.
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, u32) -> i32 =
                transmute(*com_vtable(tex).add(20));
            let _ = f(tex, 0);
        }
    }

    unsafe fn render_overlay(device: *mut c_void) {
        let Some(mutex) = UI_STATE.get() else {
            return;
        };
        let Ok(mut ui) = mutex.try_lock() else {
            return;
        };

        let dev_addr = device as usize;
        if ui.cached_device != dev_addr {
            if ui.texture != 0 {
                // SAFETY: Releasing stale texture from previous device instance.
                unsafe { com_release(ui.texture as *mut c_void) };
                ui.texture = 0;
            }
            if ui.cursor_texture != 0 {
                // SAFETY: Releasing stale cursor texture from previous device instance.
                unsafe { com_release(ui.cursor_texture as *mut c_void) };
                ui.cursor_texture = 0;
            }
            ui.cached_device = dev_addr;
            ui.dirty = true;
        }

        if ui.texture == 0 {
            // SAFETY: Creating `D3DPOOL_MANAGED` ARGB texture on live D3D9 device.
            let tex = unsafe { d3d_create_texture(device, TEX_W as u32, TEX_H as u32) };
            if tex.is_null() {
                return;
            }
            ui.texture = tex as usize;
            ui.dirty = true;
        }

        if ui.cursor_texture == 0
            && let Some(cursor_sp) = CURSOR_SPRITE.get().and_then(Option::as_ref)
        {
            // SAFETY: Creating `D3DPOOL_MANAGED` ARGB texture for the native DNF glove cursor.
            let ctex = unsafe {
                d3d_create_texture(device, cursor_sp.width as u32, cursor_sp.height as u32)
            };
            if !ctex.is_null() {
                // SAFETY: Uploading cursor BGRA pixels once to the managed texture.
                unsafe { tex_upload(ctex, &cursor_sp.pixels, cursor_sp.width, cursor_sp.height) };
                ui.cursor_texture = ctex as usize;
            }
        }

        let rf_cfg = rapid_fire::snapshot();
        let ap_cfg = auto_pickup::snapshot();
        let view = ui.view(&rf_cfg, &ap_cfg);
        let panel_open = ui.panel_open;
        let hover = ui.hover;
        let cursor_pos = ui.cursor_pos;
        let tex = ui.texture as *mut c_void;
        let cursor_tex = ui.cursor_texture as *mut c_void;

        if ui.dirty {
            let sprites = NATIVE_SPRITES.get().and_then(Option::as_ref);
            let pixels = rasterize_overlay(
                panel_open,
                &view,
                hover,
                rf_cfg.enabled,
                &ap_cfg,
                &ui.code_input,
                sprites,
            );
            // SAFETY: Uploading BGRA pixels to the managed texture.
            unsafe { tex_upload(tex, &pixels, TEX_W as usize, TEX_H as usize) };
            ui.dirty = false;
        }

        if !ui.logged_first_render {
            ui.logged_first_render = true;
            log::info(&format!(
                "overlay_ui first frame rendered (device={dev_addr:#010x})"
            ));
        }
        drop(ui);

        let cursor_quad = if !cursor_tex.is_null()
            && let Some((cx, cy)) = cursor_pos
            && let Some(cursor_sp) = CURSOR_SPRITE.get().and_then(Option::as_ref)
        {
            let cw = cursor_sp.width as i32;
            let ch = cursor_sp.height as i32;
            let overlaps =
                |rc: Rect| cx < rc.x + rc.w && cx + cw > rc.x && cy < rc.y + rc.h && cy + ch > rc.y;
            if overlaps(BTN_RECT) || (panel_open && overlaps(view.panel_rect())) {
                let lx0 = f32::from(cx as i16) - 0.5;
                let ly0 = f32::from(cy as i16) - 0.5;
                let lx1 = lx0 + f32::from(cw as i16);
                let ly1 = ly0 + f32::from(ch as i16);
                Some([
                    Vertex {
                        x: lx0,
                        y: ly0,
                        z: 0.0,
                        rhw: 1.0,
                        u: 0.0,
                        v: 0.0,
                    },
                    Vertex {
                        x: lx1,
                        y: ly0,
                        z: 0.0,
                        rhw: 1.0,
                        u: 1.0,
                        v: 0.0,
                    },
                    Vertex {
                        x: lx0,
                        y: ly1,
                        z: 0.0,
                        rhw: 1.0,
                        u: 0.0,
                        v: 1.0,
                    },
                    Vertex {
                        x: lx1,
                        y: ly1,
                        z: 0.0,
                        rhw: 1.0,
                        u: 1.0,
                        v: 1.0,
                    },
                ])
            } else {
                None
            }
        } else {
            None
        };

        let draw_w = f32::from(if panel_open { TEX_W } else { BTN_RECT.w } as i16);
        let draw_h = f32::from(if panel_open { TEX_H } else { BTN_RECT.h } as i16);
        let u1 = draw_w / f32::from(TEX_W as i16);
        let v1 = draw_h / f32::from(TEX_H as i16);
        let x0 = f32::from(OVERLAY_ORIGIN_X as i16) - 0.5;
        let y0 = f32::from(OVERLAY_ORIGIN_Y as i16) - 0.5;
        let x1 = x0 + draw_w;
        let y1 = y0 + draw_h;

        let verts = [
            Vertex {
                x: x0,
                y: y0,
                z: 0.0,
                rhw: 1.0,
                u: 0.0,
                v: 0.0,
            },
            Vertex {
                x: x1,
                y: y0,
                z: 0.0,
                rhw: 1.0,
                u: u1,
                v: 0.0,
            },
            Vertex {
                x: x0,
                y: y1,
                z: 0.0,
                rhw: 1.0,
                u: 0.0,
                v: v1,
            },
            Vertex {
                x: x1,
                y: y1,
                z: 0.0,
                rhw: 1.0,
                u: u1,
                v: v1,
            },
        ];

        // SAFETY: Saving full D3D9 pipeline state via `D3DSBT_ALL` StateBlock, drawing 1 quad
        // inside BeginScene/EndScene, and restoring everything before releasing the block.
        unsafe {
            let sb = d3d_create_state_block(device);
            if sb.is_null() {
                return;
            }
            sb_capture(sb);

            if d3d_begin_scene(device) {
                d3d_set_vs(device, ptr::null_mut());
                d3d_set_ps(device, ptr::null_mut());
                d3d_set_fvf(device, D3DFVF_XYZRHW_TEX1);
                d3d_set_tex(device, 0, tex);
                d3d_set_rs(device, D3DRS_ALPHABLENDENABLE, 1);
                d3d_set_rs(device, D3DRS_SRCBLEND, D3DBLEND_SRCALPHA);
                d3d_set_rs(device, D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA);
                d3d_set_rs(device, D3DRS_ZENABLE, 0);
                d3d_set_rs(device, D3DRS_CULLMODE, D3DCULL_NONE);
                d3d_set_rs(device, D3DRS_LIGHTING, 0);
                d3d_set_rs(device, D3DRS_ALPHATESTENABLE, 0);
                d3d_set_rs(device, D3DRS_SCISSORTESTENABLE, 0);
                d3d_set_tss(device, 0, D3DTSS_COLOROP, D3DTOP_SELECTARG1);
                d3d_set_tss(device, 0, D3DTSS_COLORARG1, D3DTA_TEXTURE);
                d3d_set_tss(device, 0, D3DTSS_ALPHAOP, D3DTOP_SELECTARG1);
                d3d_set_tss(device, 0, D3DTSS_ALPHAARG1, D3DTA_TEXTURE);
                d3d_set_samp(device, 0, D3DSAMP_MINFILTER, D3DTEXF_POINT);
                d3d_set_samp(device, 0, D3DSAMP_MAGFILTER, D3DTEXF_POINT);

                d3d_draw_primitive_up(device, &verts);
                if let Some(ref cverts) = cursor_quad {
                    d3d_set_tex(device, 0, cursor_tex);
                    d3d_draw_primitive_up(device, cverts);
                }
                d3d_end_scene(device);
            }

            sb_apply(sb);
            com_release(sb);
        }
    }

    // -----------------------------------------------------------------------
    // Native NPK sprite blitter + 3A-final UI rasterizer
    // -----------------------------------------------------------------------

    fn to_local(rc: Rect) -> Rect {
        Rect {
            x: rc.x - OVERLAY_ORIGIN_X,
            y: rc.y - OVERLAY_ORIGIN_Y,
            w: rc.w,
            h: rc.h,
        }
    }

    fn blend_px(buf: &mut [u32], px: i32, py: i32, src: u32) {
        if !(0..TEX_W).contains(&px) || !(0..TEX_H).contains(&py) {
            return;
        }
        let sa = (src >> 24) & 0xFF;
        if sa == 0 {
            return;
        }
        let idx = (py * TEX_W + px) as usize;
        if sa == 255 {
            buf[idx] = src;
            return;
        }
        let dst = buf[idx];
        let da = (dst >> 24) & 0xFF;
        let inv = 255 - sa;
        let out_a = (sa + (da * inv) / 255).min(255);
        let blend = |shift: u32| -> u32 {
            let sc = (src >> shift) & 0xFF;
            let dc = (dst >> shift) & 0xFF;
            (sc * sa + dc * inv) / 255
        };
        buf[idx] = (out_a << 24) | (blend(16) << 16) | (blend(8) << 8) | blend(0);
    }

    fn blit_sprite(buf: &mut [u32], sprite: &Sprite, dst: Rect) {
        if dst.w <= 0 || dst.h <= 0 || sprite.width == 0 || sprite.height == 0 {
            return;
        }
        for dy in 0..dst.h {
            let sy = (dy as usize * sprite.height) / (dst.h as usize);
            let row = sy * sprite.width;
            for dx in 0..dst.w {
                let sx = (dx as usize * sprite.width) / (dst.w as usize);
                blend_px(buf, dst.x + dx, dst.y + dy, sprite.pixels[row + sx]);
            }
        }
    }

    fn lerp_argb(top: u32, bot: u32, num: i32, den: i32) -> u32 {
        if den <= 0 {
            return top;
        }
        let mix = |shift: u32| -> u32 {
            let a = ((top >> shift) & 0xFF) as i32;
            let b = ((bot >> shift) & 0xFF) as i32;
            ((a + (b - a) * num / den).clamp(0, 255)) as u32
        };
        (mix(24) << 24) | (mix(16) << 16) | (mix(8) << 8) | mix(0)
    }

    fn fill_rect(buf: &mut [u32], rc: Rect, argb: u32) {
        let x0 = rc.x.max(0);
        let y0 = rc.y.max(0);
        let x1 = (rc.x + rc.w).min(TEX_W);
        let y1 = (rc.y + rc.h).min(TEX_H);
        for y in y0..y1 {
            let row = (y * TEX_W) as usize;
            for x in x0..x1 {
                buf[row + x as usize] = argb;
            }
        }
    }

    fn fill_vgrad(buf: &mut [u32], rc: Rect, top: u32, bot: u32) {
        if rc.h <= 0 || rc.w <= 0 {
            return;
        }
        let den = (rc.h - 1).max(1);
        for dy in 0..rc.h {
            let col = lerp_argb(top, bot, dy, den);
            fill_rect(
                buf,
                Rect {
                    x: rc.x,
                    y: rc.y + dy,
                    w: rc.w,
                    h: 1,
                },
                col,
            );
        }
    }

    fn stroke_rect(buf: &mut [u32], rc: Rect, argb: u32) {
        fill_rect(
            buf,
            Rect {
                x: rc.x,
                y: rc.y,
                w: rc.w,
                h: 1,
            },
            argb,
        );
        fill_rect(
            buf,
            Rect {
                x: rc.x,
                y: rc.y + rc.h - 1,
                w: rc.w,
                h: 1,
            },
            argb,
        );
        fill_rect(
            buf,
            Rect {
                x: rc.x,
                y: rc.y,
                w: 1,
                h: rc.h,
            },
            argb,
        );
        fill_rect(
            buf,
            Rect {
                x: rc.x + rc.w - 1,
                y: rc.y,
                w: 1,
                h: rc.h,
            },
            argb,
        );
    }

    fn blit_sprite_tiled(buf: &mut [u32], sprite: &Sprite, dst: Rect) {
        if dst.w <= 0 || dst.h <= 0 || sprite.width == 0 || sprite.height == 0 {
            return;
        }
        for dy in 0..dst.h {
            let sy = (dy as usize) % sprite.height;
            let row = sy * sprite.width;
            for dx in 0..dst.w {
                let sx = (dx as usize) % sprite.width;
                blend_px(buf, dst.x + dx, dst.y + dy, sprite.pixels[row + sx]);
            }
        }
    }

    /// Blits a wide native button sprite (`56x23`) as a crisp `dst.w x dst.h` square button
    /// by stitching its left half and right half seamlessly so all 4 rounded corners stay sharp.
    fn blit_button_caps(buf: &mut [u32], sprite: &Sprite, dst: Rect, brighten: bool) {
        if dst.w <= 0 || dst.h <= 0 || sprite.width < 2 || sprite.height == 0 {
            return;
        }
        let left_w = (dst.w / 2).min(sprite.width as i32);
        let right_w = (dst.w - left_w).min(sprite.width as i32);
        for dy in 0..dst.h {
            let sy = (dy as usize * sprite.height) / (dst.h as usize);
            let row = sy * sprite.width;
            for dx in 0..dst.w {
                let sx = if dx < left_w {
                    dx as usize
                } else {
                    sprite.width - (right_w as usize) + ((dx - left_w) as usize)
                };
                let mut px = sprite.pixels[row + sx];
                if brighten && (px >> 24) != 0 {
                    let a = px & 0xFF00_0000;
                    let r = (((px >> 16) & 0xFF) + 26).min(255);
                    let g = (((px >> 8) & 0xFF) + 26).min(255);
                    let b = ((px & 0xFF) + 26).min(255);
                    px = a | (r << 16) | (g << 8) | b;
                }
                blend_px(buf, dst.x + dx, dst.y + dy, px);
            }
        }
    }

    /// Draws the authentic DNF 0627 `windowcommon.img` 9-slice rounded window frame.
    fn draw_native_window_frame(buf: &mut [u32], panel: Rect, sp: &NativeUiSprites) {
        let tl_w = sp.win_tl.width as i32;
        let tr_w = sp.win_tr.width as i32;
        let top_h = sp.win_tl.height as i32;
        let mid_l_w = sp.win_ml.width as i32;
        let mid_r_w = sp.win_mr.width as i32;
        let bot_h = sp.win_bl.height as i32;
        let mid_h = (panel.h - top_h - bot_h).max(0);

        // Top title bar (`#9` + `#10` + `#11`)
        blit_sprite(
            buf,
            &sp.win_tl,
            Rect {
                x: panel.x,
                y: panel.y,
                w: tl_w,
                h: top_h,
            },
        );
        let tm_w = (panel.w - tl_w - tr_w).max(0);
        if tm_w > 0 {
            blit_sprite_tiled(
                buf,
                &sp.win_tm,
                Rect {
                    x: panel.x + tl_w,
                    y: panel.y,
                    w: tm_w,
                    h: top_h,
                },
            );
        }
        blit_sprite(
            buf,
            &sp.win_tr,
            Rect {
                x: panel.x + panel.w - tr_w,
                y: panel.y,
                w: tr_w,
                h: top_h,
            },
        );

        // Middle body (`#3` + `#4` + `#5`)
        if mid_h > 0 {
            let mid_y = panel.y + top_h;
            blit_sprite_tiled(
                buf,
                &sp.win_ml,
                Rect {
                    x: panel.x,
                    y: mid_y,
                    w: mid_l_w,
                    h: mid_h,
                },
            );
            let mc_w = (panel.w - mid_l_w - mid_r_w).max(0);
            if mc_w > 0 {
                blit_sprite_tiled(
                    buf,
                    &sp.win_mm,
                    Rect {
                        x: panel.x + mid_l_w,
                        y: mid_y,
                        w: mc_w,
                        h: mid_h,
                    },
                );
            }
            blit_sprite_tiled(
                buf,
                &sp.win_mr,
                Rect {
                    x: panel.x + panel.w - mid_r_w,
                    y: mid_y,
                    w: mid_r_w,
                    h: mid_h,
                },
            );
        }

        // Bottom rounded edge (`#6` + `#7` + `#8`)
        let bot_y = panel.y + panel.h - bot_h;
        blit_sprite(
            buf,
            &sp.win_bl,
            Rect {
                x: panel.x,
                y: bot_y,
                w: mid_l_w,
                h: bot_h,
            },
        );
        let bm_w = (panel.w - mid_l_w - mid_r_w).max(0);
        if bm_w > 0 {
            blit_sprite_tiled(
                buf,
                &sp.win_bm,
                Rect {
                    x: panel.x + mid_l_w,
                    y: bot_y,
                    w: bm_w,
                    h: bot_h,
                },
            );
        }
        blit_sprite(
            buf,
            &sp.win_br,
            Rect {
                x: panel.x + panel.w - mid_r_w,
                y: bot_y,
                w: mid_r_w,
                h: bot_h,
            },
        );
    }

    /// Draws a crisp pixel `+` centered inside `rc`.
    fn draw_plus_icon(buf: &mut [u32], rc: Rect, color: u32) {
        let cx = rc.x + rc.w / 2;
        let cy = rc.y + rc.h / 2;
        fill_rect(
            buf,
            Rect {
                x: cx - 4,
                y: cy,
                w: 9,
                h: 2,
            },
            0xFF04_1022,
        );
        fill_rect(
            buf,
            Rect {
                x: cx,
                y: cy - 4,
                w: 2,
                h: 9,
            },
            0xFF04_1022,
        );
        fill_rect(
            buf,
            Rect {
                x: cx - 4,
                y: cy - 1,
                w: 9,
                h: 2,
            },
            color,
        );
        fill_rect(
            buf,
            Rect {
                x: cx - 1,
                y: cy - 4,
                w: 2,
                h: 9,
            },
            color,
        );
    }

    fn fix_text_alpha(buf: &mut [u32], rc: Rect) {
        let x0 = rc.x.max(0);
        let y0 = rc.y.max(0);
        let x1 = (rc.x + rc.w).min(TEX_W);
        let y1 = (rc.y + rc.h).min(TEX_H);
        for y in y0..y1 {
            let row = (y * TEX_W) as usize;
            for x in x0..x1 {
                let px = &mut buf[row + x as usize];
                if (*px & 0xFF00_0000) == 0 && (*px & 0x00FF_FFFF) != 0 {
                    *px |= 0xFF00_0000;
                }
            }
        }
    }

    unsafe fn draw_shadow_text(hdc: HDC, pos_x: i32, pos_y: i32, color_rgb: u32, text: &str) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        let red = (color_rgb >> 16) & 0xFF;
        let green = (color_rgb >> 8) & 0xFF;
        let blue = color_rgb & 0xFF;
        let colorref = (blue << 16) | (green << 8) | red;
        // SAFETY: `hdc` is a valid memory DC and `wide` is a valid UTF-16 slice.
        unsafe {
            SetTextColor(hdc, 0x0001_0101);
            TextOutW(hdc, pos_x + 1, pos_y + 1, wide.as_ptr(), wide.len() as i32);
            SetTextColor(hdc, colorref);
            TextOutW(hdc, pos_x, pos_y, wide.as_ptr(), wide.len() as i32);
        }
    }

    fn create_simsun(height: i32, bold: bool) -> HFONT {
        const SIMSUN: [u16; 7] = [
            b'S' as u16,
            b'i' as u16,
            b'm' as u16,
            b'S' as u16,
            b'u' as u16,
            b'n' as u16,
            0,
        ];
        // SAFETY: Valid font creation parameters with static NUL-terminated UTF-16 face name.
        unsafe {
            CreateFontW(
                -height,
                0,
                0,
                0,
                if bold {
                    FW_BOLD as i32
                } else {
                    FW_NORMAL as i32
                },
                0,
                0,
                0,
                u32::from(GB2312_CHARSET),
                0,
                0,
                u32::from(NONANTIALIASED_QUALITY),
                0,
                SIMSUN.as_ptr(),
            )
        }
    }

    const fn group_title_color(enabled: bool) -> u32 {
        if enabled { 0x00F3_EDE0 } else { 0x008A_867C }
    }

    /// Inner sunken dark group panel (matches 游戏设置 / 快捷键设置) with its title row: native gold
    /// checkbox (`#360` / `#358`), ice-blue fold button (`#59` / `#38`) and, unfolded, a gold divider.
    fn draw_group_box(
        buf: &mut [u32],
        area: Rect,
        check: Rect,
        enabled: bool,
        expanded: bool,
        fold_hovered: bool,
        sprites: Option<&NativeUiSprites>,
    ) {
        fill_rect(buf, area, 0xCC06_080C);
        stroke_rect(buf, area, 0xFF2B_2923);
        draw_checkbox(buf, check, enabled, sprites);
        if let Some(sp) = sprites {
            let (fold_sp, inset, w, h) = match (expanded, fold_hovered) {
                (true, true) => (&sp.fold_down_hover, 23, 17, 16),
                (true, false) => (&sp.fold_down, 23, 17, 16),
                (false, true) => (&sp.fold_right_hover, 22, 15, 15),
                (false, false) => (&sp.fold_right, 22, 15, 15),
            };
            blit_sprite(
                buf,
                fold_sp,
                Rect {
                    x: area.x + area.w - inset,
                    y: area.y + 7,
                    w,
                    h,
                },
            );
        }
        if expanded {
            for (dy, color) in [(30, 0xFFD8_A82C), (31, 0xFF68_4C10)] {
                fill_rect(
                    buf,
                    Rect {
                        x: area.x + 6,
                        y: area.y + dy,
                        w: area.w - 12,
                        h: 1,
                    },
                    color,
                );
            }
        }
    }

    fn draw_checkbox(buf: &mut [u32], rc: Rect, checked: bool, sprites: Option<&NativeUiSprites>) {
        if let Some(sp) = sprites {
            let check_sp = if checked {
                &sp.checkbox_on
            } else {
                &sp.checkbox_off
            };
            blit_sprite(buf, check_sp, rc);
        } else {
            fill_rect(buf, rc, if checked { 0xFFD8_A82C } else { 0xFF14_1820 });
            stroke_rect(buf, rc, 0xFF90_969E);
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_auto_pickup_group(
        hdc: HDC,
        buf: &mut [u32],
        view: &PanelView<'_>,
        hover: HitTarget,
        cfg: &AutoPickupConfig,
        code_input: &str,
        sprites: Option<&NativeUiSprites>,
        (font_regular, font_bold): (HFONT, HFONT),
    ) {
        let area = to_local(view.ap_box());
        let expanded = view.expanded == Some(Section::AutoPickup);
        draw_group_box(
            buf,
            area,
            to_local(view.ap_check_rect()),
            cfg.enabled,
            expanded,
            hover == HitTarget::PickupHeader,
            sprites,
        );
        // SAFETY: `hdc` is the live memory DC backing `buf` and the fonts are valid GDI handles.
        unsafe {
            SelectObject(hdc, font_bold);
            draw_shadow_text(
                hdc,
                area.x + 29,
                area.y + 9,
                group_title_color(cfg.enabled),
                "自动拾取",
            );
        }
        if !expanded {
            return;
        }

        let button = |buf: &mut [u32], rc: Rect, lit: bool, hovered: bool| {
            if let Some(sp) = sprites {
                let tex_sp = if lit { &sp.btn_normal } else { &sp.btn_gray };
                blit_button_caps(buf, tex_sp, rc, hovered);
            } else {
                fill_vgrad(
                    buf,
                    rc,
                    if lit { 0xFF38_98E8 } else { 0xFF56_5A60 },
                    0xFF28_2B30,
                );
                stroke_rect(buf, rc, 0xFF90_969E);
            }
        };

        for (range, label) in [(PickupRange::Room, "全屏"), (PickupRange::Foot, "脚底")] {
            let rc = to_local(view.range_rect(range));
            let selected = cfg.range == range;
            button(buf, rc, selected, hover == HitTarget::PickupRange(range));
            let color = if selected { 0x00FF_FFFF } else { 0x00AB_A18B };
            // SAFETY: Same DC as above.
            unsafe { draw_shadow_text(hdc, rc.x + 15, rc.y + 6, color, label) };
        }

        let check = to_local(view.codes_only_check_rect());
        draw_checkbox(buf, check, cfg.codes_only, sprites);
        // SAFETY: Same DC and fonts as above.
        unsafe {
            SelectObject(hdc, font_regular);
            draw_shadow_text(
                hdc,
                check.x + 22,
                check.y + 3,
                group_title_color(cfg.codes_only),
                "只拾取以下物品代码",
            );
        }

        if cfg.codes_only {
            for (idx, &code) in cfg.codes.iter().enumerate() {
                let rc = to_local(view.code_rect(idx));
                button(buf, rc, false, hover == HitTarget::RemoveCode(code));
                let label = code.to_string();
                let text_x = rc.x + (rc.w - 6 * label.len() as i32) / 2;
                // SAFETY: Same DC as above.
                unsafe { draw_shadow_text(hdc, text_x, rc.y + 6, 0x00F5_F0E4, &label) };
            }
            if view.input != InputMode::PickupCode && cfg.codes.len() < MAX_PICKUP_CODES {
                let rc = to_local(view.code_rect(cfg.codes.len()));
                button(buf, rc, true, hover == HitTarget::AddCodeBtn);
                draw_plus_icon(buf, rc, 0xFFFF_FFFF);
            }
        }

        let hint = to_local(view.ap_hint_rect());
        if view.input == InputMode::PickupCode {
            if let Some(sp) = sprites {
                blit_sprite(buf, &sp.focus_box, hint);
            } else {
                fill_rect(buf, hint, 0xEC0A_1C2E);
                stroke_rect(buf, hint, 0xFF38_BDF8);
            }
            // SAFETY: Same DC as above.
            unsafe {
                draw_shadow_text(
                    hdc,
                    hint.x + 8,
                    hint.y + 6,
                    0x00FF_F8DC,
                    &format!("{code_input}_"),
                );
                draw_shadow_text(
                    hdc,
                    hint.x + hint.w - 102,
                    hint.y + 6,
                    0x00F5_D46E,
                    "回车确定 ESC取消",
                );
            }
        } else {
            let text = match (cfg.codes_only, cfg.range) {
                (true, _) => "代码0为金币，点击代码可移除",
                (false, PickupRange::Room) => "拾取整个房间的掉落物",
                (false, PickupRange::Foot) => "拾取角色脚下的掉落物",
            };
            // SAFETY: Same DC as above.
            unsafe { draw_shadow_text(hdc, hint.x, hint.y + 4, 0x00AB_A18B, text) };
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn rasterize_overlay(
        panel_open: bool,
        view: &PanelView<'_>,
        hover: HitTarget,
        rf_enabled: bool,
        ap_cfg: &AutoPickupConfig,
        code_input: &str,
        sprites: Option<&NativeUiSprites>,
    ) -> Vec<u32> {
        let len = (TEX_W * TEX_H) as usize;
        let mut out = vec![0u32; len];

        // SAFETY: Creating a temporary top-down 32-bit DIB section, blitting native NPK sprites
        // + GDI drop-shadowed text, copying out pixels, and releasing all GDI objects cleanly.
        unsafe {
            let hdc = CreateCompatibleDC(ptr::null_mut());
            if hdc.is_null() {
                return out;
            }

            let mut bmi: BITMAPINFO = zeroed();
            bmi.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: TEX_W,
                biHeight: -TEX_H,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            };

            let mut bits: *mut c_void = ptr::null_mut();
            let hbmp = CreateDIBSection(
                hdc,
                &raw const bmi,
                DIB_RGB_COLORS,
                &raw mut bits,
                ptr::null_mut(),
                0,
            );
            if hbmp.is_null() || bits.is_null() {
                DeleteDC(hdc);
                return out;
            }

            let old_bmp = SelectObject(hdc, hbmp);
            let font_regular = create_simsun(12, false);
            let font_bold = create_simsun(12, true);
            let old_font = SelectObject(hdc, font_bold);
            SetBkMode(hdc, TRANSPARENT as i32);

            let pixels = std::slice::from_raw_parts_mut(bits.cast::<u32>(), len);
            pixels.fill(0);

            // ---------------------------------------------------------------
            // 1. Native crystal-blue `内辅` button (`windowcommon.img` #12 / #13)
            // ---------------------------------------------------------------
            let btn = to_local(BTN_RECT);
            let btn_active = panel_open || hover == HitTarget::TogglePanelBtn;
            if let Some(sp) = sprites {
                let tex_sp = if btn_active {
                    &sp.btn_hover
                } else {
                    &sp.btn_normal
                };
                blit_sprite(pixels, tex_sp, btn);
            } else {
                fill_vgrad(pixels, btn, 0xFF38_98E8, 0xFF0E_3478);
                stroke_rect(pixels, btn, 0xFF68_C8FF);
            }
            let btn_fg = if btn_active { 0x00FF_FFFF } else { 0x00EE_F8FF };
            draw_shadow_text(hdc, btn.x + 15, btn.y + 5, btn_fg, "内辅");

            // ---------------------------------------------------------------
            // 2. Native DNF 0627 `内辅设置` window (`windowcommon.img` 9-slice)
            // ---------------------------------------------------------------
            if panel_open {
                let rf_expanded = view.expanded == Some(Section::RapidFire);
                let capturing = view.input == InputMode::RapidFireKey;
                let panel = to_local(view.panel_rect());
                if let Some(sp) = sprites {
                    draw_native_window_frame(pixels, panel, sp);
                } else {
                    fill_rect(pixels, panel, 0xEE0C_0F14);
                    stroke_rect(pixels, panel, 0xFF52_6880);
                }

                // Native close icon (`#276` normal / `#277` hover)
                let close = to_local(CLOSE_RECT);
                if let Some(sp) = sprites {
                    if hover == HitTarget::CloseBtn {
                        blit_sprite(pixels, &sp.close_hover, close);
                    } else {
                        blit_sprite(
                            pixels,
                            &sp.close_normal,
                            Rect {
                                x: close.x + 3,
                                y: close.y + 3,
                                w: 12,
                                h: 12,
                            },
                        );
                    }
                }

                let inner = to_local(view.rf_box());
                draw_group_box(
                    pixels,
                    inner,
                    to_local(RF_CHECK_RECT),
                    rf_enabled,
                    rf_expanded,
                    hover == HitTarget::RapidFireHeader,
                    sprites,
                );

                // Expanded body: native gunmetal-gray keycaps (`#15`) + blue `+` (`#12`) + DNF description
                if rf_expanded {
                    // Set rapid-fire keys: native metallic gunmetal-gray square buttons (`#15`)
                    for (idx, &ch) in view.keys.iter().enumerate() {
                        let chip = to_local(chip_rect(idx));
                        let hovered = hover == HitTarget::RemoveKey(ch);
                        if let Some(sp) = sprites {
                            blit_button_caps(pixels, &sp.btn_gray, chip, hovered);
                        } else {
                            fill_vgrad(pixels, chip, 0xFF56_5A60, 0xFF28_2B30);
                            stroke_rect(pixels, chip, 0xFF90_969E);
                        }
                    }

                    if capturing {
                        let ph_idx = view.keys.len().min(MAX_RAPID_FIRE_KEYS - 1);
                        let ph = to_local(chip_rect(ph_idx));
                        if let Some(sp) = sprites {
                            blit_sprite(pixels, &sp.slot_gold, ph);
                        } else {
                            fill_vgrad(pixels, ph, 0xFFB8_7A18, 0xFF6A_3E08);
                            stroke_rect(pixels, ph, 0xFFF4_C84C);
                        }
                    } else if view.keys.len() < MAX_RAPID_FIRE_KEYS {
                        let add = to_local(add_btn_rect(view.keys.len()));
                        if let Some(sp) = sprites {
                            let tex_sp = if hover == HitTarget::AddKeyBtn {
                                &sp.btn_hover
                            } else {
                                &sp.btn_normal
                            };
                            blit_button_caps(pixels, tex_sp, add, false);
                        } else {
                            fill_vgrad(pixels, add, 0xFF38_98E8, 0xFF0E_3478);
                            stroke_rect(pixels, add, 0xFF68_C8FF);
                        }
                        draw_plus_icon(pixels, add, 0xFFFF_FFFF);
                    }

                    // Bottom area: native `#27` focus box during capture, or DNF-style description text
                    let has_extra_slot = capturing || view.keys.len() < MAX_RAPID_FIRE_KEYS;
                    let last_idx =
                        (view.keys.len() + usize::from(has_extra_slot)).saturating_sub(1);
                    let bottom_y = to_local(chip_rect(last_idx)).y + CHIP_H + 7;

                    if capturing {
                        let cap_box = Rect {
                            x: inner.x + 6,
                            y: bottom_y,
                            w: inner.w - 12,
                            h: 24,
                        };
                        if let Some(sp) = sprites {
                            blit_sprite(pixels, &sp.focus_box, cap_box);
                        } else {
                            fill_rect(pixels, cap_box, 0xEC0A_1C2E);
                            stroke_rect(pixels, cap_box, 0xFF38_BDF8);
                        }
                        SelectObject(hdc, font_regular);
                        draw_shadow_text(
                            hdc,
                            cap_box.x + 10,
                            cap_box.y + 6,
                            0x00F5_D46E,
                            "请按下要设置的按键 (ESC取消)",
                        );
                    } else if view.keys.len() >= MAX_RAPID_FIRE_KEYS {
                        SelectObject(hdc, font_regular);
                        draw_shadow_text(
                            hdc,
                            inner.x + 6,
                            bottom_y,
                            0x00D8_BE84,
                            "最多可设置5个连发键，点击按",
                        );
                        draw_shadow_text(
                            hdc,
                            inner.x + 6,
                            bottom_y + 15,
                            0x00D8_BE84,
                            "键可取消设置。",
                        );
                    } else {
                        SelectObject(hdc, font_regular);
                        draw_shadow_text(
                            hdc,
                            inner.x + 6,
                            bottom_y,
                            0x00AB_A18B,
                            "按住已设按键可自动连发，点击",
                        );
                        draw_shadow_text(
                            hdc,
                            inner.x + 6,
                            bottom_y + 15,
                            0x00AB_A18B,
                            "按键可取消设置。",
                        );
                    }

                    // Keycap letters (crisp bold ivory-white on gunmetal-gray buttons)
                    SelectObject(hdc, font_bold);
                    for (idx, &ch) in view.keys.iter().enumerate() {
                        let chip = to_local(chip_rect(idx));
                        let mut s = [0u8; 4];
                        let label = ch.encode_utf8(&mut s);
                        draw_shadow_text(hdc, chip.x + 10, chip.y + 6, 0x00F5_F0E4, label);
                    }
                    if capturing {
                        let ph_idx = view.keys.len().min(MAX_RAPID_FIRE_KEYS - 1);
                        let ph = to_local(chip_rect(ph_idx));
                        draw_shadow_text(hdc, ph.x + 10, ph.y + 6, 0x00FF_F8DC, "?");
                    }
                }

                // Centered native title bar text + feature title
                SelectObject(hdc, font_bold);
                draw_shadow_text(
                    hdc,
                    panel.x + (panel.w - 48) / 2,
                    panel.y + 7,
                    0x00F2_E5C4,
                    "内辅设置",
                );
                draw_shadow_text(
                    hdc,
                    inner.x + 29,
                    inner.y + 9,
                    group_title_color(rf_enabled),
                    "按键连发",
                );
                draw_auto_pickup_group(
                    hdc,
                    pixels,
                    view,
                    hover,
                    ap_cfg,
                    code_input,
                    sprites,
                    (font_regular, font_bold),
                );

                GdiFlush();
                fix_text_alpha(pixels, panel);
            } else {
                GdiFlush();
            }

            fix_text_alpha(pixels, btn);
            out.copy_from_slice(pixels);

            SelectObject(hdc, old_font);
            SelectObject(hdc, old_bmp);
            DeleteObject(font_bold);
            DeleteObject(font_regular);
            DeleteObject(hbmp);
            DeleteDC(hdc);
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BTN_RECT, CLOSE_RECT, CodeKey, HitTarget, InputMode, OVERLAY_ORIGIN_Y, PanelView,
        RF_CHECK_RECT, RF_HEAD_RECT, Rect, Section, TEX_H, add_btn_rect, chip_rect,
        edit_code_input, hit_test, is_in_game_state, vk_to_rapid_fire_char,
    };
    use crate::config::{MAX_PICKUP_CODES, PickupRange};

    fn view(expanded: Section, keys: &'static [char], codes: &'static [u32]) -> PanelView<'static> {
        PanelView {
            expanded: Some(expanded),
            input: InputMode::None,
            keys,
            codes_only: true,
            codes,
        }
    }

    fn hit(view: &PanelView<'_>, rc: Rect) -> HitTarget {
        hit_test(true, view, rc.x + rc.w / 2, rc.y + rc.h / 2)
    }

    #[test]
    fn hit_tests_rapid_fire_controls() {
        let v = view(Section::RapidFire, &['X', 'Z'], &[]);
        assert_eq!(hit(&v, BTN_RECT), HitTarget::TogglePanelBtn);
        assert_eq!(hit(&v, CLOSE_RECT), HitTarget::CloseBtn);
        assert_eq!(hit(&v, RF_CHECK_RECT), HitTarget::RapidFireCheckbox);
        assert_eq!(hit(&v, RF_HEAD_RECT), HitTarget::RapidFireHeader);
        assert_eq!(hit(&v, chip_rect(0)), HitTarget::RemoveKey('X'));
        assert_eq!(hit(&v, chip_rect(1)), HitTarget::RemoveKey('Z'));
        assert_eq!(hit(&v, add_btn_rect(2)), HitTarget::AddKeyBtn);
        assert_eq!(hit(&v, v.ap_check_rect()), HitTarget::PickupCheckbox);
        assert_eq!(hit(&v, v.ap_head_rect()), HitTarget::PickupHeader);

        // While capturing, `+` button is hidden
        let capturing = PanelView {
            input: InputMode::RapidFireKey,
            ..v
        };
        assert_eq!(hit(&capturing, add_btn_rect(2)), HitTarget::PanelBackground);
        // At max 5 keys, `+` button is hidden and cannot be clicked
        let full = view(Section::RapidFire, &['X', 'Z', 'A', 'S', 'D'], &[]);
        assert_eq!(hit(&full, add_btn_rect(5)), HitTarget::PanelBackground);
        // A closed panel only reacts to its button
        assert_eq!(
            hit_test(false, &v, CLOSE_RECT.x + 5, CLOSE_RECT.y + 5),
            HitTarget::None
        );
    }

    #[test]
    fn hit_tests_auto_pickup_controls() {
        let v = view(Section::AutoPickup, &['X'], &[0, 6515]);
        for range in [PickupRange::Room, PickupRange::Foot] {
            assert_eq!(hit(&v, v.range_rect(range)), HitTarget::PickupRange(range));
        }
        assert_eq!(hit(&v, v.codes_only_row_rect()), HitTarget::PickupCodesOnly);
        assert_eq!(hit(&v, v.code_rect(0)), HitTarget::RemoveCode(0));
        assert_eq!(hit(&v, v.code_rect(1)), HitTarget::RemoveCode(6515));
        assert_eq!(hit(&v, v.code_rect(2)), HitTarget::AddCodeBtn);
        // The folded rapid-fire group must not react where its keys used to be
        assert_ne!(hit(&v, chip_rect(0)), HitTarget::RemoveKey('X'));

        // The list is hidden while every item is picked up
        let all = PanelView {
            codes_only: false,
            ..v
        };
        assert_ne!(hit(&all, v.code_rect(0)), HitTarget::RemoveCode(0));
    }

    #[test]
    fn tallest_panel_fits_the_overlay_texture() {
        const CODES: [u32; MAX_PICKUP_CODES] = [1; MAX_PICKUP_CODES];
        for section in [Section::RapidFire, Section::AutoPickup] {
            let panel = view(section, &['X', 'Z', 'A', 'S', 'D'], &CODES).panel_rect();
            assert!(panel.y + panel.h - OVERLAY_ORIGIN_Y <= TEX_H);
        }

        // The code input box stays below the last row of codes and inside its group.
        let v = view(Section::AutoPickup, &['X'], &CODES);
        let (last, hint, group) = (v.code_rect(CODES.len() - 1), v.ap_hint_rect(), v.ap_box());
        assert!(last.y + last.h < hint.y && hint.y + hint.h < group.y + group.h);
    }

    #[test]
    fn edits_the_typed_item_code() {
        let mut input = String::new();
        for ch in "0065159".chars() {
            assert!(edit_code_input(&mut input, CodeKey::Digit(ch)));
        }
        assert!(edit_code_input(&mut input, CodeKey::Backspace));
        assert_eq!(input, "6515");
        assert!(!edit_code_input(&mut input, CodeKey::Confirm));
        assert_eq!(input, "6515");

        for _ in 0..20 {
            edit_code_input(&mut input, CodeKey::Digit('9'));
        }
        assert!(input.parse::<u32>().is_ok());
        assert!(!edit_code_input(&mut input, CodeKey::Cancel));
        assert!(input.is_empty());
    }

    #[test]
    fn maps_win32_vk_codes_for_key_capture() {
        assert_eq!(vk_to_rapid_fire_char(0x58), Some('X'));
        assert_eq!(vk_to_rapid_fire_char(0x41), Some('A'));
        assert_eq!(vk_to_rapid_fire_char(0x30), Some('0'));
        assert_eq!(vk_to_rapid_fire_char(0x39), Some('9'));
        assert_eq!(vk_to_rapid_fire_char(0x1B), None);
        assert_eq!(vk_to_rapid_fire_char(0x20), None);
    }

    #[test]
    fn distinguishes_lobby_from_in_game_states() {
        assert!(!is_in_game_state(17));
        assert!(!is_in_game_state(6));
        assert!(!is_in_game_state(0));
        assert!(is_in_game_state(1));
        assert!(is_in_game_state(3));

        // Combat-only rapid-fire states: excluded in lobby/town/dungeon-select, enabled in dungeon/PvP.
        assert!(!super::is_combat_game_state(17));
        assert!(!super::is_combat_game_state(6));
        assert!(!super::is_combat_game_state(0));
        assert!(!super::is_combat_game_state(1)); // Town / Seria's room
        assert!(!super::is_combat_game_state(2)); // Dungeon select
        assert!(!super::is_combat_game_state(8));
        assert!(!super::is_combat_game_state(15));
        assert!(super::is_combat_game_state(3)); // Dungeon
        assert!(super::is_combat_game_state(4)); // PvP
        assert!(super::is_combat_game_state(5)); // Fair PvP / Arena

        // Auto pickup runs in dungeons only, never in PvP or town.
        assert!(super::is_pickup_game_state(3));
        assert!(!super::is_pickup_game_state(1));
        assert!(!super::is_pickup_game_state(4));
        assert!(!super::is_pickup_game_state(5));
    }
}
