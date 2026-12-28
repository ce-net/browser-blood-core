# Changelog

All notable changes to `browser-blood-core` (`browser_blood_core`) are documented in this file.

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
