//! Auto pickup, modelled on `gaogaogoo` 0627 (`DOF补丁大合集V7.6`) `["自动拾取"]`: full room or
//! underfoot, each optionally limited to a custom item code list (`0` = gold).

#[cfg(any(windows, test))]
use crate::config::{AutoPickupConfig, MAX_PICKUP_CODES, PickupRange};

/// Minimum delay between two pickup requests, so a full room is not sent as one packet burst.
#[cfg(any(windows, test))]
const REQUEST_INTERVAL_MS: u64 = 60;
/// Delay before the same drop is requested again when the client or server refused it.
#[cfg(any(windows, test))]
const RETRY_DELAY_MS: u64 = 3_000;
/// Requests per drop before giving up on it, so a full inventory does not spam system messages.
#[cfg(any(windows, test))]
const MAX_ATTEMPTS: u8 = 3;
/// Bookkeeping entries untouched for this long belong to drops that no longer exist.
#[cfg(any(windows, test))]
const ATTEMPT_EXPIRY_MS: u64 = 60_000;

#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy)]
struct Attempt {
    drop_addr: usize,
    code: u32,
    count: u8,
    last_ms: u64,
}

#[cfg(any(windows, test))]
pub(crate) struct AutoPickupState {
    cfg: AutoPickupConfig,
    attempts: Vec<Attempt>,
    last_request_ms: Option<u64>,
}

#[cfg(any(windows, test))]
impl AutoPickupState {
    pub(crate) fn from_config(cfg: &AutoPickupConfig) -> Self {
        Self {
            cfg: cfg.clone(),
            attempts: Vec::new(),
            last_request_ms: None,
        }
    }

    pub(crate) fn snapshot(&self) -> AutoPickupConfig {
        self.cfg.clone()
    }

    fn changed(&mut self) -> AutoPickupConfig {
        self.attempts.clear();
        self.snapshot()
    }

    pub(crate) fn toggle_enabled(&mut self) -> AutoPickupConfig {
        self.cfg.enabled = !self.cfg.enabled;
        self.changed()
    }

    pub(crate) fn set_range(&mut self, range: PickupRange) -> AutoPickupConfig {
        self.cfg.range = range;
        self.changed()
    }

    pub(crate) fn toggle_codes_only(&mut self) -> AutoPickupConfig {
        self.cfg.codes_only = !self.cfg.codes_only;
        self.changed()
    }

    pub(crate) fn add_code(&mut self, code: u32) -> AutoPickupConfig {
        if self.cfg.codes.len() < MAX_PICKUP_CODES && !self.cfg.codes.contains(&code) {
            self.cfg.codes.push(code);
        }
        self.changed()
    }

    pub(crate) fn remove_code(&mut self, code: u32) -> AutoPickupConfig {
        self.cfg.codes.retain(|&c| c != code);
        self.changed()
    }

    /// Returns `true` when enough time has passed since the previous request.
    pub(crate) fn is_due(&self, now_ms: u64) -> bool {
        self.cfg.enabled
            && !(self.cfg.codes_only && self.cfg.codes.is_empty())
            && self
                .last_request_ms
                .is_none_or(|last| now_ms.saturating_sub(last) >= REQUEST_INTERVAL_MS)
    }

    pub(crate) fn wants(&self, drop_addr: usize, code: u32, now_ms: u64) -> bool {
        if self.cfg.codes_only && !self.cfg.codes.contains(&code) {
            return false;
        }
        self.attempts
            .iter()
            .find(|a| a.drop_addr == drop_addr && a.code == code)
            .is_none_or(|a| {
                a.count < MAX_ATTEMPTS && now_ms.saturating_sub(a.last_ms) >= RETRY_DELAY_MS
            })
    }

    pub(crate) fn record_request(&mut self, drop_addr: usize, code: u32, now_ms: u64) {
        self.last_request_ms = Some(now_ms);
        self.attempts
            .retain(|a| now_ms.saturating_sub(a.last_ms) < ATTEMPT_EXPIRY_MS);
        if let Some(a) = self
            .attempts
            .iter_mut()
            .find(|a| a.drop_addr == drop_addr && a.code == code)
        {
            a.count = a.count.saturating_add(1);
            a.last_ms = now_ms;
        } else {
            self.attempts.push(Attempt {
                drop_addr,
                code,
                count: 1,
                last_ms: now_ms,
            });
        }
    }
}

