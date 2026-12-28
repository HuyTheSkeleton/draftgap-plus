# DraftGap+ (Windows preview)

This standalone Rust/Slint preview is separate from the Tauri app. It supports manual drafts and read-only Windows League champion select (locked picks, bans and optional hover analysis). It defaults to medium risk and a 7,500 weekly game threshold. Windows x64 builds support signed updates with explicit consent; this preview has no production key yet.

## Optional one-match diagnostic (Windows)

Exit any existing native instance first (including the tray), then run `target\release\draftgap-native.exe --record-draft` from `native/` in PowerShell. A second launch only restores the first instance. Normal launches do not record. The flag adds no League requests and never changes League settings or draft actions.

Look in `%LOCALAPPDATA%\DraftGapPlus\diagnostics\draft-*.log`. Each run creates a new local file with elapsed seconds, connection phases, aggregate lock/ban/hover and displayed row counts, and flags for local lock, order changes, redistributed picks, manual view and automatic minimization. Redistribution is a hint, not proof of a trade. `app_minimized` reflects the app's auto-minimize flag, not an independent measurement of window visibility. The log excludes player and champion identifiers, credentials, raw sessions and screenshots. Recording ends on the first lobby or draft after an observed game, after two hours, or on exit. Logs stay local until deleted; remove the file after reviewing it.

## Windows desktop

Launching the native app again restores the existing window in your Windows session. Minimize sends it to the notification area; click the DG icon to restore it, or right-click for **Show DraftGap+** and **Exit**. If the tray icon cannot be created, minimize keeps the normal taskbar behavior. The window's **X** button exits the app rather than leaving it running.

On exit the app saves the normal window bounds and maximized state in `%LOCALAPPDATA%\DraftGapPlus\window.json`. Delete that file while the app is closed to reset the window placement.

Two optional switches in **Settings** are off by default:

- **Minimize in game** minimizes the window when a match starts. DraftGap+ restores it when League reconnects to the lobby or a new draft, but only if the app minimized it. Manually restoring it during the game cancels that automatic restore. Launching the app during a match leaves it visible.
- **Start with Windows** registers this executable for your Windows account at sign-in. It uses a separate `DraftGapPlusNative` entry, not the Tauri startup setting. Turn it off before moving or deleting a portable copy, then enable it from the new location if desired.

## Settings and favorites

**Unavailable in live select** uses the local League client's pickable champion list, including any free rotation or temporary access allowed by that queue. It applies only to live ally suggestions, after ranking and tier assignment. **Bottom** (default) puts unpickable champions after playable ones, even when starred. **In place** keeps their usual order. Both dim unavailable rows. **Hidden** removes them from the list. The preference is saved, but the list is discarded when select ends. If League returns no usable list, normal suggestions remain visible. Manual drafts and opponent suggestions are unaffected.

**Banned suggestions** controls where champions banned in live select appear. **Bottom** (default, matching the Tauri app) puts them after other rows and dims them, **In place** keeps their usual order and dims them, and **Hidden** removes them. Bans never affect scoring or tiers.

**Advanced winrates** (on by default, matching the Tauri app) shows the Champions, Matchups and Duos component winrates in the recommendation table. Turning it off shows the native pair highlights instead: each candidate's largest adjusted duo and opponent effect by absolute magnitude.

Star an ally recommendation or press **Ctrl+D** on a highlighted row to toggle a champion-role favorite. Use an empty manual draft to browse all eligible picks. Favorites only limits ally suggestions to starred champion-role combinations. Favorites first pins them above other ally picks while keeping their original tiers. Neither option changes opponent recommendations, draft scoring, bans, or filled-role exclusions. Minimum games means the weekly estimate from the last 30 days, not the current patch game count. Lower risk puts more weight on prior expectations. Ignoring base winrates leaves matchup and duo effects active for both sides.

**League client integration** can be turned off in Settings to stop all League discovery and session requests. While off, the header shows **Disabled** and the manual board stays usable. **Import favorites** appears in Settings when the League client reports favorite positions on its champion grid; it adds those champion-role pairs to your favorites.

Scoring, favorites, hover analysis, banned/unavailable placement, advanced winrates, League client integration, and stats site preferences save automatically to `%LOCALAPPDATA%\DraftGapPlus\settings.json`, separate from the dataset cache and the original Tauri preferences. If the file cannot be read, the app uses defaults without overwriting it. Move the damaged file aside and restart to save again.

The app downloads the public v5 patch and 30-day datasets from bucket.draftgap.com and portrait sheets and on-demand champion splash images from Riot Data Dragon. Art requests include the champion ID, not League credentials or summoner names. Files are cached in `%LOCALAPPDATA%\DraftGapPlus\native-v5`. Cached datasets are refreshed on launch after one hour, with fallback to saved copies if a refresh fails. League discovery checks for the client process every five seconds while offline, using PowerShell and CIM to connect. Session requests go only to the local client.

