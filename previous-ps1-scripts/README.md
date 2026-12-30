# Previous PowerShell Scripts

> **Notice:** This project was originally built in **PowerShell (`tooler.ps1`)**, but all ongoing and future development has moved to **Rust**.

## What's here
- `tooler.ps1` — Legacy WPF GUI PowerShell script (superseded by [`rust-binary/tooler.exe`](../rust-binary/tooler.exe))
- `tooler-beta.ps1` — Legacy beta PowerShell script
- `tools-installer.ps1` — Legacy migration/updater script

## Where development lives now
- **Rust source code:** [`rust-tooler/`](../rust-tooler/)
- **Prebuilt Rust binaries:** [`rust-binary/`](../rust-binary/) (`tooler.exe` and `tooler-setup.exe`)
- **Entry scripts kept at repo root:**
  - [`run.ps1`](../run.ps1) — launches `tooler.exe`
  - [`install.ps1`](../install.ps1) — runs `tooler-setup.exe`
