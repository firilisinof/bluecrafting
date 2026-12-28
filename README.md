<h1 align="center">Bluecrafting</h1>

<p align="center">A building guide for Minecraft Java. Rebuild a structure by hand, one layer at a time.</p>

<img src="docs/images/hero.webp" alt="A gothic academy on a cliff, shown in 3D over blue drafting paper">

Found a castle you want to rebuild in survival? Open the world, draw a box around the castle and keep it as a blueprint. You get a 3D model to walk through layer by layer and a list of everything to gather.

It runs on your Mac and opens in your browser. Worlds are opened read-only and nothing is uploaded.

## Outline a build on the map

Open a save folder or ZIP and drag across the building. Use a polygon when a rectangle takes in too much.

<img src="docs/images/map.webp" alt="World map seen from above with the academy selected and the area around it darkened">

## Leave the hill behind

The app suggests which blocks are building and which are ground. The ground it wants to drop is hatched in red. Fix what it got wrong with the wand, brush and box. Undo works on every edit.

<img src="docs/images/terrain.webp" alt="The academy in the editor with the excluded ground around it hatched in red">

## Build it one layer at a time

The current layer keeps its original blocks and sits on a grid. Everything below it fades to blue.

<img src="docs/images/layers.webp" alt="Layer 100 of 250 in full color, with the lower layers of the academy in transparent blue">

## Know what to gather

Count the blocks in this layer or in the whole build. Switch to raw resources to see the cobblestone, sand and coal behind them.

<img src="docs/images/materials.webp" alt="Layer 11 of a small round tower beside a list of its blocks and their counts">

## Come back to it later

Saved builds open without the original world.

<img src="docs/images/library.webp" alt="Library with three saved builds, an academy, a round tower and a swamp lodge">

## Set up once

You need:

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

The [user guide](docs/guide.md) covers every tool, saving and backups.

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

The pictures show [Raya Lucaria Academy](https://www.planetminecraft.com/project/raya-lucaria-academy-inspired-build/), a world built by Ryuunin. The lettering is [Barlow](https://github.com/jpt/barlow), under the [SIL Open Font License](apps/web/theme/OFL.txt). Parts of the block model code are adapted from [Deepslate](https://github.com/misode/deepslate), under its own [MIT license](crates/minecraft/DEEPSLATE-LICENSE).

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft. This repository contains no game files.

## License

[MIT](LICENSE). The font and the Deepslate code keep the licenses above.
