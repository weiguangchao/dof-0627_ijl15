#[cfg(any(windows, test))]
use crate::config::{
    MAX_RAPID_FIRE_HALF_PERIOD_MS, MAX_RAPID_FIRE_KEYS, MIN_RAPID_FIRE_HALF_PERIOD_MS,
    RapidFireConfig,
};

#[cfg(any(windows, test))]
use crate::overlay::CodeKey;

#[cfg(test)]
pub(crate) const DEFAULT_HALF_PERIOD_MS: u64 = crate::config::DEFAULT_RAPID_FIRE_HALF_PERIOD_MS;

/// Maps an ASCII key character (`0-9`, `A-Z`, case-insensitive) to its DirectInput8 `DIK_*` scancode.
/// Matches `gaogaogoo` 0627 (`DOF补丁大合集V7`) `"连发按键组"` supported key range (`0-9`, `A-Z`).
#[cfg(any(windows, test))]
pub(crate) const fn char_to_dik(ch: char) -> Option<u8> {
    match ch.to_ascii_uppercase() {
        '1' => Some(0x02),
        '2' => Some(0x03),
        '3' => Some(0x04),
        '4' => Some(0x05),
        '5' => Some(0x06),
        '6' => Some(0x07),
        '7' => Some(0x08),
        '8' => Some(0x09),
        '9' => Some(0x0A),
        '0' => Some(0x0B),
        'Q' => Some(0x10),
        'W' => Some(0x11),
        'E' => Some(0x12),
        'R' => Some(0x13),
        'T' => Some(0x14),
        'Y' => Some(0x15),
        'U' => Some(0x16),
        'I' => Some(0x17),
        'O' => Some(0x18),
        'P' => Some(0x19),
        'A' => Some(0x1E),
        'S' => Some(0x1F),
        'D' => Some(0x20),
        'F' => Some(0x21),
        'G' => Some(0x22),
        'H' => Some(0x23),
        'J' => Some(0x24),
        'K' => Some(0x25),
        'L' => Some(0x26),
        'Z' => Some(0x2C),
        'X' => Some(0x2D),
        'C' => Some(0x2E),
        'V' => Some(0x2F),
        'B' => Some(0x30),
        'N' => Some(0x31),
        'M' => Some(0x32),
        _ => None,
    }
}

/// Maps a DirectInput8 `DIK_*` scancode (`0-9`, `A-Z`) back to its uppercase ASCII character.
#[cfg(any(windows, test))]
pub(crate) const fn dik_to_char(dik: u8) -> Option<char> {
    match dik {
        0x02 => Some('1'),
        0x03 => Some('2'),
        0x04 => Some('3'),
        0x05 => Some('4'),
        0x06 => Some('5'),
        0x07 => Some('6'),
        0x08 => Some('7'),
        0x09 => Some('8'),
        0x0A => Some('9'),
        0x0B => Some('0'),
        0x10 => Some('Q'),
        0x11 => Some('W'),
        0x12 => Some('E'),
        0x13 => Some('R'),
        0x14 => Some('T'),
        0x15 => Some('Y'),
        0x16 => Some('U'),
        0x17 => Some('I'),
        0x18 => Some('O'),
        0x19 => Some('P'),
        0x1E => Some('A'),
        0x1F => Some('S'),
        0x20 => Some('D'),
        0x21 => Some('F'),
        0x22 => Some('G'),
        0x23 => Some('H'),
        0x24 => Some('J'),
        0x25 => Some('K'),
        0x26 => Some('L'),
        0x2C => Some('Z'),
        0x2D => Some('X'),
        0x2E => Some('C'),
        0x2F => Some('V'),
        0x30 => Some('B'),
        0x31 => Some('N'),
        0x32 => Some('M'),
        _ => None,
    }
}

