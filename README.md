<h1 align="center">Bluecrafting</h1>

<p align="center">A building guide for Minecraft Java. Rebuild a structure by hand, one layer at a time.</p>

<img src="docs/images/hero.webp" alt="Tidewatch Keep in the 3D viewer, with copper roofs, a clock tower and red flags on blue drafting paper">

Found a castle you want to rebuild in survival? Open the world, draw a box around the castle and keep it as a blueprint. You get a 3D model to walk through layer by layer and a list of everything to gather.

It runs on your Mac and opens in your browser. Worlds are opened read-only and nothing is uploaded.

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft. This repository contains no game files.

## Outline a build on the map

Open a save folder or ZIP and drag across the building. Bluecrafting suggests heights from the foundations to the roof. Adjust either height or use a polygon when a rectangle takes in too much.

<img src="docs/images/map.webp" alt="Tidewatch Keep outlined on the map, with a suggested bottom of 60 and top of 151">

## Leave the hill behind

The app suggests which blocks are building and which are ground. The ground it wants to drop is hatched in red. Fix what it got wrong with the wand, brush and box. Undo works on every edit.

<img src="docs/images/terrain.webp" alt="The editor shows red hatching on the excluded ground around the walls of the keep">

## Build it one layer at a time

The current layer keeps its original blocks and sits on a grid. Everything below it fades to blue.

<img src="docs/images/layers.webp" alt="Layer 30 of 87 shows the castle walls and round towers on the grid, with the lower layers in blue">

## Know what to gather

Count the blocks in this layer or in the whole build. Switch to raw resources to see the cobblestone, sand and coal behind them.

<img src="docs/images/materials.webp" alt="Layer 13 of Northlight Beacon uses six types of blocks, including 34 red concrete and four ochre froglights">

## Come back to it later

Saved builds open without the original world.

<img src="docs/images/library.webp" alt="Saved guides for a castle, a lighthouse, a windmill, a ship, a fountain and a bridge">

## Set up once

Before you start, check that you have the following.

- macOS with the Xcode command line tools (`xcode-select --install`)
- Rust stable with Cargo and rustup
- a browser with WebGPU, such as Chrome
- a world saved in a [supported Java release](docs/specifications/world-import.md#supported-java-releases)
- the matching client JAR from your own copy of the game, for textures, names and recipes

```sh
git clone https://github.com/firilisinof/bluecrafting.git
cd bluecrafting
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version '=0.2.131' --bin wasm-bindgen --locked
cargo fetch --locked
```

## Run locally

```sh
./run.sh
```

The first build can take several minutes. Then open [http://127.0.0.1:4317](http://127.0.0.1:4317) and click **Open a world**. The app asks for the exact client JAR the first time you preview a build from each Java release. After setup it works offline.

Your library lives in `data/`. Set `BLUECRAFTING_DATA_DIR` to keep it somewhere else.

The [user guide](docs/guide.md) covers every tool, [keyboard controls](docs/guide.md#keyboard-controls), saving and backups.

## Limits

- The 1.0 release reads Java 1.21. This checkout supports [all 19 stable Java releases from 1.21 through 26.4.1](docs/specifications/world-import.md#supported-java-releases). Each passed [real save and client checks](docs/milestones/09-minecraft-versions.md#final-review).
- Terrain detection is a suggestion. Check foundations, steps and cliffs before you save.
- Some items have no single recipe, so raw resource totals can be incomplete. The app marks them when that happens.

## Verify

```sh
cargo fmt --all -- --check
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown -p bluecrafting-web -p renderer -- -D warnings
```

The app is written in Rust. Leptos draws the interface, wgpu draws the blocks and Axum with SQLite runs the local server. Start with the [project guide](docs/README.md) to work on it. The [verification guide](docs/verification.md) covers the browser tests.

## Credits

The screenshots show original builds in Tidewatch Bay, made for this guide. The lettering is [Barlow](https://github.com/jpt/barlow), under the [SIL Open Font License](apps/web/theme/OFL.txt). Parts of the block model code are adapted from [Deepslate](https://github.com/misode/deepslate), under its own [MIT license](crates/minecraft/DEEPSLATE-LICENSE).

## License

[MIT](LICENSE). The font and the Deepslate code keep the licenses above.
