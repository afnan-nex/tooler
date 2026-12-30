# AGENT.md — Repository Guide

## Project Direction
**Tooler is now developed in Rust.**

- The project was originally built in **PowerShell** (`tooler.ps1`) and previously wrapped with a **C#** launcher (`cs-binary/`) and **C++** launcher (`cpp-binary/`).
- **C# development (`cs-binary/`) is not ongoing.** All future features, fixes, and releases go into the **Rust** codebase.
- **PowerShell scripts (`tooler.ps1`, `tooler-beta.ps1`, `tools-installer.ps1`)** have been archived in [`previous-ps1-scripts/`](previous-ps1-scripts/) for historical reference.

## Repository Layout
| Path | Status | Description |
| --- | --- | --- |
| `rust-tooler/` | **Active** | Rust source code (`Cargo.toml`, `src/main.rs`, `src/setup_main.rs`, `src/catalog.rs`, `src/exec.rs`, `src/sysinfo.rs`). |
| `rust-binary/` | **Active** | Built standalone Windows executables: `tooler.exe` (GUI) and `tooler-setup.exe` (installer/PATH/shortcuts). |
| `run.ps1` | **Active** | PowerShell launcher wrapper that runs `rust-binary/tooler.exe` (or installed/remote copy). |
| `install.ps1` | **Active** | PowerShell installer wrapper that runs `rust-binary/tooler-setup.exe` (or remote copy). |
| `previous-ps1-scripts/` | **Archived** | Legacy PowerShell scripts (`tooler.ps1`, `tooler-beta.ps1`, `tools-installer.ps1`). |
| `cs-binary/` | **Deprecated** | Legacy C# launcher. Development is stopped; future work is in Rust. |
| `cpp-binary/` | **Legacy** | Legacy C++ launcher and `Tooler.ico` asset (reused by `rust-tooler/build.rs`). |

## Build & Verify (Rust)
```powershell
Set-Location rust-tooler
cargo build --release
```
Copy the resulting binaries into `rust-binary/`:
- `rust-tooler/target/release/tooler.exe` → `rust-binary/tooler.exe`
- `rust-tooler/target/release/tooler-setup.exe` → `rust-binary/tooler-setup.exe`