#[cfg(windows)]
pub(crate) use game::{
    add_code, install, remove_code, set_range, snapshot, tick, toggle_codes_only, toggle_enabled,
};

#[cfg(windows)]
mod game {
    use std::mem::transmute;
    use std::path::{Path, PathBuf};
    use std::ptr;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::{Mutex, OnceLock};

    use super::AutoPickupState;
    use crate::config::{self, AutoPickupConfig, PickupRange};
    use crate::memory::is_patched;
    use crate::{log, overlay};

    /// Verified 0627 (`1.180.2.1`) globals.
    const LOCAL_PLAYER_PTR: usize = 0x01AB_7CDC;
    const INVENTORY_PTR: usize = 0x01A5_FB24;
    const UI_MANAGER_PTR: usize = 0x01A5_FB20;

    /// `CMap` field: `std::vector<CObject*>` walked by the native underfoot search `0x008A_0350`.
    const MAP_OBJECTS_BEGIN: usize = 0x4C;
    const MAP_OBJECTS_END: usize = 0x50;
    /// `CUIManager` field: open modal popups. The native creature pickup waits while any is open.
    const UI_MODALS_BEGIN: usize = 0x1290;
    const UI_MODALS_END: usize = 0x1294;

    const OBJECT_MAP: usize = 0xB8;
    const DROP_ITEM: usize = 0xDCC;
    /// Set by the client once the drop has been requested.
    const DROP_REQUESTED: usize = 0xDD1;
    const ITEM_INFO_CODE: usize = 0x14;

    const OBJECT_TYPE_DROP: u32 = 0x121;

    /// `CObject` / `CItem` vtable offsets.
    const VT_IS_TYPE: usize = 0x30;
    const VT_SET_POS: usize = 0x98;
    const VT_GET_X: usize = 0xA4;
    const VT_GET_Y: usize = 0xA8;
    const VT_GET_Z: usize = 0xAC;
    const VT_ITEM_INFO: usize = 0x20;

    /// `bool CMap::IsInPickupRange(player, drop)`.
    const IN_PICKUP_RANGE: usize = 0x0089_FE00;
    /// `void CPlayer::BeginPickupMove(x, y)`.
    const BEGIN_PICKUP_MOVE: usize = 0x0084_5990;
    /// `bool CInventory::RequestPickup(drop)`.
    const REQUEST_PICKUP: usize = 0x007B_3A50;
    /// `void CPlayer::EndPickupMove(x, y)`.
    const END_PICKUP_MOVE: usize = 0x0083_D4C0;

    /// Entry bytes of every function called below; the feature stays off if any differs.
    const ENTRY_BYTES: [(&str, usize, &[u8]); 4] = [
        (
            "in_pickup_range",
            IN_PICKUP_RANGE,
            &[0x55, 0x8B, 0xEC, 0x56, 0x57, 0x8B, 0x7D, 0x08],
        ),
        (
            "begin_pickup_move",
            BEGIN_PICKUP_MOVE,
            &[0x55, 0x8B, 0xEC, 0x51, 0x56, 0x8B, 0xF1, 0x39],
        ),
        (
            "request_pickup",
            REQUEST_PICKUP,
            &[0xE9, 0xBD, 0x7E, 0xA6, 0x01],
        ),
        (
            "end_pickup_move",
            END_PICKUP_MOVE,
            &[0x55, 0x8B, 0xEC, 0x56, 0x8B, 0xF1, 0x57, 0x8B],
        ),
    ];

    /// Requests written to the diagnostic log per session.
    const MAX_LOGGED_REQUESTS: u32 = 50;

