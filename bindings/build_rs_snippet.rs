//! Drop-in `build.rs` snippet for linking `browser-blood-core` into `browser-native`.
//!
//! Supports either:
//! 1. Prebuilt `BROWSER_BLOOD_CORE_LIB_DIR` (ideal for CI matrix builds with `BLOOD_CPU=generic`), or
//! 2. Rebuild the static archive from Blood sources in an isolated Cargo output store.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    if let Ok(prebuilt_dir) = env::var("BROWSER_BLOOD_CORE_LIB_DIR") {
        println!("cargo:rustc-link-search=native={prebuilt_dir}");
        println!("cargo:rustc-link-lib=static=browser_blood_core");
        println!("cargo:rerun-if-changed={prebuilt_dir}/libbrowser_blood_core.a");
        println!("cargo:rerun-if-env-changed=BROWSER_BLOOD_CORE_LIB_DIR");
        return;
    }

    let core_dir = env::var("BROWSER_BLOOD_CORE_SRC_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("../../browser-blood-core"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let out_lib = out_dir.join("libbrowser_blood_core.a");

    let mut cmd = Command::new(env::var("BLOOD_BIN").unwrap_or_else(|_| "blood".into()));
    cmd.current_dir(&core_dir)
        .arg("--db")
        .arg(out_dir.join("blood-db"))
        .args([
            "build",
            "browser_blood_core",
            "--release",
            "--opt",
            "3",
            "--lto",
            "full",
            "--emit",
            "staticlib",
            "-o",
        ])
        .arg(&out_lib);

    if let Ok(target) = env::var("BLOOD_TARGET") {
        cmd.args(["--target", &target]);
    }
    let status = cmd.status().expect("failed to invoke `blood` compiler");
    assert!(status.success(), "blood staticlib build failed");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=browser_blood_core");
    println!("cargo:rerun-if-env-changed=BROWSER_BLOOD_CORE_LIB_DIR");
    println!("cargo:rerun-if-env-changed=BROWSER_BLOOD_CORE_SRC_DIR");
    println!("cargo:rerun-if-env-changed=BLOOD_BIN");
    println!("cargo:rerun-if-env-changed=BLOOD_TARGET");
    for file in ["package.blood", "src"] {
        println!("cargo:rerun-if-changed={}", core_dir.join(file).display());
    }
}