/// Maps a DirectInput8 `DIK_*` scancode (main row and numpad) to an item code input action.
#[cfg(any(windows, test))]
pub(crate) const fn dik_to_code_key(dik: u8) -> Option<CodeKey> {
    let digit = match dik {
        0x52 => '0',
        0x4F => '1',
        0x50 => '2',
        0x51 => '3',
        0x4B => '4',
        0x4C => '5',
        0x4D => '6',
        0x47 => '7',
        0x48 => '8',
        0x49 => '9',
        0x0E => return Some(CodeKey::Backspace),
        0x1C | 0x9C => return Some(CodeKey::Confirm),
        0x01 => return Some(CodeKey::Cancel),
        _ => match dik_to_char(dik) {
            Some(ch) if ch.is_ascii_digit() => ch,
            _ => return None,
        },
    };
    Some(CodeKey::Digit(digit))
}

/// Per-key DirectInput8 rapid-fire pulse state machine.
///
/// While rapid-fire is enabled, a configured key is physically held (`cur_keys[dik] & 0x80 != 0`),
/// and gameplay input is active (not typing in chat or locked by a modal UI), this alternates
/// `cur_keys[dik]` between `0x80` (down) and `0x00` (up) every `half_period_ms` milliseconds so
/// `CDirectInputKeyboard` and `CInputQueue` observe clean rising edges (`0x00 -> 0x80`).
#[cfg(any(windows, test))]
pub(crate) struct RapidFireState {
    enabled: bool,
    keys: Vec<char>,
    enabled_mask: [bool; 256],
    half_period_ms: u64,
    phys_down: [bool; 256],
    emitted_down: [bool; 256],
    last_toggle_ms: [u64; 256],
    first_pulse_logged: bool,
}

#[cfg(any(windows, test))]
impl RapidFireState {
    pub(crate) fn from_config(cfg: &RapidFireConfig) -> Self {
        let mut state = Self {
            enabled: cfg.enabled,
            keys: Vec::new(),
            enabled_mask: [false; 256],
            half_period_ms: cfg
                .half_period_ms
                .clamp(MIN_RAPID_FIRE_HALF_PERIOD_MS, MAX_RAPID_FIRE_HALF_PERIOD_MS),
            phys_down: [false; 256],
            emitted_down: [false; 256],
            last_toggle_ms: [0; 256],
            first_pulse_logged: false,
        };
        for &ch in &cfg.keys {
            state.add_key_internal(ch);
        }
        state
    }

    fn add_key_internal(&mut self, ch: char) {
        if self.keys.len() >= MAX_RAPID_FIRE_KEYS {
            return;
        }
        let upper = ch.to_ascii_uppercase();
        if let Some(dik) = char_to_dik(upper)
            && !self.keys.contains(&upper)
        {
            self.keys.push(upper);
            self.enabled_mask[usize::from(dik)] = true;
        }
    }

    pub(crate) fn snapshot(&self) -> RapidFireConfig {
        RapidFireConfig {
            enabled: self.enabled,
            keys: self.keys.clone(),
            half_period_ms: self.half_period_ms,
        }
    }

    pub(crate) fn toggle_enabled(&mut self) -> RapidFireConfig {
        self.enabled = !self.enabled;
        if !self.enabled {
            self.phys_down.fill(false);
            self.emitted_down.fill(false);
        }
        self.snapshot()
    }

    pub(crate) fn add_key(&mut self, ch: char) -> RapidFireConfig {
        self.add_key_internal(ch);
        self.snapshot()
    }

    pub(crate) fn remove_key(&mut self, ch: char) -> RapidFireConfig {
        let upper = ch.to_ascii_uppercase();
        if let Some(dik) = char_to_dik(upper)
            && let Some(pos) = self.keys.iter().position(|&k| k == upper)
        {
            self.keys.remove(pos);
            self.enabled_mask[usize::from(dik)] = false;
            self.phys_down[usize::from(dik)] = false;
            self.emitted_down[usize::from(dik)] = false;
        }
        self.snapshot()
    }

