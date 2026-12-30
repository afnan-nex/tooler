# Tooler Rust Binaries (`rust-binary`)

Active, maintained standalone Windows executables built from [`rust-tooler/`](../rust-tooler/).

## Files
- **`tooler.exe`** — Native dark-theme GUI (`eframe`/`egui`) replacing `tooler.ps1`.
- **`tooler-setup.exe`** — Standalone installer, PATH configurator, Desktop & Start Menu shortcut creator, and uninstaller (`--uninstall`).

## Build from Source
From [`rust-tooler/`](../rust-tooler/):
```powershell
cargo build --release
```
Compiled binaries are written to `rust-tooler/target/release/`.
