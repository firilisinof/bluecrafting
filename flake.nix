{
  description = "Bluecrafting for macOS";
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      system = "aarch64-darwin";
      workspace = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace;
      crates = (builtins.fromTOML (builtins.readFile ./Cargo.lock)).package;
      bindgenVersion = (builtins.head (builtins.filter (p: p.name == "wasm-bindgen") crates)).version;
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      inherit (pkgs) lib;
      rust = pkgs.rust-bin.stable."1.99.0".minimal.override {
        extensions = [
          "clippy"
          "rustfmt"
        ];
        targets = [ "wasm32-unknown-unknown" ];
      };

      # the CLI and the library in Cargo.lock must match exactly
      cli = pkgs.rustPlatform.buildRustPackage rec {
        pname = "wasm-bindgen-cli";
        version = bindgenVersion;
        src = pkgs.fetchCrate {
          inherit pname version;
          unpack = false;
          hash = "sha256-zG32fGa39amgGU8VaPrpK590xuQF4toSwINhbU8Tpvw=";
        };
        cargoHash = "sha256-Loul5MW8UXz7aZ9CMRUAqIhjeqxedHDc4tMFcZFhZME=";
        buildNoDefaultFeatures = true;
        cargoBuildFlags = [
          "--bin"
          "wasm-bindgen"
        ];
        # upstream tests need the full wasm-bindgen checkout
        doCheck = false;
      };
      vendor = pkgs.rustPlatform.importCargoLock { lockFile = ./Cargo.lock; };
      cargoHome = pkgs.writeTextDir "config.toml" ''
        [source.crates-io]
        replace-with = "locked"
        [source.locked]
        directory = "${vendor}"
      '';
      tools = [
        rust
        cli
        pkgs.python3
      ];
      sdk = [
        pkgs.apple-sdk_27
        (pkgs.darwinMinVersionHook "26.0")
      ];
      env = {
        CARGO_HOME = cargoHome;
        # source locations in panic messages must not keep the crate sources installed
        RUSTFLAGS = "--remap-path-prefix=${vendor}=vendor";
        # the Darwin toolchain adds libiconv even when the binary uses no symbols from it
        NIX_LDFLAGS = "-dead_strip_dylibs";
      };
      app = pkgs.stdenv.mkDerivation {
        pname = "bluecrafting";
        inherit (workspace.package) version;
        src = lib.fileset.toSource {
          root = ./.;
          fileset = lib.fileset.unions [
            ./Cargo.toml
            ./Cargo.lock
            ./LICENSE
            ./apps
            ./crates
            ./scripts/build-mac.sh
            ./scripts/build-web.sh
            ./scripts/bundle_mac.py
            ./scripts/notices.py
            ./tests/test_bundle.py
          ];
        };
        nativeBuildInputs = tools;
        buildInputs = sdk;
        inherit env;
        allowedReferences = [ "out" ];
        buildPhase = ''
          runHook preBuild
          export CARGO_BUILD_JOBS="$NIX_BUILD_CORES"
          ./scripts/build-mac.sh --check
          runHook postBuild
        '';
        installPhase = ''
          runHook preInstall
          mkdir -p "$out/Applications" "$out/bin"
          cp -R target/release/bundle/macos/Bluecrafting.app "$out/Applications/"
          # Tauri locates Resources from the executable path, which must be inside the app
          printf '#!/bin/sh\nexec "%s/Applications/Bluecrafting.app/Contents/MacOS/bluecrafting" "$@"\n' \
            "$out" > "$out/bin/bluecrafting"
          chmod +x "$out/bin/bluecrafting"
          runHook postInstall
        '';
        dontStrip = true;
        dontPatchShebangs = true;
        meta = {
          description = "Create offline building guides from Minecraft Java saves";
          license = lib.licenses.mit;
          platforms = [ system ];
          mainProgram = "bluecrafting";
        };
      };
    in
    {
      packages.${system} = {
        default = app;
        bluecrafting = app;
      };
      apps.${system}.default = {
        type = "app";
        program = "${app}/bin/bluecrafting";
        meta.description = app.meta.description;
      };
      checks.${system}.bluecrafting = app;
      devShells.${system}.default = pkgs.mkShell {
        packages = tools;
        buildInputs = sdk;
        inherit env;
      };
    };
}
