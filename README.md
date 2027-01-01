<div align="center">

<img src="native/assets/icons/32x32.png" alt="OxideDraft icon" width="32" height="32">

# OxideDraft

**A native Rust rewrite of [DraftGap](https://github.com/vigovlugt/draftgap) (by Vigo Vlugt) for League of Legends.**

Built with Rust and Slint for Windows — live champion recommendations, draft analysis, and read-only League client sync without browser-engine overhead.

[![Release](https://img.shields.io/github/v/release/HuyTheSkeleton/oxidedraft)](https://github.com/HuyTheSkeleton/oxidedraft/releases/latest)
[![Windows CI](https://github.com/HuyTheSkeleton/oxidedraft/actions/workflows/native-check.yml/badge.svg)](https://github.com/HuyTheSkeleton/oxidedraft/actions/workflows/native-check.yml)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64-0078D6)](https://github.com/HuyTheSkeleton/oxidedraft/releases/latest)
[![Stack](https://img.shields.io/badge/built%20with-Rust%20%2B%20Slint-dea584)](native/Cargo.toml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

[Download (Windows MSI)](https://github.com/HuyTheSkeleton/oxidedraft/releases/latest) · [Report an Issue](https://github.com/HuyTheSkeleton/oxidedraft/issues) · [Original DraftGap](https://github.com/vigovlugt/draftgap)

</div>

---

OxideDraft is an independent open-source fork of [DraftGap](https://github.com/vigovlugt/draftgap) by **Vigo Vlugt** ([MIT License](LICENSE)), rewritten as a standalone native Windows app in **Rust** and **Slint**. Not affiliated with the original developers.

## Features

- **Smart Tiers & Winrate Delta** — Live lobby rankings (`S+` standout picks) with estimated team win-chance impact (`+` / `-`).
- **Hover Insights** — Instant matchup and synergy breakdowns for any hovered champion.
- **Draft Analysis** — Team matchups, duos, scaling curves, and physical/magic/true damage split.
- **Read-Only League Sync** — Tracks lobbies, picks, and bans automatically without controlling the client.
- **Favorites, Builds & Tray** — Star champions, open builds in one click, and auto-minimize to the Windows tray in game.

## Installation & Updates

1. Download the **Windows 64-bit MSI** from [GitHub Releases](https://github.com/HuyTheSkeleton/oxidedraft/releases/latest) (the only official release channel).
2. Run the MSI as your Windows user and launch **OxideDraft** from Start.
3. Updates are signed and verified before install. Use the **⋯** menu to check for updates anytime.

> **Read-only & local:** League integration connects only to your local client and never sends picks, bans, or client actions. No credentials, summoner names, or draft data are sent externally.

## Performance

Rewriting the app from Tauri/WebView to native **Rust + Slint** reduced idle memory by **~17×** (**42.23 MB** vs. **736.46 MB**), improved warm startup (**39 ms** vs. **49 ms**), and made search refreshes sub-millisecond (**88.8 µs** average).

<details>
<summary>Full benchmark details (1.0.0-dev.1 vs. Tauri v4.6.0)</summary>

**Hardware:** 12th Gen Intel(R) Core(TM) i5-12450H · 15.7 GiB RAM · Windows 11 Home Single Language 10.0.26300

| Metric                                 | Tauri v4.6.0 | Slint native (Rust) |
| :------------------------------------- | -----------: | ------------------: |
| **Idle private bytes (MB)**            |   **736.46** |           **42.23** |
| Idle working set (MB)                  |       977.75 |               64.54 |
| Warm start (ms)                        |           49 |                  39 |
| MSI (MB)                               |         3.86 |                9.02 |
| Installed folder / binary payload (MB) |         8.52 |               26.45 |
| 120 search model refreshes             |          N/A |          10.6595 ms |
| Average per refresh                    |          N/A |           88.829 µs |

</details>

## Keyboard Shortcuts

<details>
<summary>View all shortcuts (or press F1 in app)</summary>

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+F` / `Ctrl+K` | Search champions |
| `Ctrl+1`–`5` / `Ctrl+0` | Top through Support / All roles |
| `←` `→` or `H` `L` | Switch ally / opponent outside search |
| `↑` `↓` or `K` `J` | Highlight a recommendation |
| `Enter` | Highlight first, then pick or preview live |
| `Ctrl+Enter` | Preview (or right-click a row) |
| `B` / `F` | Build / champion report on a hovered card |
| `R` / `Delete` / `Backspace` | Remove hovered manual pick |
| `Ctrl+D` | Toggle highlighted favorite |
| `Ctrl+Shift+R` | Reset manual draft |
| `Ctrl+,` / `F10` | Settings / options menu |
| `F1` | Keyboard shortcuts panel |
| `Esc` | Clear search or go back |

</details>

## Building from Source

<details>
<summary>Repository layout and build instructions (Windows 10/11)</summary>

Follow [the Rust setup instructions](native/README.md#run-from-the-repository-root), then build from the repository root:

```powershell
cargo build --manifest-path native/Cargo.toml --locked --release
```

| Path | Description |
| :--- | :--- |
| `native/` | Standalone Rust/Slint Windows app, assets, tests, and MSI packaging |
| `packages/core/` | Shared TypeScript models and scoring logic |
| `apps/dataset/` | Tools that generate champion statistics |

</details>

<details>
<summary>Legacy Changelog (v4.x)</summary>

These releases cover the older app, not the new Windows version.

- **v4.6.0** – 2026-12-27
  - The Windows app now checks for updates automatically at startup.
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

</details>

## Credits & License

- [Original DraftGap](https://github.com/vigovlugt/draftgap) by **Vigo Vlugt** ([MIT License](LICENSE))
- Licensed under the [MIT License](LICENSE)

---

<sub>*OxideDraft isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing League of Legends. League of Legends and Riot Games are trademarks or registered trademarks of Riot Games, Inc. League of Legends © Riot Games, Inc.*</sub>
