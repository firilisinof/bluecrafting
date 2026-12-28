# Mac packaging

[Setup](../README.md#set-up-once) / [Nix checks](verification.md#nix-on-apple-silicon) / [M12 results](milestones/12-mac-app.md)

The Tauri app needs macOS 26 or newer and WebGPU. It keeps builds and cached game resources in `~/Library/Application Support/Bluecrafting`. Quit the app before replacing it. An upgrade or ordinary uninstall leaves that folder alone. See [importing an older library](guide.md#bring-your-previous-builds-to-the-mac-app).

## Choose a build

- **Nix** builds the Mac app from the locked source on Apple silicon. The first build takes several minutes and fetches the tools. The local build on the test Mac had no quarantine attribute.
- **Homebrew** installs a prebuilt app. This avoids compiling Rust and Wasm on each player's Mac and matches [Homebrew's guidance for native apps](https://docs.brew.sh/Adding-Software-to-Homebrew). Each archive serves one architecture. Homebrew applies quarantine even to a local ZIP. On the test Mac, Gatekeeper rejected the unsigned bundle. Use Nix or a local source build to play until there is a signed, notarized release.

## Update or remove the Nix app

Quit Bluecrafting first. After [installing the Nix profile](../README.md#run-with-nix-on-apple-silicon), update from the same GitHub source with the following command. The Finder link follows the active version.

```sh
nix profile upgrade --profile "$HOME/.local/state/bluecrafting/profile" bluecrafting
```

To uninstall, remove the link if it points to this profile, then remove the package. Nix may keep old generations for rollback.

```sh
profile="$HOME/.local/state/bluecrafting/profile"
app="$HOME/Applications/Bluecrafting.app"
if [ "$(readlink "$app")" = "$profile/Applications/Bluecrafting.app" ]; then
    unlink "$app"
fi
nix profile remove --profile "$profile" bluecrafting
```

## Build and check the archive

From a checkout with the [build tools](../README.md#build-from-source), Clippy and Python 3.9 or later, run the following. Substitute the current version if it has changed.

```sh
./scripts/package-mac.sh
(cd target/release && shasum -a 256 -c Bluecrafting-v1.1.0-macOS.zip.sha256)
open target/release/bundle/macos/Bluecrafting.app
```

The [build](../scripts/build-mac.sh) uses the Cargo lockfile offline. It runs Clippy, the window test and the bundle checks. The [packer](../scripts/package_mac.py) writes a ZIP with `Bluecrafting.app` at its root and a separate checksum next to the ZIP. It accepts just the expected files and omits machine metadata. The [archive tests](../tests/test_package.py) also check the cask inputs and cleanup.

To read the licenses offline, choose **Show Package Contents** in Finder and open `Contents/Resources/Licenses`. The [notices](../scripts/notices.py) in `Third-Party.txt` identify the Rust version and exact source revision. The adjacent `COPYRIGHT-library.html` comes from that toolchain and lists the standard library’s copyright holders and dependencies.

## Test Homebrew locally

Use Homebrew 7 and Python 3.9 or newer. Use only a ZIP and sidecar from a build you trust. A checksum next to a file detects changes, but cannot establish who built it.

```sh
python3 scripts/brew_local.py install target/release/Bluecrafting-v1.1.0-macOS.zip
brew list --cask --versions bluecrafting
syspolicy_check distribution "$HOME/Applications/Bluecrafting.app" --verbose
```

The policy check is expected to **fail** for this local archive. Leave quarantine enabled. For an upgrade, install the older archive first, then run the following with a newer version.

```sh
python3 scripts/brew_local.py upgrade target/release/Bluecrafting-v1.1.0-macOS.zip
brew uninstall --cask bluecrafting
```

The [helper](../scripts/brew_local.py) checks the ZIP and sidecar, fills the [cask template](../packaging/homebrew/bluecrafting.rb.in) with the local file URL, version, architecture and SHA-256, and asks Homebrew to check the digest again. It targets `~/Applications`. Homebrew can fetch its package index during setup.

Homebrew 7 requires a cask name. The helper links a temporary folder at `Library/Taps/firilisinof/homebrew-bluecrafting-local` inside the Homebrew repository for the command. It refuses to overwrite a tap. It removes its link on exit and revokes [cask trust](https://docs.brew.sh/Tap-Trust) added by this command. No tap repository is needed. Use the helper again for upgrades since the cask is available only during that command.

## Future distribution by the owner

These steps need an Apple Developer ID Application certificate and notarization credentials. The local scripts never sign, submit or publish anything. Follow Apple's [distribution signing](https://developer.apple.com/documentation/xcode/creating-distribution-signed-code-for-the-mac) and [notarization workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow). Keep certificates, passwords and API keys out of Git.

1. Start with a checked build. Set `IDENTITY` to the Developer ID Application identity in your keychain. Use a fresh staging directory. The current bundle has one native executable. If you add nested code later, sign it from the inside out before signing the app.

   ```sh
   stage=$(mktemp -d)
   app="$stage/Bluecrafting.app"
   ditto target/release/bundle/macos/Bluecrafting.app "$app"
   codesign --force --options runtime --timestamp --sign "${IDENTITY:?Set IDENTITY first}" "$app"
   codesign --verify --deep --strict --verbose=2 "$app"
   ditto -c -k --keepParent "$app" "$stage/submission.zip"
   ```

2. Save credentials in the keychain once using the interactive prompt. Submit the archive, wait for **Accepted** and inspect the log using the returned submission ID. Stop if any checks fail.

   ```sh
   xcrun notarytool store-credentials bluecrafting-notary
   xcrun notarytool submit "$stage/submission.zip" --keychain-profile bluecrafting-notary --wait
   xcrun notarytool log "${SUBMISSION_ID:?Set SUBMISSION_ID first}" --keychain-profile bluecrafting-notary
   ```

3. Staple the ticket to the app, verify it, then create a fresh ZIP. The local packer deliberately rejects extra files such as signatures. Use `ditto` for this signed archive. Calculate the digest **after** stapling and repacking.

   ```sh
   xcrun stapler staple "$app"
   xcrun stapler validate "$app"
   codesign --verify --deep --strict --verbose=2 "$app"
   syspolicy_check distribution "$app" --verbose
   version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
   archive="Bluecrafting-v$version-macOS.zip"
   ditto -c -k --keepParent "$app" "$stage/$archive"
   (cd "$stage" && shasum -a 256 "$archive" > "$archive.sha256")
   ```

4. Test a quarantined download on a clean Mac, including an offline launch. Verify the checksum, [Gatekeeper](https://support.apple.com/en-us/102445), library migration and the [four walkthroughs](verification.md#approved-workflows). For a public cask, fill in the [template](../packaging/homebrew/bluecrafting.rb.in) with the final HTTPS release URL, matching digest, version and architecture. Check the [Cask Cookbook](https://docs.brew.sh/Cask-Cookbook). A public release and tap each need a separate decision.
