# DraftGap+ Native (Windows preview)

This standalone Rust/Slint preview is separate from the Tauri app. It supports manual drafts and read-only Windows League champion select (locked picks and bans, no hovers). It uses the default medium risk and 7,500 weekly game threshold. Preferences and application updates are not yet implemented.

The app downloads the public v5 patch and 30-day datasets from bucket.draftgap.com and portrait sheets from Riot Data Dragon. Files are cached in `%LOCALAPPDATA%\DraftGapPlus\native-v5`. Cached datasets are refreshed on launch after one hour, with fallback to saved copies if a refresh fails. League discovery uses Windows PowerShell and CIM; session requests go only to the local client.

## Run from the repository root

Install stable Rust (MSVC toolchain) and Visual Studio Build Tools with Desktop development with C++ and a Windows SDK. Restart your terminal, then run:

```powershell
cargo test --manifest-path native/Cargo.toml --all-targets
cargo run --manifest-path native/Cargo.toml --release
```

The first build downloads dependencies from crates.io. Include the generated `native/Cargo.lock` in version control after the first successful build. The release executable is `native/target/release/draftgap-native.exe`.

## Smoke test

Click Ally Mid, search for Ahri and click her row. Check that Mid and Ahri disappear from ally recommendations and both winrates update. Choose Opponent Mid and pick Zed. Compare rankings, remove picks with × and reset. With LoLalytics selected, Ahri’s Build link should open `https://lolalytics.com/lol/ahri/build/?lane=middle`.

Open Draft Analysis to compare champions, duos and matchups from either team's perspective. The red, blue and white bars show the current lineup's physical, magic and true damage shares. Preview a recommendation to include it in analysis only. The sidebars stay on the actual draft. Live draft changes clear previews. Pair impact is the adjusted winrate relative to 50% after accounting for individual strength, not the raw pair winrate. Pair game counts average the two reported directions.

With League running, enter champion select. Verify live picks replace the manual view, bans are hidden from suggestions, and no UI action sends a pick to League. Leaving select should restore the manual board.

## Release boundary

`src/updates.rs` only compares versions in proposed native metadata. It is not connected to a network endpoint. Keep the Tauri `latest.json` and signing workflow intact for installed clients. Before publishing a native release, implement verified signed packages, test upgrades and rollback, and validate the migration from a real Tauri installation.
