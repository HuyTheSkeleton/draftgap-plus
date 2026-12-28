# DraftGap+

![DraftGap+ icon](native/assets/icons/32x32.png)

DraftGap+ helps you choose a champion in League of Legends. As picks and bans come in, see who fits your team and who counters the enemy lineup.

Based on the original [DraftGap](https://github.com/vigovlugt/draftgap) by vigovlugt.<br>
DraftGap+ is an unofficial personal fork, not affiliated with the original developers.

## Features

- **Dynamic Smart Tiers** — Rankings change with each lobby and pick. Look for the rare S+ badge on standout picks.
- **Winrate Delta** — A green `+` or red `-` shows how much a pick could raise or lower your team’s estimated win chance.
- **Hover Insights** — Hover over a champion to see matchups and synergies with the champions already picked.
- **Draft Analysis** — Compare team matchups, strong duos, scaling, and each team’s mix of physical, magic, and true damage.
- **Live League Client Sync** — DraftGap+ reads your lobby, picks, and bans. It never controls the client or locks in a pick for you.
- **Favorites and builds** — Save your favorite champions and open builds in one click. You can also use the Windows tray icon and turn on auto-minimize for games.

## Fast & Lightweight

In our test, the new Windows app used **about 1/17 as much RAM at idle** (42.23 MB vs. 736.46 MB), opened faster (39 ms vs. 49 ms), and made champion search feel instant.

<details>
<summary>Full benchmark details</summary>

Windows preview `1.0.0-dev.1` vs. the older `v4.6.0` app.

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

**Methodology:** Startup and idle figures are medians of 3 warm runs. Warm start measures launch to a visible, responding main window, not data readiness. Cold starts require first launches after separate restarts. Idle memory was measured 10 s after window readiness. Tauri includes owned WebView2 descendants; Slint includes all descendants. Summed working sets may double-count shared pages. Search reports the median of 7 headless release batches. MB = 1,000,000 bytes. Native payload includes the EXE and font license, excluding Cargo artifacts.

</details>

## Download & Upgrading

[**Download the Windows installer from GitHub Releases**](https://github.com/HuyTheSkeleton/draftgap-plus/releases). The installer available now is the older **v4.6.0**. We’re finalizing the new lightweight **v1.0.0** installer.

**Once v1.0.0 is available**, here’s how to switch:

1. Exit the old **DraftGapPlus** from the Windows system tray.
2. Turn off **Start with Windows** for the old app by disabling **DraftGapPlus** in Windows **Settings → Apps → Startup**.
3. Install the new **DraftGap+**. Your settings and favorites start fresh.
4. Optional: Uninstall the old **DraftGapPlus** under **Settings → Apps**.

<details>
<summary>Keyboard shortcuts</summary>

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

</details>

## Links & Credits

- [Original DraftGap](https://github.com/vigovlugt/draftgap)
- [LeagueOfItems](https://leagueofitems.com)
- [Donate to the original creator](https://www.buymeacoffee.com/vigovlugt)
- [Contact](mailto:vigovlugt+draftgap@gmail.com)

<details>
<summary>For Developers</summary>

On Windows 10/11, follow [the Rust setup instructions](native/README.md#run-from-the-repository-root), then build from the repository root:

```powershell
cargo build --manifest-path native/Cargo.toml --locked --release
```

- `native/` — New Windows app, assets, and tests.
- `apps/frontend/` and `packages/core/` — Older app and shared scoring logic.
- `apps/dataset/` — Tools that generate champion statistics.

</details>

<details>
<summary>Changelog</summary>

These releases cover the older app, not the new Windows version.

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

</details>

## Riot Games Legal Disclaimer

_DraftGap+ isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing League of Legends. League of Legends and Riot Games are trademarks or registered trademarks of Riot Games, Inc. League of Legends © Riot Games, Inc._
