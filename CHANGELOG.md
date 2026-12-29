# Changelog

All notable changes to `browser-blood-core` (`browser_blood_core`) are documented in this file.

## [0.2.0] - 2026-12-28

### Added
- **`uri.blood`**: Added `resolve_web_target` and `is_direct_web_input` for unrestricted direct open-web navigation (`https://`, explicit `http://`, bare public domains including colons in paths/queries, and `host:port`), while keeping dangerous schemes (`javascript:`, `file:`, `data:`) safely routed to search and preserving strict SSRF protection in `is_safe_url`.
- **`uri.blood`**: Updated `normalize_ce_uri` to preserve explicit `http://` and local/LAN `host:port` via `ce://web/http/...` instead of forcing HTTPS, and to handle bare domains with colons in path/query (`en.wikipedia.org/wiki/Portal:Science`, `github.com/issues?q=is:open`).
- **`ffi.blood` & `bindings/browser_blood_core.rs`**: Exported `bbc_is_direct_web_input` C-ABI symbol and safe Rust wrapper `is_direct_web_input`.
- Added unit tests in `src/tests.blood` covering open-web URLs, domains, `host:port`, and FFI parity (15/15 VM + native tests passing, 0 lint findings).

## [0.1.0] - 2026-12-28

### Security Hardening (`a2f60a3`)
- **`uri.blood`**: Blocked decimal, hex, octal, and shorthand IPv4 SSRF bypasses, expanded IPv6 private/loopback/link-local SSRF blocking, and rejected control-character URI passthrough.
- Added adversarial SSRF and control-character regression tests in `src/tests.blood` (14/14 VM tests passing).

### Added (`754de6a`)
- **`html.blood`**: Single-pass `html_escape` and safe `percent_decode` with unit tests.

### Added (`36a67b9`)
- Initial pure Blood `v0.0.23` (`caps: []`) browser core:
  - `uri.blood`: `clean_slug`, `is_safe_url`, `normalize_ce_uri`, `hit_uri`, `is_market_handle`.
  - `omnibox.blood`: Deterministic tiered `score_suggestion` and `rank_omnibox` with canonical URI deduplication.
  - `tabs.blood`: LRU tab sleep scheduler (`TabSlot`, `pick_tabs_to_suspend`) and zero-allocation `pick_tabs_to_suspend_into` (`@budget(max_heap_allocs: 0)`).
  - `ffi.blood` & `bindings/`: C-ABI exports (`bbc_is_safe_url`, `bbc_is_market_handle`, `bbc_pick_tabs_to_suspend`), safe Rust wrappers, and `browser-native` `--features blood-core` integration.
