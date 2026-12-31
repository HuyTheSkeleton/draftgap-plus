# OxideDraft architecture

## Windows application

`native/` is a standalone Rust/Slint application for Windows x64. `src/main.rs` owns board state and callbacks; `src/ui.rs` renders views. `src/league.rs` observes League champion select without writing to the client. Credentials and live sessions must not be persisted. Manual drafting works without a running client.

`src/data.rs` loads datasets and artwork. `src/draft.rs` calculates recommendations, matchup and ally synergy effects, tiers and scaling. Recalculate after picks, excluding taken champions and filled roles. Assign tiers before filtering by bans, search or favorites. Preserve full precision until display. `src/settings.rs` stores user preferences.

From `native/`, use stable Rust MSVC and the Windows SDK:

```powershell
cargo test --locked --all-targets
cargo build --locked --release
cargo run --locked --release
```

## Packaging and updates

The [Windows packaging workflow](.github/workflows/native-package.yml) builds a per-user MSI. Manual runs use disposable signing keys and upload test artifacts only. A protected `native-vX.Y.Z` tag matching Cargo metadata can create a draft. The app verifies the signed `native-windows-x86_64.json` manifest, version and MSI digest before installation with user consent. See [packaging](native/packaging/README.md).

## Dataset workspace

`apps/dataset/` aggregates Riot and Lolalytics data for the current patch and 30-day windows. It imports models and statistics from `packages/core/`. These TypeScript packages are independent of the desktop build and version line.

Use pnpm 9.2.0 at the root: `pnpm install --frozen-lockfile` and `pnpm typecheck`. Running the dataset generator writes data and is not a validation step.
