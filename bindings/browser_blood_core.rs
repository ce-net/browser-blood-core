// Drop-in safe Rust FFI bindings for `libbrowser_blood_core.a` (built by `blood 0.0.26`).
//
// C ABI surface matches `src/ffi.blood` (`bbc_*`) and `blood build browser_blood_core
// --release --opt 3 --emit staticlib --emit-header include/browser_blood_core.h`.

pub const TAB_FLAG_LIVE: u32 = 1;
pub const TAB_FLAG_PINNED: u32 = 2;
pub const TAB_FLAG_GAME: u32 = 4;
pub const TAB_FLAG_MULTIPLAYER: u32 = 8;
pub const TAB_FLAG_AUDIO: u32 = 16;

pub const BROWSER_RIGHT_READ_TABS: u32 = 1;
pub const BROWSER_RIGHT_OPEN_TAB: u32 = 2;
pub const BROWSER_RIGHT_NAVIGATE: u32 = 4;
pub const BROWSER_RIGHT_FOCUS_TAB: u32 = 8;
pub const BROWSER_RIGHT_CLOSE_TAB: u32 = 16;
pub const BROWSER_RIGHT_CONTROL_GAME_MODE: u32 = 32;
pub const BROWSER_RIGHT_EVAL_JS: u32 = 64;
pub const BROWSER_RIGHT_SCREENSHOT: u32 = 128;
pub const BROWSER_RIGHT_PERF_STATS: u32 = 256;
pub const BROWSER_RIGHT_ADMIN: u32 = 512;

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TabSlot {
    pub id: u32,
    pub live: bool,
    pub last_used_ms: u64,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GameTabSlot {
    pub id: u32,
    pub flags: u32,
    pub last_used_ms: u64,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PerfPolicy {
    pub target_fps: u32,
    pub frame_budget_us: u32,
    pub max_dpr_x100: u32,
    pub max_live_tabs: u32,
    pub suspend_bg_tabs: bool,
    pub pause_hidden_raf: bool,
    pub cache_tier: u8,
    pub webgl_power_high: bool,
}

const _: () = {
    assert!(core::mem::size_of::<TabSlot>() == 16);
    assert!(core::mem::align_of::<TabSlot>() == 8);
    assert!(core::mem::size_of::<GameTabSlot>() == 16);
    assert!(core::mem::align_of::<GameTabSlot>() == 8);
};

#[link(name = "browser_blood_core", kind = "static")]
extern "C" {
    pub fn bbc_classify_url(url_ptr: *const u8, url_len: usize) -> u8;
    pub fn bbc_has_loopback_leak(url_ptr: *const u8, url_len: usize) -> u8;
    pub fn bbc_route_cache_ttl_ms(url_ptr: *const u8, url_len: usize, resolved: u8) -> u64;
    pub fn bbc_is_internal_page(url_ptr: *const u8, url_len: usize) -> u8;
    pub fn bbc_should_skip_emit(previous_hash: u64, current_hash: u64) -> u8;
    pub fn bbc_fnv1a64(bytes_ptr: *const u8, bytes_len: usize) -> u64;
    pub fn bbc_omnibox_score(
        query_ptr: *const u8,
        query_len: usize,
        url_ptr: *const u8,
        url_len: usize,
        title_ptr: *const u8,
        title_len: usize,
    ) -> u32;
    pub fn bbc_webview_eviction_count(live: u32, ram_mb: u32, pressure: u8) -> u32;
    pub fn bbc_poll_interval_ms(hidden: u8, busy: u8) -> u32;

    pub fn bbc_is_safe_url(url_ptr: *const u8, url_len: usize) -> u8;
    pub fn bbc_is_market_handle(host_ptr: *const u8, host_len: usize) -> u8;
    pub fn bbc_is_direct_web_input(input_ptr: *const u8, input_len: usize) -> u8;
    pub fn bbc_pick_tabs_to_suspend(
        tabs_ptr: *const TabSlot,
        tabs_len: usize,
        active_tab_id: u32,
        max_live: u64,
        out_ids_ptr: *mut u32,
        out_ids_len: usize,
    ) -> u32;
    pub fn bbc_shield_check(
        host_ptr: *const u8,
        host_len: usize,
        path_ptr: *const u8,
        path_len: usize,
        flags: u8,
    ) -> u8;
    pub fn bbc_is_ad_or_tracker_domain(host_ptr: *const u8, host_len: usize) -> u8;
    pub fn bbc_dom_node_count(html_ptr: *const u8, html_len: usize) -> u64;
    pub fn bbc_css_rule_count(css_ptr: *const u8, css_len: usize) -> u64;

    pub fn bbc_is_game_url(url_ptr: *const u8, url_len: usize) -> u8;
    pub fn bbc_classify_workload(url_ptr: *const u8, url_len: usize) -> u8;
    pub fn bbc_requires_https_webauthn(host_ptr: *const u8, host_len: usize) -> u8;
    pub fn bbc_is_webauthn_origin_valid(url_ptr: *const u8, url_len: usize) -> u8;
    pub fn bbc_pick_tabs_to_suspend_game_aware(
        tabs_ptr: *const GameTabSlot,
        tabs_len: usize,
        active_tab_id: u32,
        max_live: u64,
        game_mode_active: u8,
        out_ids_ptr: *mut u32,
        out_ids_len: usize,
    ) -> u32;
    pub fn bbc_compute_game_perf_policy(
        workload_code: u8,
        mode_code: u8,
        host_dpr_x100: u32,
        live_tab_count: u32,
        out_fields_ptr: *mut u32,
        out_fields_len: usize,
    ) -> u32;
    pub fn bbc_classify_asset_policy(path_ptr: *const u8, path_len: usize, is_private: u8) -> u16;
    pub fn bbc_verify_browser_cap(
        op_ptr: *const u8,
        op_len: usize,
        target_url_ptr: *const u8,
        target_url_len: usize,
        rights_mask: u32,
        issued_at_s: u64,
        expires_at_s: u64,
        now_s: u64,
        flags: u8,
    ) -> i32;
    pub fn bbc_attenuate_rights_mask(
        parent_mask: u32,
        child_mask: u32,
        parent_exp_s: u64,
        child_exp_s: u64,
        parent_depth: u32,
        now_s: u64,
    ) -> i32;

    pub fn bbc_check_tab_policy(
        op_ptr: *const u8,
        op_len: usize,
        target_url_ptr: *const u8,
        target_url_len: usize,
        tab_policy_mask: u32,
    ) -> i32;

    pub fn blood_thread_enter() -> i32;
    pub fn blood_thread_leave();
    pub fn blood_last_trap_code() -> i32;
    pub fn blood_last_trap_msg() -> *const core::ffi::c_char;
    pub fn blood_cdylib_last_trap() -> i32;
}

#[inline]
fn slice_ptr<T>(s: &[T]) -> (*const T, usize) {
    if s.is_empty() {
        (core::ptr::null(), 0)
    } else {
        (s.as_ptr(), s.len())
    }
}

#[inline]
fn slice_mut_ptr<T>(s: &mut [T]) -> (*mut T, usize) {
    if s.is_empty() {
        (core::ptr::null_mut(), 0)
    } else {
        (s.as_mut_ptr(), s.len())
    }
}

#[inline]
pub fn classify_url(url: &str) -> u8 {
    let (ptr, len) = slice_ptr(url.as_bytes());
    unsafe { bbc_classify_url(ptr, len) }
}

#[inline]
pub fn has_loopback_leak(url: &str) -> bool {
    let (ptr, len) = slice_ptr(url.as_bytes());
    unsafe { bbc_has_loopback_leak(ptr, len) != 0 }
}

/// Scope cached resolver results to the current identity and grants.
#[inline]
pub fn route_cache_ttl_ms(url: &str, resolved: bool) -> u64 {
    let (ptr, len) = slice_ptr(url.as_bytes());
    unsafe { bbc_route_cache_ttl_ms(ptr, len, resolved as u8) }
}

#[inline]
pub fn is_internal_page(url: &str) -> bool {
    let (ptr, len) = slice_ptr(url.as_bytes());
    unsafe { bbc_is_internal_page(ptr, len) != 0 }
}

/// Always emit the first snapshot. Compare subsequent ones per event stream.
#[inline]
pub fn should_skip_emit(previous_hash: u64, current_hash: u64) -> bool {
    unsafe { bbc_should_skip_emit(previous_hash, current_hash) != 0 }
}

#[inline]
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let (ptr, len) = slice_ptr(bytes);
    unsafe { bbc_fnv1a64(ptr, len) }
}

#[inline]
pub fn omnibox_score(query: &str, url: &str, title: &str) -> u32 {
    let (qp, ql) = slice_ptr(query.as_bytes());
    let (up, ul) = slice_ptr(url.as_bytes());
    let (tp, tl) = slice_ptr(title.as_bytes());
    unsafe { bbc_omnibox_score(qp, ql, up, ul, tp, tl) }
}

/// Pressure is 0 for normal, 1 for warning, and 2 or higher for critical.
#[inline]
pub fn webview_eviction_count(live: u32, ram_mb: u32, pressure: u8) -> u32 {
    unsafe { bbc_webview_eviction_count(live, ram_mb, pressure) }
}

/// A zero interval disables polling until the next visibility change.
#[inline]
pub fn poll_interval_ms(hidden: bool, busy: bool) -> u32 {
    unsafe { bbc_poll_interval_ms(hidden as u8, busy as u8) }
}

#[inline]
pub fn check_tab_policy(op: &str, target_url: &str, tab_policy_mask: u32) -> i32 {
    let (op_ptr, op_len) = slice_ptr(op.as_bytes());
    let (url_ptr, url_len) = slice_ptr(target_url.as_bytes());
    unsafe { bbc_check_tab_policy(op_ptr, op_len, url_ptr, url_len, tab_policy_mask) }
}

#[inline]
pub fn is_safe_url(url: &str) -> bool {
    let (ptr, len) = slice_ptr(url.as_bytes());
    unsafe { bbc_is_safe_url(ptr, len) != 0 }
}

#[inline]
pub fn is_market_handle(host: &str) -> bool {
    let (ptr, len) = slice_ptr(host.as_bytes());
    unsafe { bbc_is_market_handle(ptr, len) != 0 }
}

#[inline]
pub fn is_direct_web_input(input: &str) -> bool {
    let (ptr, len) = slice_ptr(input.as_bytes());
    unsafe { bbc_is_direct_web_input(ptr, len) != 0 }
}

#[inline]
pub fn is_game_url(url: &str) -> bool {
    let (ptr, len) = slice_ptr(url.as_bytes());
    unsafe { bbc_is_game_url(ptr, len) != 0 }
}

#[inline]
pub fn classify_workload(url: &str) -> u8 {
    let (ptr, len) = slice_ptr(url.as_bytes());
    unsafe { bbc_classify_workload(ptr, len) }
}

#[inline]
pub fn requires_https_webauthn(host: &str) -> bool {
    let (ptr, len) = slice_ptr(host.as_bytes());
    unsafe { bbc_requires_https_webauthn(ptr, len) != 0 }
}

#[inline]
pub fn is_webauthn_origin_valid(url: &str) -> bool {
    let (ptr, len) = slice_ptr(url.as_bytes());
    unsafe { bbc_is_webauthn_origin_valid(ptr, len) != 0 }
}

#[inline]
pub fn pick_tabs_to_suspend_into(
    tabs: &[TabSlot],
    active_tab_id: u32,
    max_live: usize,
    out_ids: &mut [u32],
) -> usize {
    let (tp, tl) = slice_ptr(tabs);
    let (op, ol) = slice_mut_ptr(out_ids);
    let written = unsafe {
        bbc_pick_tabs_to_suspend(tp, tl, active_tab_id, max_live as u64, op, ol)
    };
    written as usize
}

#[inline]
pub fn pick_tabs_to_suspend(
    tabs: &[TabSlot],
    active_tab_id: u32,
    max_live: usize,
) -> Vec<u32> {
    if tabs.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0u32; tabs.len()];
    let n = pick_tabs_to_suspend_into(tabs, active_tab_id, max_live, &mut out);
    out.truncate(n);
    out
}

