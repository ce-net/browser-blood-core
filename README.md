# browser-blood-core (`browser_blood_core`)

Pure, deterministic Blood `0.0.26` core library for CE Browser (`browser-native` and `blood-browser-cell`) with zero-allocation hot paths and `caps: []`.

## Architecture Overview

`browser_blood_core` provides a single, auditable implementation of browser security and UI scheduling primitives shared between the native Tauri/Rust shell and Blood browser cells:

- **URI & WHATWG SSRF Guard (`uri`)**: Normalizes `ce://` URIs, validates market handles, and blocks unsafe schemes, control characters, and private/loopback/link-local IPv4 (including decimal, hex, octal, and shorthand forms) and IPv6 addresses.
- **HTML & Percent Encoding (`html`)**: Single-pass `html_escape` and safe `percent_decode` to prevent XSS and double-decoding bugs.
- **Omnibox Ranking (`omnibox`)**: Deterministic tiered suggestion scoring and canonical URI deduplication.
- **Zero-Alloc Tab Sleep Scheduler (`tabs`)**: LRU tab suspension (`pick_tabs_to_suspend` and `@budget(max_heap_allocs: 0)` `pick_tabs_to_suspend_into`) that keeps active and pinned tabs awake.

## Quickstart

```sh
blood --db /tmp/blood-db-bbc-xhigh test --engine vm
```

Run the full local verification suite:

```sh
blood --db /tmp/blood-db-bbc-xhigh check
blood --db /tmp/blood-db-bbc-xhigh test --engine vm
blood --db /tmp/blood-db-bbc-xhigh lint
```

## Modules

| Module | Key Types & Functions | Responsibility |
| --- | --- | --- |
| `src/uri.blood` | `clean_slug`, `is_safe_url`, `resolve_web_target`, `is_direct_web_input`, `normalize_ce_uri`, `hit_uri`, `is_market_handle` | Full WHATWG IPv4/IPv6 SSRF guard, unrestricted direct open-web URL/domain/`host:port` classifier, control-char rejection & `ce://` URI normalization |
| `src/html.blood` | `html_escape`, `percent_decode` | Single-pass HTML escaping & safe percent decoding |
| `src/omnibox.blood` | `SuggestionKind`, `SuggestionInput`, `RankedSuggestion`, `score_suggestion`, `rank_omnibox` | Tiered omnibox ranking & canonical URI deduplication |
| `src/tabs.blood` | `TabSlot`, `pick_tabs_to_suspend`, `pick_tabs_to_suspend_into` | LRU tab sleep scheduler with zero-allocation `@budget(max_heap_allocs: 0)` path |
| `src/tab_dedupe.blood` | `DedupeTab`, `DedupeOptions`, `DedupeReceipt`, `canonicalize_tab_url`, `is_tab_hard_protected`, `plan_tab_dedupe` | Fail-closed deterministic redundant tab deduplication (`browser.tabs.dedupe`) with BLAKE3-256 `receipt_cid` and hard safety protections |
| `src/routing.blood` | URL classification, loopback detection, internal pages, route TTL | Borrowed byte slices for the navigation path |
| `src/ui_perf.blood` | State fingerprints, IPC deduplication, scoring, eviction, polling | Stateless UI policies |
| `src/ffi.blood` | `bbc_*` | C ABI shared by the static and dynamic libraries |
| `src/tests.blood`, `src/*_tests.blood` | VM tests | Includes direct calls to the exported route and UI functions |

## FFI & Integration Guide

### Route and UI contracts

The nine functions below use borrowed buffers and fixed-width integers. Each slice becomes a `const uint8_t *` followed by a `size_t` in C. An empty slice may use `(NULL, 0)`. Pass valid lengths and keep buffers readable and immutable through the call. Check `blood_last_trap_code()` immediately on the same thread if a zero result could be ambiguous.

