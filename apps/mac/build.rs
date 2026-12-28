#[cfg(target_os = "macos")]
fn main() {
    println!("cargo:rerun-if-changed=src/dialogs.m");
    for object in cc::Build::new()
        .file("src/dialogs.m")
        .flag("-fobjc-arc")
        .flag("-fblocks")
        .compile_intermediates()
    {
        println!("cargo:rustc-link-arg={}", object.display());
    }
    println!("cargo:rustc-link-lib=framework=AppKit");
    println!("cargo:rustc-link-lib=framework=WebKit");
    println!("cargo:rustc-link-lib=framework=UniformTypeIdentifiers");
    tauri_build::build();
}

#[cfg(not(target_os = "macos"))]
fn main() {}
