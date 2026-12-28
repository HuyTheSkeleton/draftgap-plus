# DraftGap+ (Unofficial Mod)

[![Native Windows checks](https://github.com/HuyTheSkeleton/draftgap-plus/actions/workflows/native-check.yml/badge.svg)](https://github.com/HuyTheSkeleton/draftgap-plus/actions/workflows/native-check.yml)
[![Windows x64](https://img.shields.io/badge/Windows-x64-0078D4?logo=windows&logoColor=white)](#prerequisites)
[![Rust](https://img.shields.io/badge/Rust-stable%20MSVC-orange?logo=rust&logoColor=white)](#building-from-source)
[![Native version](https://img.shields.io/badge/native-1.0.0--dev.1-blue)](#changelog)

![DraftGap+ icon](native/assets/icons/32x32.png)

**DraftGap+** is a modified version of the original **DraftGap** application. It retains all the powerful statistical tools of the original software while introducing new features to provide deeper insight during the drafting phase. The Windows desktop app is the standalone Rust/Slint **native app** in `native/`.

## ⚠️ Attribution & Disclaimer

This project is a personal fork and is **not** affiliated with the original DraftGap developers.

- **Original Project:** [DraftGap](https://github.com/vigovlugt/draftgap)
- **Original Creator:** vigovlugt

Full credit belongs to the original creator for the core architecture and logic. I have modified this version to suit my personal drafting preferences and am sharing it for educational purposes.

## 🖥️ DraftGap+ for Windows

The primary desktop app is the Rust/Slint build in `native/`. It is a standalone Windows executable with its own settings, window placement, tray icon, startup entry and update-key contract. It supports manual drafts and read-only League of Legends champion select (locked picks, bans and optional hover analysis), and does not need Node.js, pnpm, Tauri or frontend files to build or run.

The Tauri `v4.6.0` app (source at commit `bb7426c8`, preserved under `apps/frontend/` and `packages/core/`) remains as the read-only behavioral reference and fallback until native parity acceptance. The frozen scoring parity fixtures in `native/tests/reference.json` come from that pinned checkout. `native/tests/reference.cjs` is only a pinned-checkout regeneration script, not a runtime or build dependency.

## Performance

**Idle Private Bytes** measured 42.23 MB for Rust/Slint `1.0.0-dev.1` versus 736.46 MB for legacy Tauri `v4.6.0` on this PC.[^performance]

**CPU:** 12th Gen Intel(R) Core(TM) i5-12450H | **RAM:** 15.7 GiB | **OS:** Microsoft Windows 11 Home Single Language 10.0.26300

| Metric                                 | Tauri v4.6.0 | Slint native |
| :------------------------------------- | -----------: | -----------: |
| **Idle private bytes (MB)**            |   **736.46** |    **42.23** |
| Idle working set (MB)                  |       977.75 |        64.54 |
| Warm start (ms)                        |           49 |           39 |
| Cold start (ms)                        |  Not sampled |  Not sampled |
| MSI (MB)                               |         3.86 |         9.02 |
| Installed folder / binary payload (MB) |         8.52 |        26.45 |
| 120 search model refreshes             |          N/A |    10.6595ms |
| Average per refresh                    |          N/A |     88.829µs |

[^performance]: Startup and idle figures are medians of 3 warm runs. Warm start measures launch to a visible, responding main window, not data readiness. Cold starts require first launches after separate restarts. Idle memory was measured 10 s after window readiness. Tauri includes owned WebView2 descendants; Slint includes all descendants. Summed working sets may double-count shared pages. Search reports the median of 7 headless release batches. MB = 1,000,000 bytes. Native payload includes the EXE and font license, excluding Cargo artifacts.

## ✅ Prerequisites

- Windows 10/11 x64.
- [Stable Rust](https://rustup.rs/) with the MSVC toolchain.
- Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK.
- League of Legends is optional for manual drafts; it is only read (never controlled) for live champion-select sync.

Node.js, pnpm and Tauri are not required for the native app.

## 🔧 Building from source

From the repository root in PowerShell:

```powershell
cargo test --manifest-path native/Cargo.toml --locked --all-targets
cargo run --manifest-path native/Cargo.toml --locked --release
cargo build --manifest-path native/Cargo.toml --locked --release
```

The release executable is `native/target/release/draftgap-native.exe`. From `native/`, the standard Cargo commands are `cargo test --locked --all-targets` and `cargo build --locked --release`. Optional fixture and visual-baseline procedures are described in [`native/README.md`](native/README.md).

## 📥 Installation and migration

**Public download (unchanged for now):** the repository's **Releases** tab still hosts the existing Tauri `v4.6.0` `.msi` installer. A signed native installer, automatic updates and the public Latest switch are not published yet; until then, you can build and run the native app from source with the commands above.

### One-time manual migration from Tauri

The native app is a separate desktop app, **not a downgrade** from Tauri `v4.6.0` to `1.0.0`. It has its own installer identity, install path, settings file and startup entry (`DraftGapPlusNative`), separate from the Tauri app. Nothing is transferred automatically.

1. Exit Tauri completely, including its tray icon (right-click the tray icon → **Exit**), and confirm no DraftGap process remains.
2. If Tauri's **Start with Windows** is enabled, turn it off (or disable its startup entry) so only one DraftGap+ app starts at sign-in.
3. Install the Rust/Slint build and launch **DraftGap+** from Start. The older Tauri package is named **DraftGapPlus**. Verify the window, tray icon, settings and favorites.
4. Optionally uninstall Tauri from Windows Settings → Apps after the native app is verified.

Keep the previous Tauri installer and its user data available for rollback. Native preferences such as favorites start separate; a compatible automatic or explicit import is not promised and would be a separate, explicitly reviewed step.

## 🆕 What's New in DraftGap+?

### 1. Dynamic Smart Tiers

Most drafting tools use "static" tier lists (e.g., "Jinx is always S tier this patch"). DraftGap+ is different. **It calculates a custom tier list for every single lobby** based on your specific allies and enemies.

- **Live Calculation:** A champion might be "B Tier" generally, but if they perfectly counter the enemy team and fit your synergy, they will be promoted to **S Tier** instantly.
- **Relative Power:** The tiers aren't fixed. They are ranked relative to the best options available _right now_.
- **The "S+" Badge:** This is a special, rare tier programmed to only appear when a single champion is statistically "miles ahead" of every other option. It signals a "Game Changer" pick that you shouldn't ignore.

### 2. The "Delta" Column

In the original app, suggestions showed the _total_ resulting winrate. It was hard to see exactly how much value a specific champion added.

- **What it does:** Calculates the exact difference between your team's _current_ winrate and the _projected_ winrate with the selected champion.
- **Visual Indicators:**
  - **Positive Delta (+):** Shown in **green**.
  - **Negative Delta (-):** Shown in **red**.
- **Why it helps:** Instantly spot the difference between a "good pick" and a "winning pick" without doing mental math.

### 3. Hover Insight

When you hover over a suggested champion, the UI shows a tooltip with matchup breakdowns, synergy score, and delta components, letting you understand _why_ a recommendation was made without leaving the draft screen.

### 4. Draft Analysis

The native app's Draft Analysis provides quick, aggregated context for the current draft: champion matchups, duos, scaling and provisional insights for the selected side. The red, blue and white bars show physical, magic and true damage shares.

### 5. Draft Training Mode

DraftGap+ includes a focused training loop for practicing draft decisions directly inside the app: set up the scenario, choose your lane and pick order, then play keyboard-first rounds.

> Draft Training Mode is available in the Tauri `v4.6.0` fallback app, not in the native app.

## 🛡️ Core Features (Inherited from DraftGap)

DraftGap+ keeps all the excellent features that make the original tool great:

- **Unopinionated Suggestions:** Recommendations are based purely on statistics (meta, matchups, and duos), not subjective opinions.
- **Live Sync:** Integrates directly with the League of Legends client to automatically detect your lobby, roles, and bans. The native app reads League data only and never sends picks or actions to the client.
- **Matchup Analysis:** Suggests champions based on how well they perform against the specific enemies you are facing.
- **Ally Synergy:** Accounts for how well a champion pairs with your existing teammates.

The native Windows app also includes a notification-area tray icon, optional auto-minimize during games, Start with Windows registration, League client integration toggle, favorite import, build-site links (LoLTheory default) and a local one-match diagnostic mode described in [`native/README.md`](native/README.md).

## ⌨️ Keyboard shortcuts (native)

- `Ctrl+,` / `F10` — Settings / options menu
- `Ctrl+F` / `Ctrl+K` — Search champions
- `Ctrl+1–5` / `Ctrl+0` — Top through Support / All roles
- `←` `→` or `H` `L` — Switch ally / opponent outside search
- `↑` `↓` or `K` `J` — Highlight a recommendation
- `Enter` — Highlight first, then pick or preview live
- `Ctrl+Enter` — Preview (or right-click a row)
- `B` / `F` on a card — Build / champion report
- `R` / `Delete` / `Backspace` — Remove hovered manual pick
- `Ctrl+D` — Toggle highlighted favorite
- `Ctrl+Shift+R` — Reset manual draft
- `F1` — Keyboard shortcuts panel
- `Esc` — Clear search or go back

## 💬 Support and links

- **FAQ** — in-app three-dot menu.
- **Contact** — [vigovlugt+draftgap@gmail.com](mailto:vigovlugt+draftgap@gmail.com)
- **LeagueOfItems** — [leagueofitems.com](https://leagueofitems.com)
- **Donate** — [buymeacoffee.com/vigovlugt](https://www.buymeacoffee.com/vigovlugt)
- **Original DraftGap** — [github.com/vigovlugt/draftgap](https://github.com/vigovlugt/draftgap)
- **Native details, settings, diagnostics and visual baselines** — [`native/README.md`](native/README.md)
- **Native asset attribution** — [`native/assets/README.md`](native/assets/README.md) and [`native/FONT-LICENSE.txt`](native/FONT-LICENSE.txt)

## 📁 Repository layout

- `native/` — primary Rust/Slint Windows desktop app (Cargo project, assets, tests).
- `apps/native/` — historical native notes and validation records.
- `apps/frontend/` and `packages/core/` — the Tauri `v4.6.0` / `bb7426c8` behavior reference and shared TypeScript scoring, preserved read-only until parity acceptance.
- `apps/dataset/` — Riot/Lolalytics dataset generator for `current-patch` and `30-days`.

## 📜 Changelog

Native uses its own version line starting at `v1.0.0-dev.1` → `v1.0.0`. Tauri remains at `v4.6.0`; the entries below are historical.

- **v4.6.0** – 2026-12-27
  - The Windows app now checks for updates automatically at startup.
  - **Upgrading from an earlier version?** Install v4.6.0 manually using the `.msi` installer. Future updates will be available in the app.
- **v4.5.0** – 2026-12-27
  - Reuse cached patch and 30-day statistics while checking for updates in the background.
  - Remember Analyze Hovers and desktop window size, position, and maximized state.
  - Keep the current selection, filters, and view when locking or unlocking a role.
  - Show public patch numbers and exclude League Classic entries from newly generated datasets.
- **v4.3.0** – 2026-06-03
  - Added personal champion analysis insights to the champion analysis modal and the Analysis tab, making draft-derived, player-specific insights available in both locations
- **v4.2.0** – 2026-05-10
  - fixed account switching so the app refreshes the current summoner when the League client changes accounts, preventing self-hover from being treated as an external hover
  - improved random training pick order by excluding pick 1 from random mode
  - added a keyboard-first training loop: `Enter` continues the round from search, `Tab` cycles ranked insight rows, and the active insight stays visible
  - fixed no focus effect on hover in post-training mode
  - stopping training now clears both ally and opponent teams so returning to normal draft mode starts on a clean board

- **v4.1.1** – 2026-04-19
  - training feedback now pauses on the picked champion, shows ranked best options after the pick, keeps the feedback toast visible until the next round

- **v4.0.1** – 2026-03-31
  - added a full draft training mode workflow integrated into Settings (lane selection, pick order, start/stop)
  - training now auto-generates realistic drafts with one open player slot and role-appropriate champion pools
  - locked role filtering to the selected training lane and hid recommendation hints during training (alphabetical list, hidden tiers, hidden hover insights)
  - added instant correct/wrong pick feedback, persisted training stats, average placement tracking, and a reset results action
  - training feedback now pauses on the picked champion, shows ranked best options after the pick, keeps the feedback toast visible until the next round, clears search, scrolls to the top, and reveals hover insight during review

- **v3.2.0** – 2026-03-25
  - replaced text-based champion names with direct image icons in the hover insights tooltip for a cleaner visual experience
  - integrated champion icons into the Analysis tab's solo matchup insights to improve visual clarity

---

_DraftGap+ isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing League of Legends. League of Legends and Riot Games are trademarks or registered trademarks of Riot Games, Inc. League of Legends © Riot Games, Inc._