    #[cfg(test)]
    pub(crate) fn toggle_key(&mut self, ch: char) -> RapidFireConfig {
        let upper = ch.to_ascii_uppercase();
        if self.keys.contains(&upper) {
            self.remove_key(upper)
        } else {
            self.add_key(upper)
        }
    }

    #[cfg(test)]
    pub(crate) fn adjust_half_period(&mut self, delta_ms: i64) -> RapidFireConfig {
        let next = if delta_ms >= 0 {
            self.half_period_ms.saturating_add(delta_ms as u64)
        } else {
            self.half_period_ms.saturating_sub(delta_ms.unsigned_abs())
        };
        self.half_period_ms =
            next.clamp(MIN_RAPID_FIRE_HALF_PERIOD_MS, MAX_RAPID_FIRE_HALF_PERIOD_MS);
        self.snapshot()
    }

    /// Post-processes `CDirectInputKeyboard::cur_keys[256]` immediately after `GetDeviceState`.
    ///
    /// Returns `Some(dik)` once on the very first synthetic release pulse for diagnostic logging.
    pub(crate) fn process_frame(
        &mut self,
        cur_keys: &mut [u8; 256],
        gameplay_active: bool,
        now_ms: u64,
    ) -> Option<u8> {
        if !self.enabled {
            return None;
        }

        let mut first_pulse_dik = None;

        for (dik, slot) in cur_keys.iter_mut().enumerate() {
            if !self.enabled_mask[dik] {
                continue;
            }

            let is_phys_down = (*slot & 0x80) != 0;
            if !is_phys_down || !gameplay_active {
                self.phys_down[dik] = false;
                self.emitted_down[dik] = false;
                continue;
            }

            if !self.phys_down[dik] {
                // Fresh physical press: emit down immediately with zero latency.
                self.phys_down[dik] = true;
                self.emitted_down[dik] = true;
                self.last_toggle_ms[dik] = now_ms;
                continue;
            }

            if now_ms.saturating_sub(self.last_toggle_ms[dik]) >= self.half_period_ms {
                self.emitted_down[dik] = !self.emitted_down[dik];
                self.last_toggle_ms[dik] = now_ms;
            }

            if !self.emitted_down[dik] {
                *slot = 0x00;
                if !self.first_pulse_logged {
                    self.first_pulse_logged = true;
                    first_pulse_dik = Some(dik as u8);
                }
            }
        }

        first_pulse_dik
    }
}

#[cfg(windows)]
pub(crate) use hooks::{
    add_key, install, remove_key, set_code_input, set_key_capture, snapshot,
    suppress_dik_until_release, toggle_enabled,
};

#[cfg(windows)]
mod hooks {
    use std::mem::transmute;
    use std::path::{Path, PathBuf};
    use std::ptr;
    use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
    use std::sync::{Mutex, OnceLock};
    use std::time::Instant;

    use super::{RapidFireState, dik_to_char, dik_to_code_key};
    use crate::config::{self, RapidFireConfig};
    use crate::log;
    use crate::memory::patch_iat_slot;
    use crate::{auto_pickup, overlay};

    /// `CDirectInputKeyboard` vtable (`0x0185_4B44`) slot `+0x0C`: `Update()`.
    const KEYBOARD_VTABLE_UPDATE_SLOT: usize = 0x0185_4B50;
    /// Original `CDirectInputKeyboard::Update` (`__thiscall`, 0 stack args).
    const ORIG_KEYBOARD_UPDATE_ADDR: usize = 0x0120_DDB0;

    /// `CDirectInputKeyboard` field offsets verified against 0627 (`1.180.2.1`) `DNF.exe`.
    const KB_OFFSET_INITIALIZED: usize = 0x004;
    const KB_OFFSET_ENABLED: usize = 0x00C;
    const KB_OFFSET_CUR_KEYS: usize = 0x10D;
    const KB_OFFSET_LOCK_OWNER: usize = 0xD10;

    // On x86-32 Windows, `extern "fastcall"` with a dummy `_edx` parameter matches MSVC
    // `__thiscall` (`this` in ECX, 0 stack args, `ret`).
    type KeyboardUpdateFn = unsafe extern "fastcall" fn(*mut u8, usize);

