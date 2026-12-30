# Changelog

All notable changes to `browser-blood-core` (`browser_blood_core`) are documented in this file.

## [0.4.0] - 2026-12-30

### Added — Fail-Closed One-Call Tab Deduplication (`browser.tabs.dedupe`)
- **`src/tab_dedupe.blood`**: Deterministic Pure Blood `0.0.26` tab deduplication planner (`DedupeTab`, `DedupeOptions`, `default_dedupe_options`, `DedupeGroup`, `DedupeReceipt`, `canonicalize_tab_url`, `is_blank_tab_url`, `is_tab_hard_protected`, `plan_tab_dedupe`):
  - Canonicalizes `ce://` (normalizing `cell://` -> `ce://`) and `http(s)://` URLs (lowercasing scheme/host, stripping default ports `:443`/`:80` and trailing `/`, while preserving `?query` and `#fragment`).
  - Hard safety protections (fail-closed, NEVER closed): `pinned == true`, `active == true`, `loading == true`, `workload == "passkeyauth"` or `classify_tab_workload(url) == .PasskeyAuth` (`ce://approve`, `https://apps.ce-net.com/approve`), invalid `id == 0`, and malformed duplicate tab IDs.
  - Survivor priority: `pinned` > `active` > `live` > lowest `index` (> lowest `id`); closes unloaded (`!live`) and higher-index duplicates first up to `max_close`.
  - Optional `prune_blank` mode collapses extra blank/new-tab tabs (`ce://newtab`, `about:blank`, empty URL) down to 1 survivor.
  - Emits deterministic 64-hex BLAKE3-256 `receipt_cid` via `std.hash.blake3`.
- **`src/cap_dispatch.blood`**: Registered `tabs.dedupe` and `browser.tabs.dedupe` under `BrowserRight.CloseTab` (fail-closed `InsufficientRight` on read-only grants).
- **`src/tab_dedupe_tests.blood`**: Added 13 new Pure Blood `0.0.26` VM tests bringing suite to **86 / 86 PASS** with **0 lint findings**.

## [0.3.0] - 2026-12-29

### Added — Pure Blood Non-Chromium Browser Engine Subsystems
- **`dom.blood`**: Streaming HTML5-style tokenizer & flat arena-allocated DOM tree (`DomArena`, `parse_html`, 14 HTML5 void elements, entity decoding, rawtext `<script>`/`<style>`, `DOM_MAX_DEPTH = 256` nesting guard, query helpers).
- **`css.blood`**: Stylesheet parser & cascade engine (`parse_css`, `selector_specificity`, right-to-left selector matching, `compute_style` with inheritance, specificity, `!important`, inline style precedence, and box shorthands).
- **`layout.blood`**: Deterministic Block + Flexbox (`FlexRow`/`FlexCol`) box-model layout engine (`compute_layout`, `DisplayMode.None` exclusion, `flex_grow` distribution, `hit_test_layout`).
- **`paint.blood`**: Viewport-culled 256×256 tiled display-list paint pipeline (`build_display_list`, `bin_into_tiles`, `mark_dirty_tiles` incremental repaint invalidation).
- **`shield.blood`**: Zero-allocation (`@budget(max_heap_allocs: 0)`) domain-boundary Ad/Tracker Shield (`check_request_shield`, `is_ad_domain`, `is_tracker_domain`, `strip_tracking_query` removing `utm_*`/`fbclid`/`gclid`/`mc_eid`/`msclkid`/`igshid`/`yclid`).
- **`cache.blood`**: Memory-budgeted content-addressed LRU `ResponseCache` with overflow-safe TTL, immutable `ce://` CID pinning, and two-tier eviction.
- **`ffi.blood`**: Added C-ABI exports `bbc_shield_check`, `bbc_is_ad_or_tracker_domain`, `bbc_dom_node_count`, and `bbc_css_rule_count` (8 total `bbc_*` symbols).
- Added 33 new Blood VM unit tests (`dom_css_tests.blood`, `layout_paint_tests.blood`, `shield_cache_tests.blood`) bringing total suite to **48 / 48 PASS**.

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