    type IsTypeFn = unsafe extern "thiscall" fn(*mut u8, u32) -> u8;
    type GetCoordFn = unsafe extern "thiscall" fn(*mut u8) -> i32;
    type SetPosFn = unsafe extern "thiscall" fn(*mut u8, i32, i32, i32);
    type ItemInfoFn = unsafe extern "thiscall" fn(*mut u8) -> *const u8;
    type InRangeFn = unsafe extern "thiscall" fn(*mut u8, *mut u8, *mut u8) -> u8;
    type PickupMoveFn = unsafe extern "thiscall" fn(*mut u8, i32, i32);
    type RequestPickupFn = unsafe extern "thiscall" fn(*mut u8, *mut u8) -> u8;

    static READY: AtomicBool = AtomicBool::new(false);
    static REQUEST_COUNT: AtomicU32 = AtomicU32::new(0);
    static BASE_DIR: OnceLock<PathBuf> = OnceLock::new();
    static STATE: OnceLock<Mutex<AutoPickupState>> = OnceLock::new();

    pub(crate) fn install(base_dir: &Path, cfg: &AutoPickupConfig) {
        let _ = BASE_DIR.set(base_dir.to_path_buf());
        let _ = STATE.set(Mutex::new(AutoPickupState::from_config(cfg)));

        for (name, address, bytes) in ENTRY_BYTES {
            // SAFETY: Every address is a mapped 0627 `DNF.exe` code address; nothing is written.
            if let Err(err) = unsafe { is_patched(address, bytes, bytes) } {
                log::info(&format!("auto_pickup skipped: [{name}] {err}"));
                return;
            }
        }
        READY.store(true, Ordering::Release);
        log::info(&format!("auto_pickup ready: {cfg}"));
    }

    pub(crate) fn snapshot() -> AutoPickupConfig {
        STATE
            .get()
            .and_then(|m| m.lock().ok().map(|s| s.snapshot()))
            .unwrap_or_default()
    }

    pub(crate) fn toggle_enabled() -> AutoPickupConfig {
        mutate_and_persist(AutoPickupState::toggle_enabled)
    }

    pub(crate) fn set_range(range: PickupRange) -> AutoPickupConfig {
        mutate_and_persist(|s| s.set_range(range))
    }

    pub(crate) fn toggle_codes_only() -> AutoPickupConfig {
        mutate_and_persist(AutoPickupState::toggle_codes_only)
    }

    pub(crate) fn add_code(code: u32) -> AutoPickupConfig {
        mutate_and_persist(|s| s.add_code(code))
    }

    pub(crate) fn remove_code(code: u32) -> AutoPickupConfig {
        mutate_and_persist(|s| s.remove_code(code))
    }

    fn mutate_and_persist(
        f: impl FnOnce(&mut AutoPickupState) -> AutoPickupConfig,
    ) -> AutoPickupConfig {
        let Some(mutex) = STATE.get() else {
            return AutoPickupConfig::default();
        };
        let Ok(mut guard) = mutex.lock() else {
            return AutoPickupConfig::default();
        };
        let snap = f(&mut guard);
        drop(guard);

        log::info(&format!("auto_pickup changed: {snap}"));
        if let Some(dir) = BASE_DIR.get()
            && let Err(err) = config::save_auto_pickup_config(dir, &snap)
        {
            log::info(&format!("auto_pickup config save failed: {err}"));
        }
        snap
    }

    /// Requests at most one drop. Must run on the game thread, outside object updates.
    pub(crate) fn tick(now_ms: u64) {
        if !READY.load(Ordering::Acquire)
            || !overlay::is_pickup_game_state(overlay::current_game_state())
        {
            return;
        }
        let Some(mutex) = STATE.get() else {
            return;
        };
        let Ok(mut state) = mutex.try_lock() else {
            return;
        };
        if !state.is_due(now_ms) {
            return;
        }

        // SAFETY: Runs on the game thread in a dungeon; all pointers are null-checked and the
        // layout and functions were verified against 0627 `DNF.exe`.
        let Some((player, drop_obj, code)) = (unsafe { find_drop(&state, now_ms) }) else {
            return;
        };
        let teleport = state.snapshot().range == PickupRange::Room;
        state.record_request(drop_obj as usize, code, now_ms);
        // Released first: the native request may pump messages and re-enter the overlay.
        drop(state);

        // SAFETY: `player` and `drop_obj` were read from live game lists in this same call.
        let (accepted, player_pos, drop_pos) = unsafe {
            let player_pos = position(player);
            let drop_pos = position(drop_obj);
            let accepted = request_pickup(player, drop_obj, teleport);
            (accepted, player_pos, drop_pos)
        };
        if REQUEST_COUNT.fetch_add(1, Ordering::Relaxed) < MAX_LOGGED_REQUESTS {
            log::info(&format!(
                "auto_pickup requested code={code}, player={player_pos:?}, drop={drop_pos:?}, accepted={accepted}"
            ));
        }
    }

