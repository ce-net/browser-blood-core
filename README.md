# browser-blood-core (`browser_blood_core`)

Pure, deterministic, zero-allocation-budgeted Blood `v0.0.23` core library for CE Browser (`browser-native` and `blood-browser-cell`) (`caps: []`).

## Architecture Overview

`browser_blood_core` provides a single, auditable implementation of browser security and UI scheduling primitives shared between the native Tauri/Rust shell and Blood browser cells:

- **URI & WHATWG SSRF Guard (`uri`)**: Normalizes `ce://` URIs, validates market handles, and blocks unsafe schemes, control characters, and private/loopback/link-local IPv4 (including decimal, hex, octal, and shorthand forms) and IPv6 addresses.
- **HTML & Percent Encoding (`html`)**: Single-pass `html_escape` and safe `percent_decode` to prevent XSS and double-decoding bugs.
- **Omnibox Ranking (`omnibox`)**: Deterministic tiered suggestion scoring and canonical URI deduplication.
- **Zero-Alloc Tab Sleep Scheduler (`tabs`)**: LRU tab suspension (`pick_tabs_to_suspend` and `@budget(max_heap_allocs: 0)` `pick_tabs_to_suspend_into`) that keeps active and pinned tabs awake.

## Quickstart

```sh
blood test --engine vm
```

Run the full local verification suite:

```sh
blood test --engine vm && blood check && blood lint
```

## Modules

| Module | Key Types & Functions | Responsibility |
| --- | --- | --- |
| `src/uri.blood` | `clean_slug`, `is_safe_url`, `resolve_web_target`, `is_direct_web_input`, `normalize_ce_uri`, `hit_uri`, `is_market_handle` | Full WHATWG IPv4/IPv6 SSRF guard, unrestricted direct open-web URL/domain/`host:port` classifier, control-char rejection & `ce://` URI normalization |
| `src/html.blood` | `html_escape`, `percent_decode` | Single-pass HTML escaping & safe percent decoding |
| `src/omnibox.blood` | `SuggestionKind`, `SuggestionInput`, `RankedSuggestion`, `score_suggestion`, `rank_omnibox` | Tiered omnibox ranking & canonical URI deduplication |
| `src/tabs.blood` | `TabSlot`, `pick_tabs_to_suspend`, `pick_tabs_to_suspend_into` | LRU tab sleep scheduler with zero-allocation `@budget(max_heap_allocs: 0)` path |
| `src/ffi.blood` | `bbc_is_safe_url`, `bbc_is_market_handle`, `bbc_is_direct_web_input`, `bbc_pick_tabs_to_suspend` | C-ABI `@export` surface (`ffi: Ffi { symbols: ["bbc_*"] }`) |
| `src/tests.blood` | 15 VM + native unit & adversarial tests | Full coverage of SSRF bypasses, open-web direct navigation, HTML escaping, omnibox ranking, tab suspension & FFI |

## FFI & Integration Guide

### Build Static Library & C Header

```sh
blood build browser_blood_core --release --opt 3 \
  --emit staticlib --emit-header include/browser_blood_core.h \
  -o dist/libbrowser_blood_core.a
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
