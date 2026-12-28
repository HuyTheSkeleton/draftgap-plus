# DraftGap+ — Windows x64

Install only from a trusted source. Compare `Get-FileHash .\<installer>.msi -Algorithm SHA256` with the MSI line in `SHA256SUMS.txt`. A checksum alone does not establish publisher identity. Without an Authenticode certificate Windows may show an unknown publisher. CI dry runs use disposable keys and are for testing only.

1. Exit DraftGap+ completely, including the tray. If migrating from Tauri, disable its startup option first. Keep its installer and settings for fallback.
2. Run the MSI as your normal Windows user. Launch **DraftGap+** from Start, not the older **DraftGapPlus** (Tauri) app. The executable lives under `%LOCALAPPDATA%\Programs\DraftGapPlusNative`.
3. Check preferences and favorites; the native installation is independent and does not migrate Tauri data. Enable native startup only if wanted. Remove Tauri separately only after verifying native.
4. For a manual upgrade, exit the tray and run the newer MSI. Older MSIs are blocked. On failure, check that the previous installation still launches; repair with its original MSI if necessary. Do not bypass downgrade checks.
5. To uninstall, turn off native startup, exit the tray and remove **DraftGap+** in Windows Settings → Apps. The installer does not remove personal settings.
