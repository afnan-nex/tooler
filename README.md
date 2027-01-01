# **Tooler**

An ultra-lightweight, blazing-fast **native Rust** Windows GUI utility and tool installer to quickly install developer tools, productivity apps, system utilities, and run optimization/automation scripts.

Built with **pure Win32 Rust** (`windows-sys`) — no Electron, no WebView, no PowerShell GUI overhead, and **zero external runtime dependencies**.

<p align="center">
  <img src="https://img.shields.io/badge/version-v3.7.1-FCCA12.svg?style=for-the-badge&labelColor=45505B" alt="Version 3.7.1">
</p>

## Quick Start

### 🚀 Instant Run (PowerShell)
Downloads and launches `tooler.exe` (~192 KB):
```powershell
irm https://raw.githubusercontent.com/afnan-nex/tooler/main/run.ps1 | iex
```

### 💻 Install `tooler.exe` to PATH & Desktop (Recommended)

#### Option 1: One-Liner Installer (PowerShell)
Downloads and runs `tooler-setup.exe` (~121 KB), adds `tooler` to your `PATH`, and creates Desktop & Start Menu shortcuts:
```powershell
irm https://raw.githubusercontent.com/afnan-nex/tooler/main/install.ps1 | iex
```

#### Option 2: Direct Download
One-click direct downloads from [`rust-binary/`](rust-binary/):

<p align="center">
  <a href="https://raw.githubusercontent.com/afnan-nex/tooler/main/rust-binary/tooler.exe">
    <img src="https://img.shields.io/badge/Download-tooler.exe_(192_KB)-FCCA12?style=for-the-badge&logo=windows&labelColor=45505B" alt="Download tooler.exe">
  </a>
  <a href="https://raw.githubusercontent.com/afnan-nex/tooler/main/rust-binary/tooler-setup.exe">
    <img src="https://img.shields.io/badge/Download-tooler--setup.exe_(121_KB)-45505B?style=for-the-badge&logo=windows" alt="Download tooler-setup.exe">
  </a>
</p>

- **`tooler.exe`** (~192 KB) — Standalone native Windows GUI.
- **`tooler-setup.exe`** (~121 KB) — Installer, `PATH` configurator, shortcut creator, and uninstaller.

---

## ⚡ CLI Usage

Once installed, type **`tooler`** in any Command Prompt, PowerShell window, or Windows Run dialog (`Win + R`):

```cmd
tooler             Launch native Rust Tooler GUI
tooler --setup     Launch tooler-setup.exe installer
tooler --update    Check latest.yml on GitHub and update Tooler
tooler --beta      Launch Tooler in Beta mode
tooler --version   Show version number
tooler --help      Show help and usage options
```

Installer flags (`tooler-setup.exe`):
```cmd
tooler-setup              Install for current user (%LOCALAPPDATA%\Tooler)
tooler-setup --update     Check latest.yml and download latest tooler.exe
tooler-setup --system     Install system-wide (%ProgramData%\tooler, needs Admin)
tooler-setup --no-launch  Install without launching tooler.exe afterwards
tooler-setup --uninstall  Remove installed files, shortcuts, and PATH entry
tooler-setup --version    Show version number
tooler-setup --help       Show help and usage options
```

---

## **Features**

*   **Ultra-Lightweight Native Rust (`~192 KB`)**: Pure Win32 API binary built with `windows-sys` (`opt-level = "z"`, LTO, stripped) — fast to download even on slow internet connections and launches instantaneously.
*   **Modern Dark Slate & Gold Theme**: Crisp `#FCCA12` gold accent on `#45505B` slate surfaces with native Windows dark title bar (`DWMWA_USE_IMMERSIVE_DARK_MODE`), Per-Monitor DPI v2 sharp `Segoe UI` ClearType text, and embedded `Tooler.ico`.
*   **Three Organized Tabs**:
    *   **Apps**: 5-column dashboard for About AFNAN, Essentials, Customization (BubuOS), Recommended Tools, Other Apps, Run Scripts, AI in PC, System Tools (including Windows Terminal, WSL, Winget, Everything, Alacritty, VC++ Runtimes, etc.), Productivity Apps, and Win Tools.
    *   **Dev**: IDEs, CLI Agents, Automation, Languages, TUI tools, and Mobile/Other Dev.
    *   **Tweaks**: System Tweaks (including Turn Off System Sounds, Context Menu, Long Paths, Bing Search, Menu Delay, Hover Window, Touchpad Gestures, ShareX OCR, etc.), Maintenance, PowerShell Tweaks (with **`[Revert]` `[Run]`** buttons), and Windows Settings / Control Panel shortcuts.
