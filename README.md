# `browser-blood-core`

Pure Blood core library for CE Browser (`browser-native` and `blood-browser-cell`), providing deterministic, zero-duplication implementations of:

- **URI & SSRF safety (`src/uri.blood`)**: `clean_slug`, `is_safe_url`, `normalize_ce_uri`, `hit_uri`, `is_market_handle`
- **Omnibox ranking (`src/omnibox.blood`)**: `score_suggestion`, `rank_suggestions` with strict tier ordering and canonical URI deduplication
- **LRU tab sleep scheduler (`src/tabs.blood`)**: `TabSlot`, `pick_tabs_to_suspend`, and zero-allocation `pick_tabs_to_suspend_into`
- **C-ABI FFI surface (`src/ffi.blood`)**: `@export` symbols `bbc_is_safe_url`, `bbc_is_market_handle`, `bbc_pick_tabs_to_suspend`

## Verify Locally (Blood)

```sh
blood test --engine vm
blood check
blood lint
```

## Build Static Library & C Header

```sh
blood build browser_blood_core --release --opt 3 \
  --emit staticlib --emit-header include/browser_blood_core.h \
  -o dist/libbrowser_blood_core.a
```

On Linux arm64 CI/release builds where broad CPU compatibility is desired, set `BLOOD_CPU=generic`.

## Linking from `browser-native` (Rust / Tauri)

`browser-native` integrates this crate behind the optional `blood-core` Cargo feature in `src-tauri/Cargo.toml`:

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

Drop-in Rust bindings and `build.rs` integration live in:
- `bindings/browser_blood_core.rs` — safe Rust wrappers (`is_safe_url`, `is_market_handle`, `pick_tabs_to_suspend`, `pick_tabs_to_suspend_into`, `TabSlot`)
- `bindings/build_rs_snippet.rs` — `build.rs` snippet supporting both `BROWSER_BLOOD_CORE_LIB_DIR` and `blood build --release --opt 3 --emit staticlib`

When `--features blood-core` is disabled, `browser-native/src-tauri/src/blood_core.rs` falls back cleanly to pure Rust so existing builds never break.

## Linking from `blood-browser-cell` (Blood)

Pure Blood packages such as `blood-browser-cell` can depend on `browser-blood-core` directly as a local package `Dep` in `package.blood` (no C-ABI shim required) and call `browser_blood_core.is_safe_url`, `browser_blood_core.is_market_handle`, `browser_blood_core.normalize_ce_uri`, `browser_blood_core.rank_suggestions`, and `browser_blood_core.pick_tabs_to_suspend` directly with full type safety and VM/native test coverage.
