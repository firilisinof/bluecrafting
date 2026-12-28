// selection tools share the same world coordinates in native Rust and the browser
#[cfg(not(target_arch = "wasm32"))]
mod terrain;
#[cfg(not(target_arch = "wasm32"))]
pub use terrain::{detect, suggest_heights};

pub mod history;
pub mod polygon;
pub mod tools;
