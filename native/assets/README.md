# Native assets — attribution

These files are native-owned copies embedded by the Rust/Slint app at build time.

## Fonts

- `fonts/Oswald-VariableFont_wght.ttf` — Oswald, Copyright 2016 The Oswald Project Authors (https://github.com/googlefonts/OswaldFont)
- `fonts/OpenSans-VariableFont_wdth,wght.ttf` — Open Sans, Copyright 2020 The Open Sans Project Authors (https://github.com/googlefonts/opensans)

Both fonts are licensed under the SIL Open Font License, Version 1.1. The full license is in [`../FONT-LICENSE.txt`](../FONT-LICENSE.txt) and must ship with distributed executables. These copies come from the original reference checkout and remain under OFL 1.1.

## Icon

- `icons/32x32.png` — OxideDraft tray and installer icon (must remain a 32×32 PNG for `packaging/package.py` and the embedded tray icon). Distributed under the attribution and disclaimer in the root `README.md`.
