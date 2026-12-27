#[cfg(target_arch = "wasm32")]
mod gpu;
#[cfg(target_arch = "wasm32")]
mod map;
#[cfg(target_arch = "wasm32")]
pub use map::MapGpu;

mod map_view;
pub use map_view::{MapView, Tile, parse_location};

mod camera;
mod mesh;
pub use camera::Camera;
pub use mesh::{Batch, Grid, Instance, MAX_FACES, Models, Template};

#[cfg(target_arch = "wasm32")]
mod scene;
#[cfg(target_arch = "wasm32")]
pub use scene::SceneGpu;
