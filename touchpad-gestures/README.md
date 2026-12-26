# Touchpad Gestures (Windows Precision TouchPad)

Windows port of the tap & hold gestures from [`afnan-nex/my-omarchy/03-touchpad-settings`](https://github.com/afnan-nex/my-omarchy/tree/main/03-touchpad-settings):

| Gesture | Action | Notes |
| --- | --- | --- |
| **3-finger tap** (≤ 450 ms) | Copy (`Ctrl+C`) | Terminal-aware: sends `Ctrl+Shift+C` in Windows Terminal, Alacritty, WezTerm, mintty, Kitty, Tabby, Hyper, Warp, Rio, Foot, ConEmu |
| **4-finger tap** (≤ 450 ms) | Paste (`Ctrl+V`) | Terminal-aware: sends `Ctrl+Shift+V` in those same terminals |
| **3-finger hold** (300 ms, stationary) | Select All (`Ctrl+A`) | Fires while held and suppresses the copy tap on lift |
| **3-finger swipe up** | Maximize window | Ignores desktop/taskbar/shell windows |
| **3-finger swipe down** | Restore / Minimize | Maximized → floating (`SW_RESTORE`); floating → minimized (`SW_MINIMIZE`) |
| **3-finger swipe left / right** | Switch Apps (`Alt+Tab`) | Handled natively by Windows (`ThreeFingerSlideEnabled=65535`, `ThreeFingerLeft/Right=1`) |

Configures Windows 11 custom per-direction 3-finger swipe (`ThreeFingerSlideEnabled = 65535`): `Up`/`Down` = `0` (handled by `TouchpadGestures.exe`), `Left`/`Right` = `1` (native Windows live-scrubbing Switch apps — verified on Windows 11 24H2; `4` is Switch desktops).

## Files
- `TouchpadGestures.cs` — Zero-dependency C# Raw Input (`WM_INPUT`, Usage Page `0x0D` / Usage `0x05`) Precision TouchPad listener using `hid.dll` descriptor parsing.
- `build.ps1` — Compiles `TouchpadGestures.cs` into `TouchpadGestures.exe` with Windows' built-in .NET Framework `csc.exe`.
- `test.ps1` — Builds (if needed), temporarily suppresses Windows' default 3/4-finger taps, and runs live `--debug` logging (restores registry on `Ctrl+C`).
- `apply.ps1` — Builds (if needed), disables Windows' default 3/4-finger taps (with backup), starts `TouchpadGestures.exe` silently in the background, and adds a Startup shortcut.
- `revert.ps1` — Stops the daemon, removes the Startup shortcut, and restores the backed-up Windows tap settings.

## Quick Test
```powershell
cd D:\tooler\touchpad-gestures
.\test.ps1
```
Pass `--no-terminal-mode` to always send plain `Ctrl+C` / `Ctrl+V` even in terminals:
```powershell
.\test.ps1 --no-terminal-mode
```

## Install / Revert (Standalone)
```powershell
.\apply.ps1
.\revert.ps1
```

> **Note:** On Windows 11, if Search / Notification Center still pops up on 3- or 4-finger tap after changing the registry, set **Taps** to **Nothing** under **Settings → Bluetooth & devices → Touchpad → Three-finger / Four-finger gestures** (or sign out and back in).
