# H3 — Windows x64 packaging

## Local dry run

Use Windows x64, stable Rust MSVC, Visual Studio C++ Build Tools with Windows SDK, Python 3.11+ (`python`), Windows PowerShell 5.1 with local scripts allowed, .NET 8 SDK and WiX CLI **5.0.2** (not WiX 3 candle/light). Use PowerShell 7 (`pwsh`) for optional Authenticode. No WiX extensions, Node, app signing credentials or external cabinet files are needed. Run from `native/` in a fresh PowerShell session, stopping at any error:

```powershell
dotnet tool install --global wix --version 5.0.2
$env:DOTNET_ROLL_FORWARD = 'Major'
wix --version
rustup target add x86_64-pc-windows-msvc
python -B -m unittest discover -s packaging
python packaging/package.py
cargo test --locked --all-targets
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --locked --release --target x86_64-pc-windows-msvc
Remove-Item Env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS
cargo build --locked --example sign_msi
python packaging/package.py --build
./target/debug/examples/sign_msi.exe dry-run target/installer/1.0.0-dev.1
```

Install the global tool once; ensure `%USERPROFILE%\.dotnet\tools` is on PATH. The versioned output directory must not exist before packaging. Move that directory aside before repeating a build, including after failures. Never modify the MSI after signing. The example uses the existing app verifier, not a second protocol. The manifest signature binds the exact final MSI through its SHA-256, not a separate `.sig` file. `SHA256SUMS.txt` is for manual comparisons. The test key is generated in memory and discarded; dry-run manifests are not production updates.

The explicit x64 target statically links the MSVC runtime. The app embeds its fonts and tray art. WiX embeds a shortcut/Apps icon from the same PNG, installs the EXE and font license only, and generates a fresh ProductCode per build. Keep the UpgradeCode and install path stable. MSI versions map `M.m.p-dev.N` to `M.m.(100*p+N)` and stable to `M.m.(100*p+99)`. Supported: M 1–255, m 0–255, p 0–654, N 1–98; no other suffixes. Thus `1.0.0-dev.1` → `1.0.1`, stable `1.0.0` → `1.0.99`. Equal-version rebuilds replace rather than duplicate the installation; older versions are blocked. Removal of the prior product occurs inside the rollback transaction.

## GitHub Actions

- Manual **Native Windows package → Run workflow** uses `native-dry-run`, no secrets or variables. GitHub requires the workflow on the default branch to enable dispatch. Choose the intended ref. Download the `native-windows-x86_64` artifact, not the source ZIP. Dispatch never creates a release, even on a tag.
- Before any real tag, restrict `native-v*` creation, modification and deletion with repository rules. Protect the `native-signing` environment with tag-only deployment rules and reviewer approval. Review the tagged workflow and signing code before approving. Set environment **secret** `NATIVE_ED25519_SEED` (standard padded Base64 of 32 random raw Ed25519 seed bytes, not a PEM file or expanded key) and environment **variable** `NATIVE_ED25519_PUBLIC_KEY` (standard padded Base64 of the corresponding 32 raw public bytes, independently provisioned). Use a dedicated native keypair, keep a secure offline backup and never reuse Tauri keys. The public key is embedded in the offline helper only; app integration is H4.
- Optional environment secrets `NATIVE_PFX_BASE64` (Base64 of a code-signing PFX including private key) and `NATIVE_PFX_PASSWORD` must be set together or both omitted. Tagged builds sign and timestamp the staged EXE before WiX, then the MSI before hashing. Invalid signatures or missing timestamps fail the build. Without both secrets, omit Authenticode entirely; Ed25519 is still required for tags.
- Only a pushed `native-vX.Y.Z` matching both stable Cargo versions may create a **draft**. The current dev version intentionally cannot. Only the draft job has `contents: write`; it downloads the verified assets and never checks out or rebuilds code. Do not publish or promote to Latest. No token secret is needed.

## Windows acceptance (not automated)

Use a clean Windows x64 VM and a normal account without developer tools. Follow [installation notes](INSTALL.md). Check one Start shortcut, icon, Apps entry, non-admin launch, fonts, drafting and tray exit. Confirm no other account receives the app. Save favorites and preferences. In a disposable checkout only, build a second private `-dev.2` package with matching lockfile and helper, without tagging. Upgrade, verify a single entry and preserved settings, then try the older MSI and confirm rejection. Test cancellation/failure with a VM snapshot and verify recovery. Disable startup, exit the tray and uninstall; confirm shortcut, program files and registration disappear but personal data and Tauri remain untouched.