    unsafe fn read_ptr(address: usize) -> *mut u8 {
        // SAFETY: Caller guarantees `address` is a readable pointer-sized slot.
        unsafe { ptr::read_unaligned(address as *const *mut u8) }
    }

    unsafe fn field_ptr(object: *mut u8, offset: usize) -> *mut u8 {
        // SAFETY: Caller guarantees `object + offset` is a readable pointer-sized field.
        unsafe { read_ptr(object as usize + offset) }
    }

    /// Reads the function pointer at byte `offset` of the object's vtable.
    unsafe fn virtual_fn(object: *mut u8, offset: usize) -> usize {
        // SAFETY: Caller guarantees `object` is a live C++ object whose vtable covers `offset`.
        unsafe { read_ptr(read_ptr(object as usize) as usize + offset) as usize }
    }

    unsafe fn coord(object: *mut u8, offset: usize) -> i32 {
        // SAFETY: `offset` names a `CObject` coordinate getter without stack arguments.
        unsafe {
            let get: GetCoordFn = transmute(virtual_fn(object, offset));
            get(object)
        }
    }

    unsafe fn position(object: *mut u8) -> (i32, i32) {
        // SAFETY: Same contract as `coord`.
        unsafe { (coord(object, VT_GET_X), coord(object, VT_GET_Y)) }
    }

    unsafe fn find_drop(state: &AutoPickupState, now_ms: u64) -> Option<(*mut u8, *mut u8, u32)> {
        let foot_only = state.snapshot().range == PickupRange::Foot;

        // SAFETY: Globals and offsets are verified 0627 layout; each pointer is null-checked.
        unsafe {
            let player = read_ptr(LOCAL_PLAYER_PTR);
            let ui = read_ptr(UI_MANAGER_PTR);
            if player.is_null() || ui.is_null() || read_ptr(INVENTORY_PTR).is_null() {
                return None;
            }
            if field_ptr(ui, UI_MODALS_BEGIN) != field_ptr(ui, UI_MODALS_END) {
                return None;
            }
            let map = field_ptr(player, OBJECT_MAP);
            if map.is_null() {
                return None;
            }

            let begin = field_ptr(map, MAP_OBJECTS_BEGIN) as usize;
            let end = field_ptr(map, MAP_OBJECTS_END) as usize;
            if begin == 0 || end <= begin {
                return None;
            }
            for slot in (begin..end).step_by(size_of::<usize>()) {
                let object = read_ptr(slot);
                if object.is_null() {
                    continue;
                }
                let is_type: IsTypeFn = transmute(virtual_fn(object, VT_IS_TYPE));
                if is_type(object, OBJECT_TYPE_DROP) == 0 || *object.add(DROP_REQUESTED) != 0 {
                    continue;
                }
                let item = field_ptr(object, DROP_ITEM);
                if item.is_null() {
                    continue;
                }
                let item_info: ItemInfoFn = transmute(virtual_fn(item, VT_ITEM_INFO));
                let info = item_info(item);
                if info.is_null() {
                    continue;
                }
                let code = ptr::read_unaligned(info.add(ITEM_INFO_CODE).cast::<u32>());
                if !state.wants(object as usize, code, now_ms) {
                    continue;
                }
                if foot_only {
                    let in_range: InRangeFn = transmute(IN_PICKUP_RANGE);
                    if in_range(map, player, object) == 0 {
                        continue;
                    }
                }
                return Some((player, object, code));
            }
        }
        None
    }

