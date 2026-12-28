use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=picker");
    if env::var_os("CARGO_FEATURE_DEVELOPMENT_PICKER").is_none()
        || env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos")
    {
        return;
    }
    let dir =
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("Bluecrafting Picker.app/Contents");
    fs::create_dir_all(dir.join("MacOS")).unwrap();
    fs::copy("picker/Info.plist", dir.join("Info.plist")).unwrap();
    let binary = dir.join("MacOS/Picker");
    let status = Command::new("xcrun")
        .args([
            "clang",
            "-fobjc-arc",
            "-framework",
            "AppKit",
            "-framework",
            "UniformTypeIdentifiers",
            "picker/main.m",
            "-o",
        ])
        .arg(&binary)
        .status()
        .expect("Install the Xcode command line tools to build the file picker");
    assert!(status.success(), "Could not compile Bluecrafting Picker");
    println!("cargo::rustc-env=BLUECRAFTING_PICKER={}", binary.display());
}
