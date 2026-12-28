<h1 align="center">Bluecrafting</h1>

<p align="center">A building guide for Minecraft Java. Rebuild a structure by hand, one layer at a time.</p>

<img src="docs/images/hero.webp" alt="Tidewatch Keep in the 3D viewer, with copper roofs, a clock tower and red flags on blue drafting paper">

Found a castle you want to rebuild in survival? Open the world, draw a box around the castle and keep it as a blueprint. You get a 3D model to walk through layer by layer and a list of everything to gather.

[Run Bluecrafting on your Mac](#set-up-once). It reads worlds without changing them. After setup you can build offline. Nothing is uploaded.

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

The Mac app needs macOS 26 or newer and WebGPU. Have a save folder or ZIP from a [supported Java release](docs/specifications/world-import.md#supported-java-releases) and the matching client JAR from your own copy of the game.

### Run with Nix on Apple silicon

With [Nix](https://nix.dev/install-nix) and the [`nix-command` and `flakes` features](https://nix.dev/concepts/flakes.html) enabled, run the current code from GitHub.

```sh
nix run github:firilisinof/bluecrafting
```

The first run downloads the tools and builds from source. Allow several minutes. To keep the app in your own Applications folder, quit Bluecrafting and run the following once. This uses a separate Nix profile. If `~/Applications/Bluecrafting.app` already exists, skip the link step until you choose which installation to keep.

```sh
profile="$HOME/.local/state/bluecrafting/profile"
mkdir -p "$(dirname "$profile")" "$HOME/Applications"
nix profile add --profile "$profile" github:firilisinof/bluecrafting#bluecrafting
ln -s "$profile/Applications/Bluecrafting.app" "$HOME/Applications/"
```

Open **Bluecrafting** from `~/Applications` in Finder. See [updating or removing the app](docs/mac.md#update-or-remove-the-nix-app).

### Homebrew

The [local cask](docs/mac.md#test-homebrew-locally) is ready for package testing. Homebrew quarantines the app, and Gatekeeper rejects the unsigned build. Installing a prebuilt app for everyday use needs a **future signed and notarized release**. There is no public tap.

### Open your world

Click **Open a world**. The first 3D preview for each version asks for its client JAR to read textures, names and recipes. The app keeps builds and cached game resources in `~/Library/Application Support/Bluecrafting`. To [bring over an existing library](docs/guide.md#bring-your-previous-builds-to-the-mac-app), choose **File → Import Library…**.

The [user guide](docs/guide.md) covers every tool, [keyboard controls](docs/guide.md#keyboard-controls), saving and backups.

## Build from source

You can build and open the full Mac app without Nix. Install the Xcode command line tools (`xcode-select --install`) and Rust stable with Cargo and rustup. The Mac build also uses Python 3.9 or newer.

```sh
git clone https://github.com/firilisinof/bluecrafting.git
cd bluecrafting
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version '=0.2.131' --bin wasm-bindgen --locked
cargo fetch --locked
./scripts/build-mac.sh
open target/release/bundle/macos/Bluecrafting.app
```

### Browser development

Use a browser with WebGPU, such as Chrome. From the same checkout, run the following.

```sh
./run.sh
```

Open [http://127.0.0.1:4317](http://127.0.0.1:4317). The development server keeps its own library in `data/`. Set `BLUECRAFTING_DATA_DIR` to use another folder.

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

The app is written in Rust. Tauri opens the Mac window, Leptos draws the interface, wgpu draws the blocks and Axum with SQLite runs the local server. Start with the [project guide](docs/README.md) to work on it. See [Mac packaging](docs/mac.md) and the [verification guide](docs/verification.md) for tests.

## Credits

The screenshots show original builds in Tidewatch Bay, made for this guide. The lettering is [Barlow](https://github.com/jpt/barlow), under the [SIL Open Font License](apps/web/theme/OFL.txt). Parts of the block model code are adapted from [Deepslate](https://github.com/misode/deepslate), under its own [MIT license](crates/minecraft/DEEPSLATE-LICENSE).

## License

[MIT](LICENSE). The font and the Deepslate code keep the licenses above.
