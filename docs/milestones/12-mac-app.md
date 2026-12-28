# M12 Mac app

**Status** Planned

**Depends on** [M11](11-interface.md)

[Roadmap](../roadmap.md) · [D21](../decisions/README.md#d21-ship-a-mac-app) · [D01](../decisions/README.md#d01-run-entirely-on-the-players-mac) · [Architecture](../architecture.md)

## Objective

Install the app with Homebrew or Nix and open it like any other Mac app, without a terminal or a Rust toolchain.

## Tasks

- [ ] **M12.1** Test the riskiest part first. Tauri draws pages with the system web view, while 1.0 was only measured in Chrome. Show the academy in a small Tauri window and check WebGPU, picking, frame rate, layer changes and memory against the [1.0 measurements](archive/08-performance.md#measurements-after-review). Record the oldest macOS version that works. If the web view falls short, compare the alternatives inside Tauri before going on.
- [ ] **M12.2** Build the Tauri app around the existing client and server. Keep the server on loopback only and use a free port. Use the native file dialogs. Keep the library in the user's Application Support folder and offer to import an existing `data/` folder without changing it. Ask before closing with unsaved edits.
- [ ] **M12.3** Add a Nix flake with a package, an app for `nix run` and a development shell that pins Rust and `wasm-bindgen`. Build from the lockfile and run the checks with `nix flake check`.
- [ ] **M12.4** Prepare the Homebrew install and a release build with checksums. Compare a prebuilt app with a build from source. Record how macOS treats an unsigned download.
- [ ] **M12.5** Install each way on a clean user account or machine, then upgrade and uninstall. Update the main README so that installing comes before building from source.

## Decisions for the product owner

Ask before doing any of these, because they are public, cost money or need an account.

- Publish a GitHub release or create a Homebrew tap repository
- Sign and notarize the app, which needs a paid Apple Developer account

## Acceptance criteria

A new user can install with one Homebrew command or one Nix command, open the app and reach a 3D preview without building anything by hand. The app works offline after setup, accepts no connections from other devices and keeps the library across an upgrade. `./run.sh` still works for development.

## Verification

1. Run the [app checks](../verification.md#approved-workflows) in the packaged app, not only in Chrome.
2. Block outbound connections and repeat the walkthroughs.
3. Record the size, startup time and memory of the installed app.

## Evidence

None yet.