Live sync subscribes to champion-select session events over a read-only local WebSocket. After five quiet seconds in the lobby or two in champion select, it checks the current session over HTTPS. If the stream disconnects or misses a change, the app falls back to HTTPS polling (every second in the lobby, every 500 ms in select). It retries the subscription in the lobby after a 30-second cooldown.

When champion select has ended and `League of Legends.exe` is running, the worker drops the session connection and checks the Windows process list every five seconds instead. It resumes discovery when the game exits. This standby behavior is independent of the minimize switch; the manual board stays usable during play. When the game ends, its final locked picks replace the manual board, retaining card order and scoring roles (including local corrections). Hovers and previews are excluded. You can edit the picks, open Draft Analysis or reset the draft. A dodge leaves the previous board intact. This only works for matches observed by the running app; no draft history is saved to disk.

## Run from the repository root

Install stable Rust (MSVC toolchain) and Visual Studio Build Tools with Desktop development with C++ and a Windows SDK. Restart your terminal, then run:

```powershell
cargo test --manifest-path native/Cargo.toml --all-targets
cargo run --manifest-path native/Cargo.toml --release
```

The first build downloads dependencies from crates.io. Include the generated `native/Cargo.lock` in version control after the first successful build. The release executable is `native/target/release/draftgap-native.exe`. The native app has no Node, pnpm, Tauri or frontend build dependency; its fonts, tray icon and role assets are under `native/`.

## Role corrections and champion analysis

Each sidebar card shows the champion’s predicted role probabilities as small role icons with percentages. Click a role icon to move the champion to that role (swapping with any champion there). In live select this is a local correction only.

Hover a filled sidebar card and press **B** for the configured build site or **F** for the champion report. Click the card to open the same report. **R**, **Delete** or **Backspace** removes a manual pick. Shortcuts do not take over while typing in search.

Right-click a manual recommendation, click a live recommendation or press **Ctrl+Enter** to preview its champion report without changing the draft. For longer reports, **Key pairs** shows up to two positive and two negative interactions. Choose **Show all** or press **Space** for every matchup and duo. Click a champion to follow its report or a rate to compare adjusted and observed values. With the keyboard, use **↑/↓** to select a pair, **Enter** for rate details and **F** to follow the champion. **Esc** returns one level.

## Matchups, duos and scaling

With **Advanced winrates** on, the recommendation table shows the Champions, Matchups and Duos component winrates. With it off, the table shows each candidate’s largest adjusted duo and opponent effect by absolute magnitude. Click a column header to sort by that column; click again to reverse. Pair numbers are percentage points relative to neutral, not raw pair winrates. Green and red mark effects of at least one point; smaller effects stay muted. A dash means no observed pair. Hover a row for champion names, or use Preview for the full breakdown.

In Overview or Draft Analysis → Scaling, hover over one of five time windows to preview both teams’ role breakdowns. Click to keep a window selected, or focus the chart and use Left/Right, Home or End. Enter or Space keeps the hovered window. Overview and Scaling use the actual lineups.

Each pick’s fixed baseline is its adjusted 30-day rate in that role. The chart centers no change at 50%. Role effects show percentage points from neutral; team totals combine the underlying rating differences before converting back to a percentage. The two curves are **not** complementary win probabilities. Missing data leaves a gap for that team and time window; known role effects remain visible.

## Smoke test

Click Ally Mid, search for Ahri and click her row. Check that Mid and Ahri disappear from ally recommendations and both winrates update. Choose Opponent Mid and pick Zed. Compare rankings, remove picks with × and reset. Click a column header to sort the table; click again to reverse. When the ally team is full, the next pick switches to the opponent side automatically. With LoLTheory selected (the default), Ahri’s Build link should open `https://loltheory.gg/lol/champion/ahri/build-runes/middle`; with LoLalytics selected it opens `https://lolalytics.com/lol/ahri/build/?lane=middle`.

Open Draft Analysis to see the Overview page: draft verdict, insights, ally and opponent summary cards, total champion contribution tables, individual champions, matchups (head-to-head or all role pairs), duos and scaling. Overview and Scaling compare both teams. The red, blue and white bars show the current lineup's physical, magic and true damage shares. Preview a recommendation to include it in analysis only. The sidebars stay on the actual draft. Live changes refresh or dismiss stale reports. Pair impact is the adjusted winrate relative to 50% after accounting for individual strength, not the raw pair winrate.

Draft Analysis → Insights flags damage skew, solo matchups, bot synergy, difficult drafts and early-to-late scaling for the selected side. These are provisional while the teams are incomplete. Previewing a pick also updates the insights.