    static ORIG_UPDATE: AtomicUsize = AtomicUsize::new(0);
    static KEY_CAPTURE_ACTIVE: AtomicBool = AtomicBool::new(false);
    static CODE_INPUT_ACTIVE: AtomicBool = AtomicBool::new(false);
    /// Keys held in the previous frame of item code input; `None` until its first frame.
    static CODE_INPUT_HELD: Mutex<Option<[u8; 256]>> = Mutex::new(None);
    /// DirectInput scancode of a just-captured (or ESC-cancelled) key that must stay
    /// suppressed across subsequent frames until the physical key is released, so
    /// in-game shortcuts (e.g. `B` = Auction House, `I` = Inventory) never fire.
    static SUPPRESS_DIK_UNTIL_RELEASE: AtomicU8 = AtomicU8::new(0);
    static START_TIME: OnceLock<Instant> = OnceLock::new();
    static BASE_DIR: OnceLock<PathBuf> = OnceLock::new();
    static STATE: OnceLock<Mutex<RapidFireState>> = OnceLock::new();

    pub(crate) fn install(base_dir: &Path, cfg: &RapidFireConfig) {
        let _ = BASE_DIR.set(base_dir.to_path_buf());
        let _ = START_TIME.set(Instant::now());
        let rf_state = RapidFireState::from_config(cfg);
        let snap = rf_state.snapshot();
        let _ = STATE.set(Mutex::new(rf_state));

        let detour = hooked_keyboard_update as *const () as usize;

        // SAFETY: `KEYBOARD_VTABLE_UPDATE_SLOT` is a verified 0627 `DNF.exe` read-only vtable slot.
        let current = unsafe { *(KEYBOARD_VTABLE_UPDATE_SLOT as *const usize) };
        if current == detour {
            log::info(&format!(
                "hook [rapid_fire] already installed @ {KEYBOARD_VTABLE_UPDATE_SLOT:#010x}"
            ));
            return;
        }
        if current != ORIG_KEYBOARD_UPDATE_ADDR {
            log::info(&format!(
                "hook [rapid_fire] skipped: unexpected vtable slot @ {KEYBOARD_VTABLE_UPDATE_SLOT:#010x} (expected {ORIG_KEYBOARD_UPDATE_ADDR:#010x}, actual {current:#010x})"
            ));
            return;
        }

        ORIG_UPDATE.store(current, Ordering::Release);

        let key_labels: Vec<String> = snap.keys.iter().map(char::to_string).collect();

        // SAFETY: Verified vtable slot inside 0627 `DNF.exe`; `detour` matches `__thiscall` ABI.
        match unsafe { patch_iat_slot(KEYBOARD_VTABLE_UPDATE_SLOT, detour) } {
            Ok(prev) => {
                log::info(&format!(
                    "hook [rapid_fire] installed @ {KEYBOARD_VTABLE_UPDATE_SLOT:#010x} ({prev:#010x} -> {detour:#010x}), enabled={}, keys=[{}], half_period={}ms",
                    snap.enabled,
                    key_labels.join(","),
                    snap.half_period_ms
                ));
            }
            Err(err) => {
                log::info(&format!("hook [rapid_fire] skipped: {err}"));
            }
        }
    }

    pub(crate) fn snapshot() -> RapidFireConfig {
        STATE
            .get()
            .and_then(|m| m.lock().ok().map(|s| s.snapshot()))
            .unwrap_or_default()
    }

    pub(crate) fn set_key_capture(active: bool) {
        KEY_CAPTURE_ACTIVE.store(active, Ordering::Release);
    }

    pub(crate) fn set_code_input(active: bool) {
        if let Ok(mut held) = CODE_INPUT_HELD.lock() {
            *held = None;
        }
        CODE_INPUT_ACTIVE.store(active, Ordering::Release);
    }

