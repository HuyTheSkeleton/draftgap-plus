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
./target/debug/examples/sign_msi.exe dry-run target/installer/1.0.0
```

Install the global tool once; ensure `%USERPROFILE%\.dotnet\tools` is on PATH. The versioned output directory must not exist before packaging. Move that directory aside before repeating a build, including after failures. Never modify the MSI after signing. The example uses the existing app verifier, not a second protocol. The manifest signature binds the exact final MSI through its SHA-256, not a separate `.sig` file. `SHA256SUMS.txt` is for manual comparisons. The test key is generated in memory and discarded; dry-run manifests are not production updates.

The explicit x64 target statically links the MSVC runtime. The app embeds its fonts and tray art. WiX embeds a shortcut/Apps icon from the same PNG, installs the EXE and font license only, and generates a fresh ProductCode per build. Keep the UpgradeCode and install path stable. MSI versions map `M.m.p-dev.N` to `M.m.(100*p+N)` and stable to `M.m.(100*p+99)`. Supported: M 1–255, m 0–255, p 0–654, N 1–98; no other suffixes. Thus `1.0.0-dev.1` → `1.0.1`, stable `1.0.0` → `1.0.99`. Equal-version rebuilds replace rather than duplicate the installation; older versions are blocked. Removal of the prior product occurs inside the rollback transaction.

## GitHub Actions

- Manual **Native Windows package → Run workflow** uses `native-dry-run`, no secrets or variables. GitHub requires the workflow on the default branch to enable dispatch. Choose the intended ref. Download the `native-windows-x86_64` artifact, not the source ZIP. Dispatch never creates a release, even on a tag.
- Before any real tag, restrict `native-v*` creation, modification and deletion with repository rules. Protect the `native-signing` environment with tag-only deployment rules and reviewer approval. Review the tagged workflow and signing code before approving. Set environment **secret** `NATIVE_ED25519_SEED` (standard padded Base64 of 32 random raw Ed25519 seed bytes, not a PEM file or expanded key) and environment **variable** `NATIVE_ED25519_PUBLIC_KEY` (standard padded Base64 of the corresponding 32 raw public bytes, independently provisioned). Use a dedicated native keypair, keep a secure offline backup and never reuse Tauri keys. Paste the same **public** value into `NATIVE_PUBLIC_KEY` in `src/updates.rs`. Stable signing rejects a mismatch between the app and helper pins. The application never reads a runtime key override.
- Optional environment secrets `NATIVE_PFX_BASE64` (Base64 of a code-signing PFX including private key) and `NATIVE_PFX_PASSWORD` must be set together or both omitted. Tagged builds sign and timestamp the staged EXE before WiX, then the MSI before hashing. Invalid signatures or missing timestamps fail the build. Without both secrets, omit Authenticode entirely; Ed25519 is still required for tags.
- Only a pushed `native-vX.Y.Z` matching both stable Cargo versions may create a **draft**. Only the draft job has `contents: write`; it downloads the verified assets and never checks out or rebuilds code. It also downloads the original Tauri `v4.6.0` `latest.json` and checks its pinned SHA-256 before attaching it alongside `native-windows-x86_64.json`. A missing or changed legacy feed blocks draft creation. Do not publish or promote to Latest. No token secret is needed.

## Native signing and private upgrade rehearsal

Only for **initial provisioning**, never to replace an existing release key, use a private, unrecorded PowerShell terminal with Node 20 and run once (prints the secret; do not paste output in chat, source, logs or CI):

```powershell
node -e "const k=require('node:crypto').generateKeyPairSync('ed25519').privateKey.export({format:'jwk'});for(const [n,v] of Object.entries({NATIVE_ED25519_SEED:k.d,NATIVE_ED25519_PUBLIC_KEY:k.x}))console.log(n+'='+Buffer.from(v,'base64url').toString('base64'))"
```

Back up the seed securely and set the `native-signing` secret and variable as described above. Embed only the public value. No production key is needed for rehearsal.

### Two local builds, no tag or upload

1. Use a disposable Windows x64 VM/account with the local dry-run prerequisites and Node 20. Take a snapshot. Copy `native/` from H4 commit `0286dbf` (`1.0.0-dev.1`, no production pin) to a fresh folder **outside the repo**, omitting `target/`. Work only in that copy. From its root in a fresh PowerShell session, create an ephemeral test key and pin the future dev.2 output directory at **compile time**:

```powershell
$test = node -e "const k=require('node:crypto').generateKeyPairSync('ed25519').privateKey.export({format:'jwk'});console.log(JSON.stringify([k.x,k.d].map(v=>Buffer.from(v,'base64url').toString('base64'))))" | ConvertFrom-Json
$env:NATIVE_ED25519_PUBLIC_KEY = $test[0]
$env:DRAFTGAP_REHEARSAL_DIR = Join-Path $PWD 'target\installer\1.0.0-dev.2'
$env:DOTNET_ROLL_FORWARD = 'Major'
function Build-TestMsi {
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
    try {
        cargo build --locked --release --target x86_64-pc-windows-msvc
        if ($LASTEXITCODE) { throw 'App build failed' }
    } finally { Remove-Item Env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS }
    python packaging/package.py --build
    if ($LASTEXITCODE) { throw 'Packaging failed' }
}
Build-TestMsi
```

2. Install the dev.1 MSI from `target/installer/1.0.0-dev.1`. Launch from Start, save a favorite and preferences, then exit including the tray. The dev.2 feed is still missing: drafting should work and a manual check should report failure.
3. **Only in the disposable copy**, change `1.0.0-dev.1` to `1.0.0-dev.2` in `Cargo.toml` and the `draftgap-native` package entry in `Cargo.lock`. In the same session build dev.2 and sign the final MSI with the matching test seed. Stop on any error. Do not use `dry-run` signing: it discards its own unrelated key.

```powershell
Build-TestMsi
cargo build --locked --example sign_msi
if ($LASTEXITCODE) { throw 'Signer build failed' }
try {
    $env:NATIVE_ED25519_SEED = $test[1]
    ./target/debug/examples/sign_msi.exe release $env:DRAFTGAP_REHEARSAL_DIR
    if ($LASTEXITCODE) { throw 'Signing failed' }
} finally { Remove-Item Env:NATIVE_ED25519_SEED; Remove-Variable test }
```

4. Leave that directory in place. Start the installed dev.1, use **⋯ → Check for updates** and choose **Later**. Verify it stays open. Check again, close League and choose **Update and restart**. Expect a clean exit, Windows Installer progress and exactly one dev.2 relaunch. Check one Apps entry (MSI `1.0.2`), preserved settings/favorites, no remaining `update-*` staging directory and no repeat offer. Try the dev.1 installer to confirm downgrade refusal.
5. Restore the VM snapshot for failure tests. Cancel during installation or alter a copy of the signed MSI in the test feed before downloading. Confirm the previous app and settings survive, and no failed install auto-restarts. Test deferral with real League separately. Close the test shell and discard the VM/copy. Never distribute rehearsal builds. The directory switch accepts only development builds and local `-dev.N` assets, not a different network origin.

## Windows acceptance (not automated)

Use a clean Windows x64 VM and a normal account without developer tools. Follow [installation notes](INSTALL.md). Check one Start shortcut, icon, Apps entry, non-admin launch, fonts, drafting and tray exit. Confirm no other account receives the app. Save favorites and preferences. In a disposable checkout only, build a second private `-dev.2` package with matching lockfile and helper, without tagging. Upgrade, verify a single entry and preserved settings, then try the older MSI and confirm rejection. Test cancellation/failure with a VM snapshot and verify recovery. Disable startup, exit the tray and uninstall; confirm shortcut, program files and registration disappear but personal data and Tauri remain untouched.
