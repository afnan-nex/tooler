use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::ptr::{null, null_mut};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PkgEngine {
    Choco,
    Winget,
}

impl PkgEngine {
    pub fn label(&self) -> &'static str {
        match self {
            PkgEngine::Choco => "Choco",
            PkgEngine::Winget => "Winget",
        }
    }

    pub fn update_button_label(&self) -> &'static str {
        match self {
            PkgEngine::Choco => "choco update",
            PkgEngine::Winget => "winget update",
        }
    }
}

#[derive(Clone, Debug)]
pub enum Action {
    Package {
        choco: &'static str,
        winget: &'static str,
    },
    Choco(&'static str),
    Winget(&'static str),
    Npm(&'static str),
    Npx(&'static str),
    Cmd(&'static str),
    GitHubRelease {
        repo: &'static str,
        filename: &'static str,
        asset_regex: &'static str,
        extract_zip: bool,
    },
    PowerShellScript {
        filename: &'static str,
        script: &'static str,
    },
    BatchScript {
        filename: &'static str,
        script: &'static str,
    },
    OpenUrl(&'static str),
    OpenShell(&'static str, &'static str),
    GodModeCreate,
    GodModeRemove,
    Ps1Function(&'static str),
}

const CMD_SUFFIX: &str = " && echo. && echo Press any key to exit . . . && pause >nul && exit";
const WINGET_PATH_FIX: &str = "(if exist \"%LOCALAPPDATA%\\Microsoft\\WindowsApps\\winget.exe\" set \"PATH=%LOCALAPPDATA%\\Microsoft\\WindowsApps;%PATH%\") & ";

fn winget_cmd(id: &str) -> String {
    format!(
        "{WINGET_PATH_FIX}(winget upgrade --id {id} --exact --silent --accept-source-agreements --accept-package-agreements || winget install --id {id} --exact --silent --accept-source-agreements --accept-package-agreements)"
    )
}

fn choco_cmd(pkg: &str) -> String {
    format!("choco upgrade {pkg} -y --force --install-if-not-installed --no-desktop-shortcut --verbose")
}

fn wrap_install_cmd(name: &str, via: &str, inner: &str) -> String {
    format!("echo Installing {name} via {via}... && {inner} && echo. && echo {name} installation completed.{CMD_SUFFIX}")
}

/// Spawns `cmd.exe /k <command_line>` directly in a new console window
/// using `raw_arg` so quotes, pipes (`|`), and `&` are NOT mangled or escaped.
pub fn spawn_cmd_window(command_line: &str) {
    let _ = Command::new("cmd.exe")
        .raw_arg(format!("/k {command_line}"))
        .creation_flags(CREATE_NEW_CONSOLE)
        .spawn();
}

/// Writes a `.ps1` file to `%TEMP%` and runs it in a new PowerShell console window.
pub fn spawn_ps_script(filename: &str, script: &str) {
    let tmp = std::env::temp_dir().join(filename);
    if fs::write(&tmp, script).is_ok() {
        let path_str = tmp.to_string_lossy().to_string();
        let _ = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                &path_str,
            ])
            .creation_flags(CREATE_NEW_CONSOLE)
            .spawn();
    }
}

/// Writes a `.bat` file to `%TEMP%` and runs it in a new console window.
pub fn spawn_bat_script(filename: &str, script: &str) {
    let tmp = std::env::temp_dir().join(filename);
    if fs::write(&tmp, script).is_ok() {
        let path_str = tmp.to_string_lossy().to_string();
        let _ = Command::new("cmd.exe")
            .raw_arg(format!("/c \"\"{path_str}\"\""))
            .creation_flags(CREATE_NEW_CONSOLE)
            .spawn();
    }
}

/// Uses native Win32 `ShellExecuteW` for URLs, `windowsdefender:`, `.cpl`, `.msc`, and EXEs.
pub fn open_url_or_shell(target: &str, args: &str) {
    let wverb = to_wide("open");
    let wtarget = to_wide(target);
    let wargs = if args.is_empty() {
        None
    } else {
        Some(to_wide(args))
    };
    unsafe {
        ShellExecuteW(
            null_mut(),
            wverb.as_ptr(),
            wtarget.as_ptr(),
            wargs.as_ref().map_or(null(), |v| v.as_ptr()),
            null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn find_tooler_ps1() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("tooler.ps1"));
            candidates.push(dir.join("..").join("tooler.ps1"));
            candidates.push(dir.join("..").join("previous-ps1-scripts").join("tooler.ps1"));
            candidates.push(dir.join("..").join("..").join("previous-ps1-scripts").join("tooler.ps1"));
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join("Tooler").join("tooler.ps1"));
    }
    if let Ok(pd) = std::env::var("ProgramData") {
        candidates.push(PathBuf::from(pd).join("tooler").join("tooler.ps1"));
    }
    candidates.into_iter().find(|p| p.exists())
}

pub fn execute_action(name: &str, action: &Action, engine: PkgEngine) -> String {
    match action {
        Action::Package { choco, winget } => {
            let cmd = if engine == PkgEngine::Winget && !winget.is_empty() {
                wrap_install_cmd(name, &format!("Winget ({winget})"), &winget_cmd(winget))
            } else if !choco.is_empty() {
                wrap_install_cmd(name, &format!("Chocolatey ({choco})"), &choco_cmd(choco))
            } else if !winget.is_empty() {
                wrap_install_cmd(name, &format!("Winget ({winget})"), &winget_cmd(winget))
            } else {
                return format!("No package ID defined for {name}");
            };
            spawn_cmd_window(&cmd);
            format!("Started {name} ({})", engine.label())
        }
        Action::Choco(pkg) => {
            spawn_cmd_window(&wrap_install_cmd(name, &format!("Chocolatey ({pkg})"), &choco_cmd(pkg)));
            format!("Started {name} (Choco)")
        }
        Action::Winget(id) => {
            spawn_cmd_window(&wrap_install_cmd(name, &format!("Winget ({id})"), &winget_cmd(id)));
            format!("Started {name} (Winget)")
        }
        Action::Npm(pkg) => {
            let inner = format!("npm install -g {pkg} --verbose");
            spawn_cmd_window(&wrap_install_cmd(name, "npm", &inner));
            format!("Started {name} (npm)")
        }
        Action::Npx(pkg) => {
            let cmd = format!("echo === {name} === && npx --yes {pkg}{CMD_SUFFIX}");
            spawn_cmd_window(&cmd);
            format!("Started {name} (npx)")
        }
        Action::Cmd(cmd) => {
            spawn_cmd_window(cmd);
            format!("Started: {name}")
        }
        Action::GitHubRelease {
            repo,
            filename,
            asset_regex,
            extract_zip,
        } => {
            let install_branch = if *extract_zip {
                "if ($asset.name -match '\\.zip$') { Start-Process explorer.exe -ArgumentList ('/select,\"' + $tmp + '\"') } elseif ($asset.name -match '\\.msi$') { Start-Process msiexec.exe -ArgumentList ('/i \"' + $tmp + '\" /qn /norestart') -Wait } else { $inno = [bool](Select-String -Path $tmp -Pattern 'Inno Setup' -SimpleMatch -Quiet -ErrorAction SilentlyContinue); $a = if ($inno) { '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-' } else { '/S' }; Start-Process $tmp -ArgumentList $a -Wait }"
            } else {
                "if ($asset.name -match '\\.msi$') { Start-Process msiexec.exe -ArgumentList ('/i \"' + $tmp + '\" /qn /norestart') -Wait } else { $inno = [bool](Select-String -Path $tmp -Pattern 'Inno Setup' -SimpleMatch -Quiet -ErrorAction SilentlyContinue); $a = if ($inno) { '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-' } else { '/S' }; Start-Process $tmp -ArgumentList $a -Wait }"
            };
            let script = format!(
                "Write-Host '=== Installing {name} (Silent) ===' -ForegroundColor Cyan\n[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12\n$page = 'https://github.com/{repo}/releases/latest'\ntry {{\n  $api = Invoke-RestMethod 'https://api.github.com/repos/{repo}/releases/latest'\n  $cands = @($api.assets | Where-Object {{ $_.name -match '{asset_regex}' -and $_.name -notmatch '(?i)(arm64|aarch64|\\barm\\b|x86\\b|ia32|win32|32[-_]?bit)' }})\n  $asset = $cands | Where-Object {{ $_.name -match '(?i)(x64|amd64|x86_64|win64)' }} | Select-Object -First 1\n  if (-not $asset) {{ $asset = $cands | Select-Object -First 1 }}\n  if ($asset) {{\n    $tmp = Join-Path $env:TEMP $asset.name\n    Write-Host ('Downloading ' + $asset.name + '...') -ForegroundColor Green\n    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $tmp -UseBasicParsing\n    Write-Host 'Installing silently...' -ForegroundColor Yellow\n    {install_branch}\n    Write-Host '{name} installation completed.' -ForegroundColor Green\n  }} else {{ Start-Process $page }}\n}} catch {{ Start-Process $page }}\nRead-Host 'Press Enter to close'\n"
            );
            spawn_ps_script(filename, &script);
            format!("Started: {name}")
        }
        Action::PowerShellScript { filename, script } => {
            spawn_ps_script(filename, script);
            format!("Started script: {name}")
        }
        Action::BatchScript { filename, script } => {
            spawn_bat_script(filename, script);
            format!("Started batch: {name}")
        }
        Action::OpenUrl(url) => {
            open_url_or_shell(url, "");
            format!("Opened: {name}")
        }
        Action::OpenShell(target, args) => {
            open_url_or_shell(target, args);
            format!("Launched: {name}")
        }
        Action::GodModeCreate => {
            if let Ok(profile) = std::env::var("USERPROFILE") {
                let path = PathBuf::from(profile)
                    .join("Desktop")
                    .join("GodMode.{ED7BA470-8E54-465E-825C-99712043E01C}");
                if !path.exists() {
                    match fs::create_dir_all(&path) {
                        Ok(_) => "GodMode folder created on Desktop.".to_string(),
                        Err(e) => format!("ERROR creating GodMode: {e}"),
                    }
                } else {
                    "GodMode folder already exists on Desktop.".to_string()
                }
            } else {
                "ERROR: USERPROFILE not set.".to_string()
            }
        }
        Action::GodModeRemove => {
            if let Ok(profile) = std::env::var("USERPROFILE") {
                let path = PathBuf::from(profile)
                    .join("Desktop")
                    .join("GodMode.{ED7BA470-8E54-465E-825C-99712043E01C}");
                if path.exists() {
                    match fs::remove_dir_all(&path) {
                        Ok(_) => "GodMode folder removed from Desktop.".to_string(),
                        Err(e) => format!("ERROR removing GodMode: {e}"),
                    }
                } else {
                    "GodMode folder not found on Desktop.".to_string()
                }
            } else {
                "ERROR: USERPROFILE not set.".to_string()
            }
        }
        Action::Ps1Function(func_name) => {
            if let Some(ps1) = find_tooler_ps1() {
                let escaped = ps1.to_string_lossy().replace('\'', "''");
                let wrapper = format!(
                    "$ErrorActionPreference='Continue'\n$src = Get-Content -LiteralPath '{escaped}' -Raw\n$cut = $src.IndexOf('#  SECTION B:')\nif ($cut -gt 0) {{ $src = $src.Substring(0, $cut) }}\nInvoke-Expression $src\n{func_name}\nWrite-Host ''\nRead-Host 'Press Enter to close'\n"
                );
                let filename = format!("tooler_fn_{}.ps1", func_name.to_lowercase());
                spawn_ps_script(&filename, &wrapper);
                format!("Started {name} via tooler.ps1")
            } else {
                let cmd = format!(
                    "echo Downloading tooler.ps1 helper for {func_name}... && curl -L -s -o \"%TEMP%\\tooler.ps1\" https://raw.githubusercontent.com/afnan-nex/tooler/main/previous-ps1-scripts/tooler.ps1 && powershell -NoProfile -ExecutionPolicy Bypass -Command \"$s = Get-Content '%TEMP%\\tooler.ps1' -Raw; $c = $s.IndexOf('#  SECTION B:'); if($c -gt 0){{$s=$s.Substring(0,$c)}}; iex $s; {func_name}\" && pause"
                );
                spawn_cmd_window(&cmd);
                format!("Started {name}")
            }
        }
    }
}

pub fn run_upgrade_all(engine: PkgEngine) -> String {
    let cmd = match engine {
        PkgEngine::Choco => {
            "echo Upgrading all Chocolatey packages... && choco upgrade all -y && echo. && echo Chocolatey upgrade completed. && echo. && echo Press any key to exit . . . && pause >nul && exit".to_string()
        }
        PkgEngine::Winget => {
            format!(
                "{WINGET_PATH_FIX}echo Upgrading all Winget packages... && winget upgrade --all --include-unknown --accept-source-agreements --accept-package-agreements && echo. && echo Winget upgrade completed.{CMD_SUFFIX}"
            )
        }
    };
    spawn_cmd_window(&cmd);
    format!("Started {}", engine.update_button_label())
}