    /// Forwards newly pressed keys to the item code input box.
    fn feed_code_input(cur_keys: &[u8; 256]) {
        let previous = match CODE_INPUT_HELD.lock() {
            Ok(mut held) => held.replace(*cur_keys),
            Err(_) => return,
        };
        // Keys already held when the box opened are not typed into it.
        let Some(previous) = previous else {
            return;
        };
        for dik in 0..=u8::MAX {
            let idx = usize::from(dik);
            if (cur_keys[idx] & 0x80) != 0
                && (previous[idx] & 0x80) == 0
                && let Some(key) = dik_to_code_key(dik)
                && !overlay::type_code_key(key)
            {
                // Otherwise the same Enter / ESC press would open the chat or the menu.
                suppress_dik_until_release(dik);
                return;
            }
        }
    }

    pub(crate) fn suppress_dik_until_release(dik: u8) {
        SUPPRESS_DIK_UNTIL_RELEASE.store(dik, Ordering::Release);
    }

    pub(crate) fn toggle_enabled() -> RapidFireConfig {
        mutate_and_persist(RapidFireState::toggle_enabled)
    }

    pub(crate) fn add_key(ch: char) -> RapidFireConfig {
        mutate_and_persist(|s| s.add_key(ch))
    }

    pub(crate) fn remove_key(ch: char) -> RapidFireConfig {
        mutate_and_persist(|s| s.remove_key(ch))
    }

    fn mutate_and_persist(
        f: impl FnOnce(&mut RapidFireState) -> RapidFireConfig,
    ) -> RapidFireConfig {
        let Some(mutex) = STATE.get() else {
            return RapidFireConfig::default();
        };
        let Ok(mut guard) = mutex.lock() else {
            return RapidFireConfig::default();
        };
        let snap = f(&mut guard);
        drop(guard);

        if let Some(dir) = BASE_DIR.get()
            && let Err(err) = config::save_rapid_fire_config(dir, &snap)
        {
            log::info(&format!("rapid_fire config save failed: {err}"));
        }
        snap
    }