#[inline]
pub fn pick_tabs_to_suspend_game_aware(
    tabs: &[GameTabSlot],
    active_tab_id: u32,
    max_live: usize,
    game_mode_active: bool,
) -> Vec<u32> {
    if tabs.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0u32; tabs.len()];
    let (tp, tl) = slice_ptr(tabs);
    let (op, ol) = slice_mut_ptr(&mut out);
    let n = unsafe {
        bbc_pick_tabs_to_suspend_game_aware(
            tp,
            tl,
            active_tab_id,
            max_live as u64,
            if game_mode_active { 1 } else { 0 },
            op,
            ol,
        )
    } as usize;
    out.truncate(n.min(out.len()));
    out
}

#[inline]
pub fn compute_game_perf_policy(
    workload_code: u8,
    mode_code: u8,
    host_dpr_x100: u32,
    live_tab_count: u32,
) -> PerfPolicy {
    let mut fields = [0u32; 8];
    let (op, ol) = slice_mut_ptr(&mut fields);
    unsafe {
        bbc_compute_game_perf_policy(workload_code, mode_code, host_dpr_x100, live_tab_count, op, ol);
    }
    PerfPolicy {
        target_fps: fields[0],
        frame_budget_us: fields[1],
        max_dpr_x100: fields[2],
        max_live_tabs: fields[3],
        suspend_bg_tabs: fields[4] != 0,
        pause_hidden_raf: fields[5] != 0,
        cache_tier: fields[6] as u8,
        webgl_power_high: fields[7] != 0,
    }
}

#[inline]
pub fn classify_asset_policy(path: &str, is_private: bool) -> (u8, u8) {
    let (ptr, len) = slice_ptr(path.as_bytes());
    let packed = unsafe { bbc_classify_asset_policy(ptr, len, if is_private { 1 } else { 0 }) };
    ((packed & 0xff) as u8, (packed >> 8) as u8)
}

#[inline]
pub fn verify_browser_cap(
    op: &str,
    target_url: &str,
    rights_mask: u32,
    issued_at_s: u64,
    expires_at_s: u64,
    now_s: u64,
    grant_present: bool,
    revoked: bool,
    has_eval_passkey: bool,
) -> i32 {
    let (op_p, op_l) = slice_ptr(op.as_bytes());
    let (u_p, u_l) = slice_ptr(target_url.as_bytes());
    let flags = (if grant_present { 1 } else { 0 })
        | (if revoked { 2 } else { 0 })
        | (if has_eval_passkey { 4 } else { 0 });
    unsafe {
        bbc_verify_browser_cap(op_p, op_l, u_p, u_l, rights_mask, issued_at_s, expires_at_s, now_s, flags)
    }
}

#[inline]
pub fn last_trap_code() -> i32 {
    unsafe { blood_last_trap_code() }
}
