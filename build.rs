// Embeds assets/icon.ico in the Windows exe, so File Explorer and the taskbar show it.
use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() != "windows" {
        return;
    }

    if env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default() == "gnu" {
        embed_with_windres();
    } else {
        // MSVC: rc.exe handles paths with spaces, so the usual crate works.
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.compile().expect("could not embed the app icon");
    }
}

/// GNU toolchain: run windres ourselves. The crate passes the project folder
/// as an include path, and windres cannot handle spaces in that path.
fn embed_with_windres() {
    let manifest = env::var("CARGO_MANIFEST_DIR").unwrap();
    let icon = format!("{}/assets/icon.ico", manifest.replace('\\', "/"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc = out_dir.join("icon.rc");
    let obj = out_dir.join("icon.o");
    fs::write(&rc, format!("1 ICON \"{icon}\"\n")).expect("could not write icon.rc");

    let windres = env::var("WINDRES").unwrap_or_else(|_| "windres".to_string());
    let mut cmd = Command::new(windres);
    if env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default() == "x86_64" {
        cmd.args(["--target", "pe-x86-64"]);
    }
    let status = cmd
        .arg(&rc)
        .arg(&obj)
        .status()
        .expect("could not run windres (is MinGW's bin folder on PATH?)");
    assert!(status.success(), "windres failed to compile the app icon");

    println!("cargo:rustc-link-arg-bins={}", obj.display());
}
