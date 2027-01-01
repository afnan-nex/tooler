# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [3.7.1] - 2027-01-01

### Fixed

- Make the search bar search globally across **all tabs** (**Apps**, **Dev**, **Tweaks**, and **Settings**) in a unified results view instead of only filtering the active tab.
- Update Enter-to-launch (`single_search_match`) to match across all tabs and clear the search box when clicking a tab pill.

## [3.7.0] - 2026-12-31

### Added

- Add **Customization** category under **Essential** in **Apps**.
- Add **BubuOS** (`Hellomyfriend19/BubuOS`) under **Apps → Customization** using silent x64 GitHub Release installation.

## [3.6.7] - 2026-12-31

### Fixed

- Ensure `%LOCALAPPDATA%\Microsoft\WindowsApps` is prepended to `PATH` when invoking `winget` (both per-package installs/upgrades and **winget update**) so `'winget' is not recognized` no longer occurs when launched from a stripped/fresh environment.

## [3.6.6] - 2026-12-30

### Removed

- Remove **Coporton** and **IDM Fixer** from **Apps → Run Scripts**.

## [3.6.5] - 2026-12-30

### Changed

- Rename **Craft Launcher** to **ArtCraft Launcher** in **Apps → Other Apps**.

## [3.6.4] - 2026-12-30

### Fixed

- Exclude `arm64`, `aarch64`, `arm`, `x86`, `ia32`, and `32-bit` assets in `Action::GitHubRelease` and strictly prioritize `x64` / `amd64` / `x86_64` / `win64` Windows installers first (fixes Craft Launcher, Rusty Files, Sanderling Browser, and Hermes GUI downloading ARM64 builds).

## [3.6.3] - 2026-12-30

### Changed

- Replace **Only Office** with **Craft Launcher** (`storytold/craft-launcher`) in **Apps → Other Apps**.
- Update `Action::GitHubRelease` to install all downloaded GitHub Release assets silently (`/qn /norestart` for `.msi`, auto-detected `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-` for Inno Setup or `/S` for NSIS `.exe`).

## [3.6.2] - 2026-12-30

### Changed

- Remove the **GitHub** button from the header bar (sliding the double-tick Select All icon next to the search box) and add **GitHub** under **Apps → About AFNAN**.

## [3.6.1] - 2026-12-30

### Changed

- Add a subtle 2px gap between each per-tool checkbox and its button.

## [3.6.0] - 2026-12-30

### Changed

- Enlarge per-tool checkboxes to full button height (`24×24` square) flush against the button with zero gap.
- Replace the header `Select All` checkbox and text with a crisp antialiased WhatsApp-style double-tick icon button (`✓✓`, slate when unselected, `#FCCA12` gold when active).

## [3.5.0] - 2026-12-30

### Changed