*   **Dual Package Manager Switcher**: Switch between **Chocolatey** and **Winget** with a single click, plus an update-all button.
*   **Live RAM HUD & Status Counter**: Click the live RAM pill in the header to inspect OS, CPU, memory, drive, user role, and uptime; the footer tracks total tools and selected batch count live.
*   **Global Instant Search & Batch Queue**: Searches across **all tabs** (**Apps**, **Dev**, **Tweaks**, and **Settings**) live as you type, press **Enter** in the search box to launch a single match immediately, check multiple boxes (solid `#FCCA12` filled selection indicators) and click **Run selected** (or press **Enter**), or click any tool button to launch it immediately.
*   **Built-in Auto-Update Check**: Displays the current version badge in the header and shows a compact clickable **`↑`** arrow button whenever a newer release is available on GitHub.
*   **Smooth Dark Scrollbar**: Custom double-buffered dark-theme draggable scrollbar with smooth 60 FPS mouse-wheel scrolling (0% idle CPU).
*   **Reliable Process Launching**: Spawns `cmd.exe /k` directly via `raw_arg` + `CREATE_NEW_CONSOLE` and opens URLs/CPL/MSC items via native Win32 `ShellExecuteW` without quote escaping bugs.

---

## **Project Structure**

| Path | Status | Description |
| --- | --- | --- |
| [`rust-tooler/`](rust-tooler/) | **Active** | Pure Win32 Rust source code |
| [`rust-binary/`](rust-binary/) | **Active** | Prebuilt `tooler.exe` and `tooler-setup.exe` |
| [`run.ps1`](run.ps1) / [`install.ps1`](install.ps1) | **Active** | One-liner PowerShell wrappers for the Rust binaries |
| [`CHANGELOG.md`](CHANGELOG.md) | **Active** | Release history (Keep a Changelog + SemVer) |
| [`latest.yml`](latest.yml) | **Active** | Auto-update manifest checked by `tooler.exe`, `tooler-setup.exe`, and `install.ps1` |
| [`AGENT.md`](AGENT.md) | **Active** | Repository architecture & contributor guide |
| [`previous-ps1-scripts/`](previous-ps1-scripts/) | Archived | Legacy PowerShell scripts (`tooler.ps1`, `tooler-beta.ps1`, `tools-installer.ps1`) |
| [`cs-binary/`](cs-binary/) | Deprecated | Legacy C# launcher (development stopped; moved to Rust) |
| [`cpp-binary/`](cpp-binary/) | Legacy | Legacy C++ launcher & `Tooler.ico` asset |

---

## **Build from Source**

With Rust (`cargo`) installed:
```powershell
Set-Location rust-tooler
cargo build --release
```
Compiled executables are written to `rust-tooler/target/release/`.

---

## **Prerequisites**

*   Windows 10 / 11 (x64).
*   Internet connection to download packages when installing tools.

## **License**

This project is licensed under the MIT License. See the [LICENSE](https://github.com/afnan-nex/tooler/blob/main/LICENSE) file for details.

## **Author**

Created by AFNAN with ❤️.

Portfolio: [https://afnan-nex.github.io/portfolio/](https://afnan-nex.github.io/portfolio/).

Instagram: [@afnan-nex](https://instagram.com/afnan-nex).

## **Disclaimer**

This tool downloads and executes third-party tools and scripts. Use at your own risk. The author is not responsible for any damages or issues caused by the use of this tool.

---
*"Once you get addicted to winning, no chance you would lose. Work 24/7 and when you start see yourself going up, you would see that the before was boring. The first time win is difficult; once you won you would see that it is not that difficult, you have done it before."*