    unsafe extern "fastcall" fn hooked_keyboard_update(this_ptr: *mut u8, edx: usize) {
        let orig_addr = ORIG_UPDATE.load(Ordering::Acquire);
        if orig_addr != 0 {
            // SAFETY: `orig_addr` is the original `CDirectInputKeyboard::Update` address.
            let orig: KeyboardUpdateFn = unsafe { transmute(orig_addr) };
            // SAFETY: Forwarding exact `this` (`ecx`) and `edx` to original `Update`.
            unsafe { orig(this_ptr, edx) };
        }

        let now_ms = START_TIME
            .get()
            .map_or(0, |start| start.elapsed().as_millis() as u64);
        auto_pickup::tick(now_ms);

        if this_ptr.is_null() {
            return;
        }

        // SAFETY: `this_ptr` is the live `CDirectInputKeyboard` instance whose layout was verified
        // in 0627 `DNF.exe` (`+0x004` initialized, `+0x00C` enabled, `+0x10D` cur_keys[256],
        // `+0xD10` lock_owner).
        let (initialized, gameplay_active, cur_keys) = unsafe {
            let initialized = *this_ptr.add(KB_OFFSET_INITIALIZED) != 0;
            let enabled = *this_ptr.add(KB_OFFSET_ENABLED) != 0;
            let lock_owner = ptr::read_unaligned(this_ptr.add(KB_OFFSET_LOCK_OWNER).cast::<u32>());
            let cur_keys = &mut *this_ptr.add(KB_OFFSET_CUR_KEYS).cast::<[u8; 256]>();
            (initialized, enabled && lock_owner == 0, cur_keys)
        };

        if !initialized {
            return;
        }

        // Capture & suppress in-game DirectInput key actions while the overlay is binding a key.
        if KEY_CAPTURE_ACTIVE.load(Ordering::Acquire) {
            const DIK_ESCAPE: usize = 0x01;
            if (cur_keys[DIK_ESCAPE] & 0x80) != 0 {
                KEY_CAPTURE_ACTIVE.store(false, Ordering::Release);
                SUPPRESS_DIK_UNTIL_RELEASE.store(DIK_ESCAPE as u8, Ordering::Release);
                overlay::finish_key_capture(None);
                log::info("overlay key capture cancelled (DIK_ESCAPE)");
            } else {
                for (dik, &val) in cur_keys.iter().enumerate() {
                    if (val & 0x80) != 0
                        && let Some(ch) = dik_to_char(dik as u8)
                    {
                        KEY_CAPTURE_ACTIVE.store(false, Ordering::Release);
                        SUPPRESS_DIK_UNTIL_RELEASE.store(dik as u8, Ordering::Release);
                        let cfg = add_key(ch);
                        let labels: Vec<String> = cfg.keys.iter().map(char::to_string).collect();
                        log::info(&format!(
                            "overlay captured rapid_fire key={ch} (dik={dik:#04x}), keys=[{}]",
                            labels.join(",")
                        ));
                        overlay::finish_key_capture(Some(ch));
                        break;
                    }
                }
            }
            cur_keys.fill(0);
            return;
        }

        if CODE_INPUT_ACTIVE.load(Ordering::Acquire) {
            feed_code_input(cur_keys);
            cur_keys.fill(0);
            return;
        }

        // Keep suppressing the just-captured key across subsequent frames until physically released,
        // otherwise frame N+1 would present a fresh `0x00 -> 0x80` edge and trigger in-game UI
        // hotkeys (such as `B` opening the Auction House).
        let suppressed_dik = usize::from(SUPPRESS_DIK_UNTIL_RELEASE.load(Ordering::Acquire));
        if suppressed_dik != 0 {
            if (cur_keys[suppressed_dik] & 0x80) != 0 {
                cur_keys[suppressed_dik] = 0x00;
            } else {
                SUPPRESS_DIK_UNTIL_RELEASE.store(0, Ordering::Release);
            }
        }

        let combat_active =
            gameplay_active && overlay::is_combat_game_state(overlay::current_game_state());

        if let Some(mutex) = STATE.get()
            && let Ok(mut state) = mutex.try_lock()
            && let Some(dik) = state.process_frame(cur_keys, combat_active, now_ms)
        {
            log::info(&format!(
                "rapid_fire first pulse triggered (dik={dik:#04x})"
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_HALF_PERIOD_MS, RapidFireState, char_to_dik, dik_to_code_key};
    use crate::config::RapidFireConfig;
    use crate::overlay::CodeKey;

    #[test]
    fn maps_main_row_and_numpad_to_code_input() {
        assert_eq!(dik_to_code_key(0x0B), Some(CodeKey::Digit('0')));
        assert_eq!(dik_to_code_key(0x06), Some(CodeKey::Digit('5')));
        assert_eq!(dik_to_code_key(0x4C), Some(CodeKey::Digit('5')));
        assert_eq!(dik_to_code_key(0x1C), Some(CodeKey::Confirm));
        assert_eq!(dik_to_code_key(0x01), Some(CodeKey::Cancel));
        assert_eq!(dik_to_code_key(0x2D), None); // X
    }

    #[test]
    fn maps_alphanumeric_keys_to_dik_scancodes() {
        assert_eq!(char_to_dik('X'), Some(0x2D));
        assert_eq!(char_to_dik('x'), Some(0x2D));
        assert_eq!(char_to_dik('Z'), Some(0x2C));
        assert_eq!(char_to_dik('A'), Some(0x1E));
        assert_eq!(char_to_dik('1'), Some(0x02));
        assert_eq!(char_to_dik('0'), Some(0x0B));
        assert_eq!(char_to_dik(' '), None);
        assert_eq!(char_to_dik('-'), None);
    }

    #[test]
    fn pulses_held_key_with_zero_initial_latency() {
        let dik_x = char_to_dik('X').expect("X scancode");
        let mut state = RapidFireState::from_config(&RapidFireConfig {
            enabled: true,
            keys: vec!['X'],
            half_period_ms: DEFAULT_HALF_PERIOD_MS,
        });
        let mut keys = [0u8; 256];

        // Frame 0 (t=0): fresh physical press -> must stay 0x80 immediately.
        keys[usize::from(dik_x)] = 0x80;
        assert_eq!(state.process_frame(&mut keys, true, 0), None);
        assert_eq!(keys[usize::from(dik_x)], 0x80);

        // Frame 1 (t=16): still within first half-period -> stays 0x80.
        keys[usize::from(dik_x)] = 0x80;
        assert_eq!(state.process_frame(&mut keys, true, 16), None);
        assert_eq!(keys[usize::from(dik_x)], 0x80);

        // Frame 2 (t=32): >= 25ms elapsed -> suppressed to 0x00 (falling edge) and reports first pulse.
        keys[usize::from(dik_x)] = 0x80;
        assert_eq!(state.process_frame(&mut keys, true, 32), Some(dik_x));
        assert_eq!(keys[usize::from(dik_x)], 0x00);

        // Frame 3 (t=48): still in off phase -> stays 0x00.
        keys[usize::from(dik_x)] = 0x80;
        assert_eq!(state.process_frame(&mut keys, true, 48), None);
        assert_eq!(keys[usize::from(dik_x)], 0x00);

        // Frame 4 (t=64): >= 25ms since last toggle -> back to 0x80 (rising edge!).
        keys[usize::from(dik_x)] = 0x80;
        assert_eq!(state.process_frame(&mut keys, true, 64), None);
        assert_eq!(keys[usize::from(dik_x)], 0x80);
    }

    #[test]
    fn runtime_toggle_and_key_mutations_work() {
        let dik_x = char_to_dik('X').expect("X scancode");
        let mut state = RapidFireState::from_config(&RapidFireConfig::default());
        let mut keys = [0u8; 256];

        // Toggle off -> never suppresses X
        let snap = state.toggle_enabled();
        assert!(!snap.enabled);
        keys[usize::from(dik_x)] = 0x80;
        state.process_frame(&mut keys, true, 0);
        keys[usize::from(dik_x)] = 0x80;
        state.process_frame(&mut keys, true, 50);
        assert_eq!(keys[usize::from(dik_x)], 0x80);

        // Toggle back on, add Z, adjust half period
        state.toggle_enabled();
        assert_eq!(state.toggle_key('Z').keys, vec!['X', 'Z']);
        assert_eq!(state.toggle_key('X').keys, vec!['Z']);
        assert_eq!(state.adjust_half_period(-10).half_period_ms, 15);
        assert_eq!(state.adjust_half_period(-50).half_period_ms, 15);
        assert_eq!(state.adjust_half_period(200).half_period_ms, 100);
    }

    #[test]
    fn does_not_affect_unconfigured_keys_or_chat_mode() {
        let dik_x = char_to_dik('X').expect("X scancode");
        let dik_z = char_to_dik('Z').expect("Z scancode");
        let mut state = RapidFireState::from_config(&RapidFireConfig::default());
        let mut keys = [0u8; 256];

        // Unconfigured Z stays untouched even after 100ms.
        keys[usize::from(dik_z)] = 0x80;
        state.process_frame(&mut keys, true, 0);
        keys[usize::from(dik_z)] = 0x80;
        state.process_frame(&mut keys, true, 100);
        assert_eq!(keys[usize::from(dik_z)], 0x80);

        // When gameplay_active is false (chat/modal UI), X is not suppressed and resets cleanly.
        keys[usize::from(dik_x)] = 0x80;
        state.process_frame(&mut keys, false, 0);
        assert_eq!(keys[usize::from(dik_x)], 0x80);
        keys[usize::from(dik_x)] = 0x80;
        state.process_frame(&mut keys, false, 50);
        assert_eq!(keys[usize::from(dik_x)], 0x80);
    }
}
