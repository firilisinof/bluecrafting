#[cfg(target_arch = "wasm32")]
mod gpu;
#[cfg(target_arch = "wasm32")]
mod map;
#[cfg(target_arch = "wasm32")]
pub use map::MapGpu;
#[cfg(target_arch = "wasm32")]
pub use wgpu::util::is_browser_webgpu_supported;

mod map_view;
pub use map_view::{MapView, Tile, parse_location};

mod camera;
mod mesh;
pub use blueprint::{Models, Template};
pub use camera::Camera;
pub use mesh::{Batch, Cut, Grid, Instance, Lower, MAX_FACES};

#[cfg(target_arch = "wasm32")]
mod scene;
#[cfg(target_arch = "wasm32")]
pub use scene::{Hit, PickMap, SceneGpu, Theme};
