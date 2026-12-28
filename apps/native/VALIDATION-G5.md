# G5 — Draft Analysis review, 2026-12-28

**Owner review pending. Migration remains on hold.** No change to version, defaults, CI, release path or Tauri. No scoring references regenerated. See [F8](VALIDATION-F8.md) for prior measurements and remaining migration checks.

## Evidence for review

Local artifacts under `native/target/visual/` are not shipped. `f-run-15` is the pre-G baseline, `f-run-17` is the G1–G3 baseline, `f-run-21` is the final set. Compare the same filenames and sizes. The harness now refuses to replace PNGs.

| State | Before | After |
| --- | --- | --- |
| Compact Overview | [Pre-G](../../native/target/visual/f-run-15/980x635/analysis-overview-full.png) | [Current](../../native/target/visual/f-run-21/980x635/analysis-overview-full.png) |
| Preview scaling | [G1–G3](../../native/target/visual/f-run-17/1220x790/analysis-scaling.png) | [Current](../../native/target/visual/f-run-21/1220x790/analysis-scaling.png) |
| 35+ minute full draft | No prior detail | [Compact](../../native/target/visual/f-run-21/980x635/analysis-scaling-full-35-plus.png) · [Normal](../../native/target/visual/f-run-21/1220x790/analysis-scaling-full-35-plus.png) |
| Sorted contributions | No prior scrolled fixture | [Stacked](../../native/target/visual/f-run-21/980x635/analysis-contributions-sorted.png) · [Paired](../../native/target/visual/f-run-21/1920x1080/analysis-contributions-sorted.png) |
| Investigation | [Old report](../../native/target/visual/f-run-15/1220x790/champion-dialog.png) | [Preview](../../native/target/visual/f-run-21/1220x790/champion-dialog.png) · [Full report](../../native/target/visual/f-run-21/980x635/champion-dialog-full.png) · [Sorted matchups](../../native/target/visual/f-run-21/980x635/analysis-matchups-sorted.png) |

- 36 states × 6 sizes = 216 software-rendered PNGs at 1×. Reviewed compact 980×635 and normal 1220×790 first, then 1280×720, 1366×768, 1920×1080 and 2560×1440. Compared matching files byte-for-byte and visually spot-checked representative states, not every pixel by eye. Compared with run 15, 102/150 common files are identical. Compared with run 17, 132/150 are identical; changes limited to the two Overviews and Scaling. Final vs run 20: restored non-hover Thresh art in the two synthetic post-game states only.
- At minimum size, both Overview metric rows and all ten full-draft scaling effects fit in their respective first screens. Initial review found detached line ends and a redundant scaling footer; corrected stroke fitting and consolidated the baseline explanation. Full 35+ indices: Ally 48.60%, Opponent 52.20%, not complementary odds. The underlying team estimate remains 45.89% / 54.11%.
- Confirmed canonical Overview from either side, auto-entry, focused view return, Ahri/Zed 51.17% / 48.83%, empty and one-sided drafts, disabled base, preview, no data/art, independent sorting/reset, card jumps, Head 2 Head vs All, report links and Escape. Checked mouse selection, hover preview with Enter, arrows and Home/End. Verified frozen totals reconstructed from unrounded role ratings and gaps affecting only incomplete buckets. Synthetic select → game → lobby promoted final locks; removing Zed returned him to suggestions. No real client session used.
- Windows separately: 1920×1080 primary, 120 HWND DPI (125%), 1525×988 client. Isolated LOCALAPPDATA, cached data, League integration disabled. Posted picks and resets, opened Overview and Scaling and selected 35+; exit 0. [Windows capture](../../native/target/visual/g-audit-19/scaling.png). The sidebar percentage in this shot is still animating. Optional splash files missing for Garen, Lee Sin, Ashe, Darius, Vi, Jinx and Leona; 173 portraits available.

## Validation and performance

Rust 1.101.0, locked offline, single-threaded test execution. Debug 76 passed / 10 ignored. Release 85 passed including both frozen parity tests, plus `tests::draft_screen` in `f-screen-21` (86 total). Release build under `native/target/phase2`, rustfmt and `git diff --check` passed. See `native/README.md` for fresh-directory capture instructions.

Release run 20, no concurrent build, same production code as run 21. Full software redraws at 1220×790: median of seven settled frames per state, excluding PNG encoding. Times in ms; comparison is historical, not a controlled A/B.

| Measurement | F7 | G5 |
| --- | ---: | ---: |
| Fixture read, parse, first model | 174.07 | 311.85 |
| 120 search model updates | 13.64 | 13.53 |
| Empty / matchup / full draft redraw | 2.53 / 2.83 / 2.32 | 3.86 / 4.08 / 3.39 |
| Winrate dialog redraw | 6.65 | 9.09 |
| Full Overview / full scaling / full champion report redraw | — | 5.74 / 4.97 / 7.42 |
| Sorted contributions / matchups redraw | — | 5.72 / 4.40 |
| Overview sort model update (median of seven 30-sort batches) | — | 0.217 |
| Windows posted first pick → first changed portrait pixel | 27.60 | 43.30 |

Windows samples: 60.81, 42.56, 60.71, 43.30, 39.66 ms including PrintWindow sampling, not settled animation. First visible window took 5385 ms in one unfocused launch vs prior 69–71 ms. Search was comparable; launch, first model, redraw and sampled pick costs warrant a controlled repeat on the same idle machine before any performance sign-off. No agreed thresholds. No conclusion about causality from these timings.

## Decision still needed

Review the compact and normal evidence with the owner. Remaining gaps: actual League sync, dodge and exit lifecycle, other physical DPIs/monitor transitions, complete splash coverage and controlled performance follow-up. The earlier missing-reference waiver does not approve this UX or migration.
