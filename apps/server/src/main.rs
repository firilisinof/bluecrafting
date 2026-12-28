use std::{env, path::PathBuf, process::ExitCode};

use bluecrafting_server::Server;
use serde_json::json;

#[tokio::main]
async fn main() -> ExitCode {
    if let Err(error) = run().await {
        eprintln!(
            "{}",
            json!({"event": "startup_failed", "error": format!("{error:#}")})
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

async fn run() -> anyhow::Result<()> {
    let dir =
        env::var_os("BLUECRAFTING_DATA_DIR").map_or_else(|| PathBuf::from("data"), PathBuf::from);
    let server = Server::development(
        &dir,
        std::path::Path::new("target/web"),
        env::var_os("BLUECRAFTING_WORLD").map(PathBuf::from),
        env::var_os("BLUECRAFTING_JAR").map(PathBuf::from),
    )
    .await?;
    println!(
        "Bluecrafting {}\nOpen {}",
        env!("CARGO_PKG_VERSION"),
        server.origin()
    );
    server.serve().await
}
