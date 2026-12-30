# AGENT.md — Repository Guide

## Project Direction
**Tooler is developed in Rust** as ultra-lightweight, zero-dependency native Windows executables.

- Originally built in **PowerShell** (`tooler.ps1`), with legacy **C#** (`cs-binary/`) and **C++** (`cpp-binary/`) launchers.
- **C# development (`cs-binary/`) is not ongoing.** All future features, fixes, and releases go into **`rust-tooler/`** (built binaries in **`rust-binary/`**).
- Legacy PowerShell scripts (`tooler.ps1`, `tooler-beta.ps1`, `tools-installer.ps1`) are archived in [`previous-ps1-scripts/`](previous-ps1-scripts/).
- Root [`run.ps1`](run.ps1) and [`install.ps1`](install.ps1) are kept active as lightweight wrappers launching `rust-binary/tooler.exe` and `rust-binary/tooler-setup.exe`.

## Repository Layout
| Path | Status | Description |
| --- | --- | --- |
| `rust-tooler/` | **Active** | Pure Win32 Rust source (`Cargo.toml`, `build.rs`, `src/main.rs`, `src/setup_main.rs`, `src/catalog.rs`, `src/exec.rs`, `src/sysinfo.rs`). |
| `rust-binary/` | **Active** | Release Windows executables: `tooler.exe` (**~339 KB**) and `tooler-setup.exe` (**~253 KB**). |
| `run.ps1` | **Active** | Launches `rust-binary/tooler.exe` (local, installed, or downloaded from GitHub). |
| `install.ps1` | **Active** | Runs `rust-binary/tooler-setup.exe` (local or downloaded from GitHub). |
| `CHANGELOG.md` | **Active** | Release history in Keep a Changelog + SemVer format (latest: `v3.0.5`). |
| `previous-ps1-scripts/` | **Archived** | Legacy PowerShell scripts (`tooler.ps1`, `tooler-beta.ps1`, `tools-installer.ps1`). |
| `cs-binary/` | **Deprecated** | Legacy C# launcher. Development stopped; future work is in Rust. |
| `cpp-binary/` | **Legacy** | Legacy C++ launcher and `Tooler.ico` asset (embedded by `rust-tooler/build.rs`). |

## Architecture & Conventions (Keep Binaries Tiny!)
- **Do NOT add heavy GUI frameworks** (`eframe`, `egui`, `winit`, `tauri`, etc.) — `tooler.exe` was shrunk from 3.59 MB down to **~339 KB** by switching to pure Win32 (`windows-sys` + `winreg`).
- **Release profile:** `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
- **UI & Theme (`src/main.rs`):**
  - Per-Monitor DPI v2 awareness (`DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`) with DPI-scaled `Segoe UI` ClearType fonts.
  - Native Windows dark title bar (`DWMWA_USE_IMMERSIVE_DARK_MODE`) and embedded `Tooler.ico` (`WNDCLASSW.hIcon` + `WM_SETICON`).
  - Palette centered around **`#FCCA12`** (gold accent) and **`#45505B`** (slate steel), with surfaces `#161A1E`, `#1F252B`, `#282F36`, `#333C45`.
  - Hover detection uses live cursor coords (`mouse_x`, `mouse_y`) directly during paint (never read cleared `self.hits`).
  - Selected checkboxes render as solid `#FCCA12` rounded fills (no tick marks).
  - **Tweaks** rows place **`[Revert]`** on the left and **`[Run]`** on the right.
  - Custom double-buffered dark-theme draggable scrollbar with demand-only 60 FPS smooth scrolling (`ID_TIMER_SCROLL`, 0% idle CPU).
- **Command Execution (`src/exec.rs`):**
  - Always spawn `cmd.exe /k ...` directly using `CommandExt::raw_arg` and `CREATE_NEW_CONSOLE` (never `cmd.exe /c start ...`, which escapes quotes `\"` and breaks commands like Mass Grave / Chris Titus Tool).
  - Spawn `.ps1` scripts directly with `powershell.exe -NoProfile -ExecutionPolicy Bypass -File` and `CREATE_NEW_CONSOLE`.
  - Open URLs, `windowsdefender:`, `.cpl`, `.msc`, and shell EXEs via native Win32 `ShellExecuteW`.
  - Fallback PowerShell functions (e.g., Touchpad Gestures, ShareX OCR) look in `previous-ps1-scripts/tooler.ps1`.

## Build & Release
```powershell
Set-Location rust-tooler
cargo build --release
Copy-Item target\release\tooler.exe ..\rust-binary\tooler.exe -Force
Copy-Item target\release\tooler-setup.exe ..\rust-binary\tooler-setup.exe -Force
```
When releasing a new version (or whenever the program is fixed or updated):
1. Bump version in `rust-tooler/Cargo.toml`, `rust-tooler/src/main.rs`, `rust-tooler/src/setup_main.rs`, and `latest.yml`.
2. Update `CHANGELOG.md` (Keep a Changelog + SemVer).
3. Update `README.md` every time — keep the version badge, direct `rust-binary/` download button labels/sizes, and feature descriptions in sync with the latest version.
4. Rebuild and copy both binaries to `rust-binary/`.
5. Commit, tag (`vX.Y.Z`), push `main --tags`, and run `gh release create vX.Y.Z rust-binary\tooler.exe rust-binary\tooler-setup.exe --latest`.