    /// Same call sequence as the native creature pickup `0x00E0_C320`: stand on the drop, request
    /// it, and step back, all before the next frame is simulated or drawn.
    unsafe fn request_pickup(player: *mut u8, drop_obj: *mut u8, teleport: bool) -> bool {
        // SAFETY: Entry bytes were verified at install time and both objects are live.
        unsafe {
            let set_pos: SetPosFn = transmute(virtual_fn(player, VT_SET_POS));
            let begin_move: PickupMoveFn = transmute(BEGIN_PICKUP_MOVE);
            let request: RequestPickupFn = transmute(REQUEST_PICKUP);
            let end_move: PickupMoveFn = transmute(END_PICKUP_MOVE);

            let home = position(player);
            if teleport {
                let (x, y) = position(drop_obj);
                set_pos(player, x, y, coord(player, VT_GET_Z));
            }

            let at = position(player);
            begin_move(player, at.0, at.1);
            let accepted = request(read_ptr(INVENTORY_PTR), drop_obj) != 0;
            end_move(player, at.0, at.1);

            if teleport {
                set_pos(player, home.0, home.1, coord(player, VT_GET_Z));
            }
            accepted
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AutoPickupState, MAX_ATTEMPTS, REQUEST_INTERVAL_MS, RETRY_DELAY_MS};
    use crate::config::{AutoPickupConfig, MAX_PICKUP_CODES, PickupRange};

    fn state(codes_only: bool, codes: &[u32]) -> AutoPickupState {
        AutoPickupState::from_config(&AutoPickupConfig {
            enabled: true,
            range: PickupRange::Room,
            codes_only,
            codes: codes.to_vec(),
        })
    }

    #[test]
    fn is_off_by_default_and_paces_requests() {
        assert!(!AutoPickupState::from_config(&AutoPickupConfig::default()).is_due(0));

        let mut s = state(false, &[]);
        assert!(s.is_due(0));
        s.record_request(0x1000, 1, 0);
        assert!(!s.is_due(REQUEST_INTERVAL_MS - 1));
        assert!(s.is_due(REQUEST_INTERVAL_MS));
    }

    #[test]
    fn filters_by_code_only_when_asked() {
        let all = state(false, &[6515]);
        assert!(all.wants(0x1000, 1, 0));

        let listed = state(true, &[0, 6515]);
        assert!(listed.wants(0x1000, 0, 0)); // gold
        assert!(listed.wants(0x1000, 6515, 0));
        assert!(!listed.wants(0x1000, 1, 0));

        // An empty list picks nothing instead of everything.
        assert!(!state(true, &[]).is_due(0));
    }

    #[test]
    fn retries_a_refused_drop_a_limited_number_of_times() {
        let mut s = state(false, &[]);
        let mut now = 0;
        for _ in 0..MAX_ATTEMPTS {
            assert!(s.wants(0x1000, 7, now));
            s.record_request(0x1000, 7, now);
            assert!(!s.wants(0x1000, 7, now + RETRY_DELAY_MS - 1));
            now += RETRY_DELAY_MS;
        }
        assert!(!s.wants(0x1000, 7, now));
        // A different drop, or another item at a reused address, is unaffected.
        assert!(s.wants(0x2000, 7, now));
        assert!(s.wants(0x1000, 8, now));

        // Changing any setting gives refused drops a fresh start.
        s.set_range(PickupRange::Foot);
        assert!(s.wants(0x1000, 7, now));
    }

    #[test]
    fn edits_settings_without_duplicates_or_overflow() {
        let mut s = state(true, &[]);
        s.add_code(6515);
        assert_eq!(s.add_code(6515).codes, vec![6515]);
        assert_eq!(s.remove_code(6515).codes, Vec::<u32>::new());
        for code in 0..(MAX_PICKUP_CODES as u32 + 5) {
            s.add_code(code);
        }
        assert_eq!(s.snapshot().codes.len(), MAX_PICKUP_CODES);
        assert!(!s.toggle_codes_only().codes_only);
        assert!(!s.toggle_enabled().enabled);
    }
}