With League running, enter champion select. Other players’ eligible intents appear with a HOVER badge. Analyze hovers defaults to Off: only locks affect scoring. Toggle it on and check that hovered roles and champions leave the suggested pool and return when cleared. Your own hover is ignored so it does not block recommendations. When it is an ally’s turn, the next open ally role is selected automatically. Sidebar cards show role probabilities; click a role icon to pin the champion to that role locally. Verify live picks replace the manual view, bans follow the Banned suggestions setting, and no UI action sends a pick to League. Verify a dodge restores the previous board and a completed game returns to that game's locked picks.

Select an empty `PICK` card to filter by role. Click a locked champion or its role icon to inspect the pick and change its role locally. Hover a card to reveal Build and, in manual drafts only, × to remove. Grayscale artwork and a HOVER label distinguish tentative picks. Portraits stand in for missing splash art.

The header gear opens Settings. Use the three-dot menu to select the build site, open the FAQ, contact the author, visit LeagueOfItems or Donate, or view keyboard shortcuts (`F1`). `Esc` dismisses the menu. The update date refers to the current patch dataset, not the application.

Slint embeds Oswald and Open Sans from `native/assets/fonts/` at build time. Neither font needs to be installed on Windows. Include `native/FONT-LICENSE.txt` with distributed executables. The tray icon is embedded from `native/assets/icons/32x32.png`; see `native/assets/README.md` for provenance.

## Visual baseline (offline)

From `native/`, put v5 `current-patch.json` and `30-days.json` in `target/`. Optional `champion.json`, sprite sheets and `<champion id>.jpg` splash files go alongside them. Use the same assets for each comparison. No League connection is required.

```sh
DRAFTGAP_VISUAL_DIR=target/visual/review-01 cargo test --locked --offline --release --bin draftgap-native visual_baseline -- --ignored --nocapture
cargo test --locked --offline --release --bin draftgap-native search_refresh -- --ignored --nocapture
```

Use `sh` and a fresh `DRAFTGAP_VISUAL_DIR` for each run. The first test writes `<width>x<height>/*.png` at 1× scale and refuses to overwrite existing captures. Include scrolled sorts, base-off and post-game views, the 35+ minute breakdown and full champion report in the review. Compare empty, Mid search, Ahri, Ahri vs Zed, options, analysis, settings, full draft (Garen/Lee Sin/Ahri/Ashe/Thresh vs Darius/Vi/Zed/Jinx/Leona), synthetic live hover and unavailable states. Missing optional art is not a rendering regression.

Run each benchmark separately on an idle machine. Redraw times measure seven forced full software frames after warmup at 1220×790, excluding PNG encoding. Search measures seven batches of 120 model refreshes, not displayed frames. Neither measures desktop launch time, idle CPU, RAM or actual Windows DPI behavior.

## Windows x64 updates

Configured builds check in the background at startup at most once every six hours. **⋯ → Check for updates** bypasses the startup throttle. The check contacts GitHub, not League. No draft or settings data is sent. **Later** dismisses the offer. **Update and restart** downloads and verifies the package. Cancel during download to withdraw consent. Offers are hidden in observed champion select and games. Close League before updating: installation also requires a clear process snapshot, even with integration off. If deferred, check again after closing League.

Stable discovery uses `https://github.com/HuyTheSkeleton/draftgap-plus/releases/latest/download/native-windows-x86_64.json` (GitHub's published, non-prerelease Latest). Only newer stable MSI-compatible `X.Y.Z` versions qualify. The app constructs `releases/download/native-vX.Y.Z/DraftGapPlus-X.Y.Z-windows-x86_64.msi` on that repository. No URL is accepted in release metadata. HTTPS checks use a 16 KiB manifest limit and a 128 MiB MSI limit. Without a pinned key the app makes no update requests.

`src/updates.rs` authenticates metadata before offering and verifies the exact MSI before staging and again before handoff. A randomly named directory under `%LOCALAPPDATA%\DraftGapPlus` holds the temporary MSI. After normal UI/tray shutdown and settings flush, an embedded Windows PowerShell helper takes a read lock, checks the verified digest, waits for process exit, rechecks League and runs Windows Installer without forcing a reboot. Only exit 0 relaunches the installed app. If cancelled, reopen from Start; if a reboot is required, restart Windows first. On failure retry or repair with the previous trusted installer. The MSI transaction handles rollback. Do not uninstall first.

See [Windows MSI packaging and private upgrade rehearsal](packaging/README.md) for key provisioning and a two-build test. The packaging workflow does not publish releases.

The JSON manifest uses `channel` (`native-windows-x86_64`), `version` (SemVer), `sha256` and `signature` (both standard padded Base64). Sign the UTF-8 bytes of `draftgap-update-v1\n{channel}\n{version}\n{sha256}` with LF separators and no trailing newline. Only strictly newer versions qualify; build metadata does not affect precedence.

Keep the Tauri `latest.json` and signing workflow intact for installed clients. Before publishing a native release, verify signed packages, test upgrades and rollback, and validate the migration from a real Tauri installation.
