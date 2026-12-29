# Native scoring baseline — Tauri v4.6.0

From `native/`, run `cargo test --locked --test scoring_parity` for the self-contained 15-champion subset. No Node, downloads or League client required. `cargo test --locked --test scoring_parity -- --include-ignored` also checks the full roster against `target/current-patch.json` and `target/30-days.json`. The exact files are identified by SHA-256 in `reference.json`; other patches are not interchangeable.

`reference.json` contains two input slices (`patch`, `days`) and two sets of expected cases (`small`, `full`). Teams are in top, jungle, middle, bottom, support order. Rows are `[championKey, role, tier, metrics]` in reference order. Metrics are probabilities `[overall, champions, matchups, duos]`. Scaling is the five ally time buckets, omitted from comparison for an empty team. Cases include both sides of the full draft, all five risk levels, base winrates disabled and a lower games cutoff. This tests scoring, not view filters, role prediction or UI rounding.

## Optional: regenerate the reference against the pinned `v4.6.0` / `bb7426c8` checkout

`tests/reference.cjs` is a pinned-checkout regeneration script, **not** a runtime or build dependency of the native app. It requires Node, the pnpm workspace dependencies, and the unchanged `v4.6.0` frontend and core at `bb7426c8`. Normal native builds and tests do not run or import it, and need no Node, pnpm, Tauri or frontend files. Only run it when deliberately regenerating the reference against that pinned checkout.

In a separate checkout of `bb7426c8`, run `pnpm install --frozen-lockfile` at its root. Create `native/tests/` and `native/target/` there, copy this checkout’s `reference.cjs` and `reference.json` into that `tests/` directory, and supply the exact inputs above in `target/`. Run `node tests/reference.cjs` from the pinned checkout’s `native/` with no existing `target/reference.json`. The script runs TypeScript analysis, suggestions, scaling and the frontend's private tier implementation; it creates **only** a candidate `target/reference.json` and refuses to overwrite it. Compare using `git --no-pager diff --no-index --ignore-space-at-eol tests/reference.json target/reference.json`. Never derive expectations from Rust or replace them to resolve a mismatch.

## Visual comparison

The local Milestone A captures live under `target/visual/milestone-a/` (ignored; archive before cleaning). Use `slint-settled/1220x790/` and `tauri/` for the matched reference. The Tauri v4.6.0 source still labels itself v4.5.0. The offline Tauri host and Slint software renderer do not test live League or Windows DPI behavior.

For a new Slint run, set `DRAFTGAP_VISUAL_DIR` to a fresh directory and run `cargo test --locked --release --bin draftgap-native visual_baseline -- --ignored --test-threads=1`. Use the same local portrait atlas and splash files (Ahri, Zed, Thresh). The test advances a virtual clock so the sidebar count-up settles before capture. Never point it at a preserved baseline.
