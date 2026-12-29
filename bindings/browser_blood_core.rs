// Drop-in safe Rust FFI bindings for `libbrowser_blood_core.a` (built by `blood 0.0.23`).
//
// C ABI surface matches `src/ffi.blood` (`bbc_*`) and `blood build browser_blood_core
// --release --opt 3 --emit staticlib --emit-header include/browser_blood_core.h`.

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TabSlot {
    pub id: u32,
    pub live: bool,
    pub last_used_ms: u64,
}

const _: () = {
    assert!(core::mem::size_of::<TabSlot>() == 16);
    assert!(core::mem::align_of::<TabSlot>() == 8);
};

#[link(name = "browser_blood_core", kind = "static")]
extern "C" {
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

    pub fn blood_last_trap_code() -> i32;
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

/// Returns `true` iff `url` is a safe external `http://` or `https://` URL
/// that does not target loopback, link-local, or private/internal networks.
#[inline]
pub fn is_safe_url(url: &str) -> bool {
    let (ptr, len) = slice_ptr(url.as_bytes());
    unsafe { bbc_is_safe_url(ptr, len) != 0 }
}

/// Returns `true` iff `host` is a recognized CE Open Marketplace / Village handle.
#[inline]
pub fn is_market_handle(host: &str) -> bool {
    let (ptr, len) = slice_ptr(host.as_bytes());
    unsafe { bbc_is_market_handle(ptr, len) != 0 }
}

/// Returns `true` iff `input` is a direct open-web URL, bare public domain,
/// or `host:port` suitable for immediate open-web navigation.
#[inline]
pub fn is_direct_web_input(input: &str) -> bool {
    let (ptr, len) = slice_ptr(input.as_bytes());
    unsafe { bbc_is_direct_web_input(ptr, len) != 0 }
}

/// Zero-allocation LRU tab sleep scheduler. Writes up to `out_ids.len()`
/// least-recently-used tab IDs to suspend into `out_ids` and returns how many
/// IDs were written.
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

/// Convenience allocating wrapper around [`pick_tabs_to_suspend_into`].
/// Returns the least-recently-used live tab IDs to suspend so at most
/// `max_live` tabs remain live (never suspending `active_tab_id`).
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

/// Return the last Blood runtime trap code on the current thread (`0` = success).
#[inline]
pub fn last_trap_code() -> i32 {
    unsafe { blood_last_trap_code() }
}
