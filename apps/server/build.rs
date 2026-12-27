use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=picker");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("Blueprints Picker.app/Contents");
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
    assert!(status.success(), "Could not compile Blueprints Picker");
    println!("cargo::rustc-env=BLUEPRINTS_PICKER={}", binary.display());
}
