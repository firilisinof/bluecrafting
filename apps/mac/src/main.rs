#[cfg(target_os = "macos")]
mod dialogs;
#[cfg(target_os = "macos")]
mod window;

#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    if let Err(error) = window::run() {
        eprintln!(
            "{}",
            serde_json::json!({"event": "startup_failed", "error": format!("{error:#}")})
        );
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    eprintln!("The Mac app requires macOS. For browser development, use ./run.sh.");
    std::process::ExitCode::FAILURE
}