| Export and inputs | Result |
| --- | --- |
| `bbc_classify_url(url)` | 0 unknown, 1 CE, 2 HTTPS, 3 HTTP, 4 about/internal, 5 file, 6 blocked scheme |
| `bbc_has_loopback_leak(url)` | 1 for a local proxy endpoint or a loopback CE web bridge |
| `bbc_is_internal_page(url)` | 1 for a built-in CE page, matching the complete host |
| `bbc_route_cache_ttl_ms(url, resolved)` | CE resolver hits get 60,000 ms and misses get 1,000 ms. Zero disables caching. |
| `bbc_fnv1a64(bytes)` | Unsigned 64-bit FNV-1a over the exact bytes |
| `bbc_should_skip_emit(previous_hash, current_hash)` | 1 when hashes match. Always send the first snapshot and track the last successful emit separately per event stream. |
| `bbc_omnibox_score(query, url, title)` | ASCII case-insensitive. Exact and prefix URI matches outrank title and URL substring matches. Native CE routes gain 20 points within a tier. Blank queries and misses score zero. |
| `bbc_webview_eviction_count(live, ram_mb, pressure)` | Pressure 0 means normal, 1 warning, 2+ critical. At 8 GiB the target is three live views normally and one under pressure. Use the game-aware LRU to protect active and pinned tabs. |
| `bbc_poll_interval_ms(hidden, busy)` | 250 ms busy, 2,000 ms idle. When hidden, zero means cancel the timer until visible again. |

The shell owns the resolver cache. Key it by route, identity and authorization scope. Invalidate it on revocation or route changes, and cap reuse at grant expiry. Apply the existing capability and navigation checks on every use. The classifier and UI fingerprints grant no access.

### Build both libraries and the C header

```sh
blood --db /tmp/blood-db-bbc-xhigh build browser_blood_core --release --opt 3 --lto full \
  --emit staticlib --emit-header include/browser_blood_core.h \
  -o dist/libbrowser_blood_core.a
blood --db /tmp/blood-db-bbc-xhigh build browser_blood_core --release --opt 3 --lto full \
  --emit cdylib -o dist/cdylib/libbrowser_blood_core.dylib
```

On Linux arm64 CI/release builds where broad CPU compatibility is desired, set `BLOOD_CPU=generic`.

### Linking from `browser-native` (Rust / Tauri)

`browser-native` integrates this library behind the optional `blood-core` Cargo feature in `src-tauri/Cargo.toml`:

1. **Prebuilt staticlib (recommended for CI / cross-builds):**
   ```sh
   BROWSER_BLOOD_CORE_LIB_DIR=/path/to/browser-blood-core/dist \
     cargo build --manifest-path src-tauri/Cargo.toml --features blood-core
   ```
2. **Automatic local Blood rebuild:**
   ```sh
   cargo build --manifest-path src-tauri/Cargo.toml --features blood-core
   ```
   (`BROWSER_BLOOD_CORE_SRC_DIR`, `BLOOD_BIN`, and `BLOOD_TARGET` may be overridden.)

Drop-in Rust bindings live in `bindings/`:
- **`bindings/browser_blood_core.rs`**: Safe Rust wrappers (`is_safe_url`, `is_market_handle`, `pick_tabs_to_suspend`, `pick_tabs_to_suspend_into`, `TabSlot`).
- **`bindings/build_rs_snippet.rs`**: `build.rs` snippet supporting both `BROWSER_BLOOD_CORE_LIB_DIR` and `blood build --release --opt 3 --emit staticlib`.

When `--features blood-core` is disabled, `browser-native/src-tauri/src/blood_core.rs` falls back cleanly to pure Rust so existing builds never break.

### Linking from `blood-browser-cell` (Blood)

Pure Blood packages such as `blood-browser-cell` can depend on `browser_blood_core` directly as a local `Dep` in `package.blood` (no C-ABI shim required).

## Contributing & License

- See [CONTRIBUTING.md](CONTRIBUTING.md) for Blood `0.0.23` setup, PR checks, and publishing to the CE-Net Capability Graph via `ce-market-cli contribute`.
- See [CHANGELOG.md](CHANGELOG.md) for release and security hardening history.
- Licensed under the [MIT License](LICENSE).
