# Native review checkpoint — 2026-12-28 · dde81aa

**Ready for personal evaluation, not accepted for cutover.** No application changes. F4 skipped at the user's request. Tauri remains the reference. Run `native/target/phase2/release/draftgap-native.exe`; maximize if Pick 5 is cut off.

## F3 — existing images only

Read `native/tests/README.md`, frozen inputs, Milestone A `tauri/states.js` and the native `visual_baseline` setup. Reference bb7426c8bc553b36344c73fbda706a7ee63125e5 (UI says v4.5.0). Same visible patch 26.24, offline, default-looking filters, draft IDs and dimensions; screenshots alone can't establish every hidden preference. Checked dimensions, unique images and filename sets; thumbnail-reviewed all 150, not fine text at every size. Examined five pairs at original resolution. Counts by primary disposition: **5 reviewed pairs, 0 unchanged visual matches, 5 native design differences, 0 confirmed score/state mismatches, 145 blocked**. All five agree on team scores. Design differences still require owner approval, especially the absent language control across all five and the change in insight units. These counts do not include the Windows defect below.

Paths below relative to `native/target/visual/`; all pairs 1220×790. Both UIs preserve the sidebars and center layout. Native adds Reset, changes typography and selection treatment, and displays its own version. Tauri's translation icon has no direct native counterpart in these images.

| Tauri | Native | Findings |
|---|---|---|
| `milestone-a/tauri/01-empty.png` | `f-run-12/1220x790/empty.png` | 50/50, first ally selected, Sion S 54.47, visible order agrees. Native adds count and Tier heading; Winrate fits instead of clipping behind scrollbars. |
| `milestone-a/tauri/02-mid.png` | `f-run-12/1220x790/matchup.png` | Ahri/Zed third positions locked, mid unavailable, 51.17/48.83. First eight recommendations, tiers and readable metrics agree; native adds damage labels and preview controls. Tauri cuts off exact rightmost values. |
| `milestone-a/tauri/03-full.png` | `f-run-12/1220x790/full.png` | Same ten locks and roles, 45.89/54.11. Native uses portrait fallbacks, zero count and analysis prompt instead of No Results. Ally text remains visible. |
| `milestone-a/tauri/04-full-analysis.png` | `f-run-12/1220x790/analysis-overview-full.png` | Verdict, 82% physical and all eight summary values agree. Native uses category tabs, compact summaries and an extra difficulty card. Top 47.35% and bot 47.4% appear as −2.65 and −2.63 pp vs neutral; consistent at displayed precision, not identical wording. |
| `milestone-a/tauri/05-mid-analysis.png` | `f-run-12/1220x790/analysis-overview.png` | Same 88% physical, 72% magic and eight summary values. Native stacks the overviews, exposing totals and deltas clipped in Tauri. |

Inventory: 25 each at 980×635, 1220×790, 1280×720, 1366×768, 1920×1080 and 2560×1440. In addition to the five native names above: `ahri`, `analysis`, `analysis-insights`, `analysis-lanes`, `analysis-opponent-duos`, `analysis-preview`, `analysis-scaling`, `champion-dialog`, `filters`, `hover`, `hover-pairs`, `league-favorites-imported`, `league-favorites-offer`, `live`, `options`, `search`, `selection`, `settings`, `unavailable`, `winrate-dialog`. No grossly missing panels seen in contact sheets. Need those 20 reference states at 1220×790 plus all 25 at each other size, matching draft, filters, settings, art and preview/hover context where supported. Mark native-only features explicitly rather than substituting older native images. Contact sheets: `f-audit-13/<size>.png`.

## F5–F6 — real Windows release process, automated input

**High priority: initial placement can hide Pick 5 and lower settings.** One monitor, 1920×1080 work area, HWND DPI 120 (125%). With no saved `window.json`, three launches gave 1525×988 client and outer bounds (128,128,1671,1163), (192,192,1735,1227), (256,256,1799,1291). Bottom exceeded work area by 83/147/211 physical pixels. Evidence `f-audit-13/fresh0.png` through `fresh2.png`; offscreen parts can appear white in PrintWindow. Recommend fit/center on first launch and validate restored bounds against current monitor work area in `native/src/desktop.rs`. Retest at multiple scales and after monitor removal. No system scaling changes made.

Isolated LOCALAPPDATA, local fixtures, integration disabled. Launch, minimize, restore, foreground focus, normal exit (code 0), resize, maximize and relaunch exercised. Favorites First toggled via settings, serialized and visibly on after relaunch (`restart.png`). Restored manually resized window at (20,20,1265,870); 1227×803 client showed all five slots and contained the options menu (`compact.png`). First pick Sion replaced by Fizz at 58.16 S; after five picks list switched to opponents (`picked.png`, `menu.png`). Automated clicks are not manual usability sign-off. Initial probe targeted a zero-size helper and was terminated after close timeout; corrected to select visible main client. Disregard DPI-virtualized preliminary crops. No second monitor, other physical scales or League/game transitions tested.

## F7 — measurements, not thresholds

Core i5-12450H, Rust 1.101.0 release, cached patch 16.24.1 and 30-days, 173 portraits. Both SHA-256 values matched `native/tests/reference.json`. Fresh placement runs: 71/69/69 ms to visible main HWND (not data-ready); fixture parse/read/first model 174.07 ms separately. Median 120-search batch 13.64 ms (0.114 ms per model refresh). Five posted first-row picks to first changed portrait sample via PrintWindow: 27.60/27.99/26.97/27.80/27.31 ms, median 27.60 ms including sampling, not isolated scorer or settled animations. 1220×790 software full redraw medians 1.71–6.65 ms over 25 states (empty 2.53, matchup 2.83, full 2.32, winrate dialog 6.65). No agreed limits found; no performance sign-off.

## F8 — regression and decision

Locked offline debug 66 passed / 9 ignored. Release 74 passed including both frozen Tauri scoring cases, plus isolated `tests::draft_screen` in `f-screen-13` = 75 passed. Release build, rustfmt check main/ui and git diff check passed. Later regression output `f-run-13` matched `f-run-12` byte-for-byte for all 150 PNGs; this is not additional Tauri coverage. Optional missing splash art expected for seven champions. No historical capture or expected score replaced.

**Decision pending:** fix or explicitly accept placement risk first; review visual differences and missing references, additional DPI/monitor and performance criteria, then real League sync and lifecycle before replacement. No automatic cutover.