- Build release binaries with pinned Rust nightly (`nightly-2026-12-15`) using `-Z build-std=std,panic_abort` and `-Zunstable-options -Cpanic=immediate-abort` to compile a stripped-down standard library.
- Slash **`tooler.exe`** from 347.5 KB to **192 KB** (-45%; **-94.8% vs v3.0.0's 3.59 MB**) and **`tooler-setup.exe`** from 269.5 KB to **120.5 KB** (-55%), with zero UPX packing or AV false positives.

## [3.4.1] - 2026-12-30

### Changed

- Replace `HashSet<(usize, usize)>` with `Vec<(usize, usize)>` in `src/main.rs` to drop `HashMap`/SipHash overhead.
- Add MSVC size-optimization linker flags (`/OPT:REF`, `/OPT:ICF`, `/DEBUG:NONE`, `/MERGE:.rdata=.text`) in `.cargo/config.toml`.
- Add `Action::GitHubRelease` in `src/exec.rs` and deduplicate the Rusty Files, Sanderling Browser, and Hermes GUI installer scripts.
- Shrink `tooler.exe` from 352.5 KB to **347.5 KB** and `tooler-setup.exe` from 270.5 KB to **269.5 KB**.

## [3.4.0] - 2026-12-30

### Added

- Add **Sanderling Browser** in **Apps → Productivity Apps** (downloads latest Windows release from `sanderlingbrowser/sanderling`).
- Add **RSCode** (`9PM0GW7QB7S5`) above **VS Code** in **Dev → IDE**.
- Add **Rusty Files** above **Superfile** in **Apps → System Tools** (downloads latest Windows release from `gelenmedya/rustyfiles`).

### Changed

- Replace **IDM** with **Mister Download Manager** (`AhmedNefzaoui.MisterDownloadManager`) in **Apps → Other Apps**.
- Replace **Ghost Downloader** with **Prism Download Manager** (`FortoGraphy.Prism`) in **Apps → Other Apps**.

## [3.3.1] - 2026-12-30

### Fixed

- Replace the aliased GDI circle and ClearType-fringed `↑` glyph with a crisp 4×4 supersampled antialiased SDF vector circle and bold rounded-cap up-arrow matching the exact height of the RAM HUD pill.

## [3.3.0] - 2026-12-30

### Changed

- Centralize repeated package manager commands into typed `Action::Choco`, `Action::Winget`, `Action::Npm`, and `Action::Npx` helpers in `exec.rs` to shrink `catalog.rs` and binary size.
- Standardize **Winget** to direct silent upgrade-then-install (`winget upgrade --id {id} --exact --silent --accept-source-agreements --accept-package-agreements || winget install ...`).
- Standardize **Chocolatey** with `-y --force --install-if-not-installed --no-desktop-shortcut --verbose`.
- Standardize **npm** with `npm install -g {pkg} --verbose` and **npx** with `npx --yes {pkg}`.

## [3.2.6] - 2026-12-30

### Added

- Add **Windows Terminal** (`Microsoft.WindowsTerminal` / `microsoft-windows-terminal`) under **Apps → System Tools**.

## [3.2.5] - 2026-12-30

### Changed

- Render the **`↑`** update button arrow in extra-bold (`FW_HEAVY`, larger size) and size the button to match the exact height of the RAM HUD pill.

## [3.2.4] - 2026-12-30

### Fixed

- Close the running `tooler.exe` immediately when clicking the **`↑`** update button so the updater can replace the binary cleanly without file-lock conflicts.
- Download updates to `tooler.exe.new` first, verify file size, wait for `taskkill` lock release, and retry replacement up to 8 times in `tooler-setup.exe` before launching the new version.

## [3.2.3] - 2026-12-30

### Changed

- Change the compact update button icon from `↓` to **`↑`** (up arrow).

## [3.2.2] - 2026-12-30

### Changed

- Replace the wide `Update vX.Y.Z` button with a compact gold **`↓`** arrow button next to the RAM HUD pill when a newer release is available.

### Fixed

- Improve **Tweaks** search filtering and Enter-to-launch to match tweak descriptions and `settings` / `control panel` queries.

## [3.2.1] - 2026-12-30

### Fixed

- Fix background update detection by checking the uncached GitHub Releases API (`/releases/latest`) first (avoiding `raw.githubusercontent.com`'s 5-minute Fastly CDN cache), with `latest.yml` (`Cache-Control: no-cache`) as fallback.
- Pass `CREATE_NO_WINDOW` when invoking `curl.exe` from the GUI background update thread so it never flashes or fails silently.
- Update `tooler-setup.exe --update` to download directly from the latest GitHub Release asset URL when available.

## [3.2.0] - 2026-12-30

### Added

- Add live tool & selection counter to the footer status bar (e.g. `Ready   •   77 tools   •   3 selected`).

### Fixed

- Fix `run.ps1` launching an outdated installed copy instead of fetching the latest `tooler.exe` from `latest.yml`.

## [3.1.0] - 2026-12-30

### Added

- Add subtle version badge (`v3.1.0`) next to the `Tooler` title in the header bar for instant version verification.
- Add clickable `#FCCA12` **`Update vX.Y.Z`** button in the header whenever `latest.yml` reports a newer release (launches `tooler-setup.exe --update` or `install.ps1`).
- Restore pressing **Enter** inside the search box to immediately launch the tool when a single item matches the filter.

## [3.0.7] - 2026-12-30

### Added

- Add `latest.yml` update manifest at repository root (`version`, `tooler_url`, `setup_url`).
- Add background `latest.yml` update check on `tooler.exe` startup that notifies in the status bar when a newer release is available.
- Add `--update` flag to `tooler-setup.exe` to force-download the latest `tooler.exe` from GitHub using `latest.yml` with cache-busting.

### Fixed

- Fix `irm .../install.ps1 | iex` not updating existing installations by stopping running `tooler.exe` instances, reading `latest.yml`, downloading the latest `tooler-setup.exe` with cache-busting, and passing `--update`.
- Update `tooler --update` to check `latest.yml`, compare semantic versions, and invoke `tooler-setup.exe --update` (or `install.ps1` fallback).

## [3.0.6] - 2026-12-30

### Added

- Add **Turn Off System Sounds** tweak in **Tweaks → System Tweaks** (`Run`: switches to Windows `No Sounds` scheme and silences `.Current` event sounds; `Revert`: restores Windows `Default` sound scheme).

## [3.0.5] - 2026-12-30

### Changed

- Use clean solid `#FCCA12` gold fill for selected checkboxes (including **Select All**) without tick marks.

## [3.0.4] - 2026-12-30

### Changed

- Re-theme the entire UI around **`#FCCA12`** (gold accent) and **`#45505B`** (slate steel) with high-contrast dark slate surfaces (`#161A1E`, `#1F252B`, `#282F36`, `#333C45`).

### Fixed

- Fix button hover highlighting across all tabs, header pills, footer buttons, and Settings rows by hit-testing live cursor coordinates (`mouse_x`, `mouse_y`) directly during paint instead of reading the cleared hit list.

## [3.0.3] - 2026-12-30

### Fixed

- Fix broken button actions (including Mass Grave, Chris Titus Tool, Win11 Debloat, WinScript, and all quoted `cmd.exe`/`powershell.exe` commands) by spawning `cmd.exe /k` directly with `CommandExt::raw_arg` and `CREATE_NEW_CONSOLE` instead of double-escaped `cmd.exe /c start`.
- Spawn PowerShell scripts directly via `powershell.exe -NoProfile -ExecutionPolicy Bypass -File` with `CREATE_NEW_CONSOLE`.
- Switch URL, `windowsdefender:`, `.cpl`, `.msc`, and shell launches to native Win32 `ShellExecuteW`.

## [3.0.2] - 2026-12-30

### Added

- Add smooth interpolated mouse-wheel scrolling driven by a demand-only 60 FPS timer (0% idle CPU).
- Add custom dark-theme draggable vertical scrollbar matching the app palette (`#12121C` track, `#30304E` thumb, `#63B3ED` active drag).

### Changed

- Swap the **Tweaks** row button order to place **Revert** on the left and **Run** on the right.

### Fixed

- Enable Per-Monitor DPI v2 awareness and DPI-scaled `Segoe UI` ClearType fonts to eliminate blurry text.
- Fix native search `EDIT` control visibility by laying it out immediately on `WM_CREATE` with a dark background and rounded border box.
- Load and apply the embedded `Tooler.ico` resource (with file fallback) to the window title bar and taskbar via `WNDCLASSW.hIcon` and `WM_SETICON`.

## [3.0.1] - 2026-12-30

### Changed

- Replace `eframe`/`egui` with a pure Win32 native Rust GUI (`windows-sys`, double-buffered GDI, native `Segoe UI` ClearType, `DWMWA_USE_IMMERSIVE_DARK_MODE`) to eliminate bundled OpenGL, font, and image-decoder overhead.
- Enable `opt-level = "z"` and `panic = "abort"` in the release profile for minimal binary size and fast startup on slow internet connections.
- Reduce `tooler.exe` from 3,678 KB (3.59 MB) to **336 KB** (-91%) and `tooler-setup.exe` from 277 KB to **253 KB**.

## [3.0.0] - 2026-12-30

### Added

- Add native Rust rewrite of Tooler in `rust-tooler/` producing two standalone Windows executables in `rust-binary/`:
  - `tooler.exe`: Hardware-accelerated dark-theme GUI (`eframe`/`egui`) replacing the legacy PowerShell WPF dashboard, with Apps, Dev, and Tweaks tabs, live RAM HUD pill, System Hardware & OS Overview modal, instant search filtering (Enter launches single match), Select All checkbox, batch Run selected, Choco/Winget engine switcher, and progress bar.
  - `tooler-setup.exe`: Standalone Rust installer supporting user (`%LOCALAPPDATA%\Tooler`) and system-wide (`--system`) installation, Registry `PATH` updates with `WM_SETTINGCHANGE` broadcast, Desktop and Start Menu shortcuts, `--no-launch`, and `--uninstall`.
- Add CLI flags (`--version`, `--help`, `--setup`, `--update`, `--beta`) to `tooler.exe` and embed `Tooler.ico` into both binaries via `winres`.
- Add `previous-ps1-scripts/` archive folder with documentation explaining the migration from PowerShell to Rust.
- Add `rust-binary/README.md` documenting the active Rust binaries and build command.
- Add `AGENT.md` repository guide reflecting the Rust-first direction and current folder layout.

### Changed

- Rewire root `run.ps1` to launch `rust-binary/tooler.exe` (with fallback to installed copy or GitHub download) and pass `--beta` when `$Beta` is set.
- Rewire root `install.ps1` to download and execute `rust-binary/tooler-setup.exe` (or run locally if present) and forward CLI arguments.
- Move legacy PowerShell scripts (`tooler.ps1`, `tooler-beta.ps1`, `tools-installer.ps1`) into `previous-ps1-scripts/` while preserving `run.ps1` and `install.ps1` at the repository root.
- Update fallback script lookups in `rust-tooler` to reference `previous-ps1-scripts/tooler.ps1` and `rust-binary/tooler.exe`.

### Deprecated

- Mark `cs-binary/` (C# launcher edition) as deprecated and no longer under active development; all future work is in Rust.

## [2.3.1] - 2026-09-19

### Added

- Previous PowerShell WPF GUI (`tooler.ps1`) and standalone C# launcher (`cs-binary/tooler.exe`) release line prior to the Rust rewrite.
