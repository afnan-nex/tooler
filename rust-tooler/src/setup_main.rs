use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};
use winreg::RegKey;

const VERSION: &str = "v3.4.1";
const EXE_NAME: &str = "tooler.exe";
const SETUP_NAME: &str = "tooler-setup.exe";
const ICON_NAME: &str = "Tooler.ico";
const PS1_NAME: &str = "tooler.ps1";
const GITHUB_RAW_BASE: &str = "https://raw.githubusercontent.com/afnan-nex/tooler/main";
const LATEST_API_URL: &str = "https://api.github.com/repos/afnan-nex/tooler/releases/latest";
const LATEST_YML_URL: &str = "https://raw.githubusercontent.com/afnan-nex/tooler/main/latest.yml";

fn cache_bust() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn fetch_text(url: &str) -> Option<String> {
    let full = format!("{url}?v={}", cache_bust());
    let out = Command::new("curl.exe")
        .args(["-L", "-f", "-s", "--max-time", "10", &full])
        .output()
        .ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        None
    }
}

fn parse_latest_yml(yml: &str) -> (Option<String>, Option<String>) {
    let mut version = None;
    let mut tooler_url = None;
    for line in yml.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("version:") {
            version = Some(rest.trim().trim_start_matches('v').to_string());
        } else if let Some(rest) = trimmed.strip_prefix("tooler_url:") {
            tooler_url = Some(rest.trim().to_string());
        }
    }
    (version, tooler_url)
}

fn fetch_latest_release() -> (Option<String>, Option<String>) {
    // 1. Primary: GitHub Releases API (instant, uncached)
    if let Ok(out) = Command::new("curl.exe")
        .args([
            "-L",
            "-f",
            "-s",
            "-H",
            "User-Agent: Tooler",
            "-H",
            "Cache-Control: no-cache",
            "--max-time",
            "10",
            LATEST_API_URL,
        ])
        .output()
    {
        if out.status.success() {
            let json = String::from_utf8_lossy(&out.stdout);
            if let Some(pos) = json.find("\"tag_name\"") {
                let rest = &json[pos + 10..];
                if let Some(q1) = rest.find('"') {
                    let after_q1 = &rest[q1 + 1..];
                    if let Some(q2) = after_q1.find('"') {
                        let tag = after_q1[..q2].trim().trim_start_matches('v').to_string();
                        if !tag.is_empty() {
                            let url = format!(
                                "https://github.com/afnan-nex/tooler/releases/download/v{tag}/{EXE_NAME}"
                            );
                            return (Some(tag), Some(url));
                        }
                    }
                }
            }
        }
    }
    // 2. Fallback: raw latest.yml
    match fetch_text(LATEST_YML_URL) {
        Some(yml) => parse_latest_yml(&yml),
        None => (None, None),
    }
}

fn broadcast_env_change() {
    #[cfg(target_os = "windows")]
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
        };
        let wide: Vec<u16> = "Environment\0".encode_utf16().collect();
        let mut result: usize = 0;
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            wide.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            2000,
            &mut result,
        );
    }
}

fn stop_running_tooler() {
    let _ = Command::new("taskkill.exe")
        .args(["/F", "/IM", EXE_NAME])
        .output();
    // Wait briefly for Windows to release the executable file lock
    std::thread::sleep(std::time::Duration::from_millis(600));
}

fn replace_file_with_retry(src: &Path, dest: &Path) -> Result<(), String> {
    let mut last_err = String::new();
    for _ in 0..8 {
        match fs::copy(src, dest) {
            Ok(_) => return Ok(()),
            Err(e) => {
                last_err = e.to_string();
                let _ = Command::new("taskkill.exe")
                    .args(["/F", "/IM", EXE_NAME])
                    .output();
                std::thread::sleep(std::time::Duration::from_millis(400));
            }
        }
    }
    Err(format!("Failed to replace {}: {last_err}", dest.display()))
}

fn find_local_file(filename: &str) -> Option<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.to_path_buf());
            dirs.push(d.join(".."));
            dirs.push(d.join("..").join("previous-ps1-scripts"));
            dirs.push(d.join("..").join("cpp-binary"));
            dirs.push(d.join("..").join("rust-binary"));
            dirs.push(d.join("..").join(".."));
            dirs.push(d.join("..").join("..").join("previous-ps1-scripts"));
            dirs.push(d.join("..").join("..").join("cpp-binary"));
        }
    }
    if let Ok(cwd) = env::current_dir() {
        dirs.push(cwd.clone());
        dirs.push(cwd.join("previous-ps1-scripts"));
        dirs.push(cwd.join("cpp-binary"));
        dirs.push(cwd.join("rust-binary"));
    }
    for dir in dirs {
        let candidate = dir.join(filename);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let busted = format!("{url}?v={}", cache_bust());
    let status = Command::new("curl.exe")
        .args(["-L", "-f", "--retry", "3", "-s", "-o", &dest.to_string_lossy(), &busted])
        .status()
        .map_err(|e| format!("Failed to invoke curl.exe: {e}"))?;
    if status.success() && dest.exists() {
        Ok(())
    } else {
        Err(format!("Failed to download {url}"))
    }
}

fn install_dir(system: bool) -> PathBuf {
    if system {
        let pd = env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_string());
        PathBuf::from(pd).join("tooler")
    } else {
        let local = env::var("LOCALAPPDATA").unwrap_or_else(|_| {
            let profile = env::var("USERPROFILE").unwrap_or_else(|_| r"C:\Users\Default".to_string());
            format!(r"{profile}\AppData\Local")
        });
        PathBuf::from(local).join("Tooler")
    }
}

fn update_path(dir: &Path, system: bool, remove: bool) -> Result<bool, String> {
    let dir_str = dir.to_string_lossy().to_string();
    let (root, subkey) = if system {
        (
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
        )
    } else {
        (HKEY_CURRENT_USER, "Environment")
    };
    let reg = RegKey::predef(root)
        .open_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
        .map_err(|e| format!("Cannot open environment registry key: {e}"))?;

    let current: String = reg.get_value("Path").unwrap_or_default();
    let mut parts: Vec<String> = current
        .split(';')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let exists = parts.iter().any(|p| p.eq_ignore_ascii_case(&dir_str));
    let changed = if remove {
        if exists {
            parts.retain(|p| !p.eq_ignore_ascii_case(&dir_str));
            true
        } else {
            false
        }
    } else if !exists {
        parts.push(dir_str);
        true
    } else {
        false
    };

    if changed {
        reg.set_value("Path", &parts.join(";"))
            .map_err(|e| format!("Cannot update PATH registry value: {e}"))?;
        broadcast_env_change();
    }
    Ok(changed)
}

fn create_shortcut(lnk: &Path, target: &Path, icon: &Path, work_dir: &Path, desc: &str) {
    let ps = format!(
        "$w = New-Object -ComObject WScript.Shell; $s = $w.CreateShortcut('{}'); $s.TargetPath = '{}'; if (Test-Path '{}') {{ $s.IconLocation = '{},0' }}; $s.WorkingDirectory = '{}'; $s.Description = '{}'; $s.Save()",
        lnk.to_string_lossy().replace('\'', "''"),
        target.to_string_lossy().replace('\'', "''"),
        icon.to_string_lossy().replace('\'', "''"),
        icon.to_string_lossy().replace('\'', "''"),
        work_dir.to_string_lossy().replace('\'', "''"),
        desc.replace('\'', "''"),
    );
    let _ = Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps])
        .status();
}

fn shortcut_paths(system: bool) -> (Option<PathBuf>, Option<PathBuf>) {
    if system {
        let pd = env::var("ProgramData").ok();
        let pub_dir = env::var("PUBLIC").ok();
        let desk = pub_dir.map(|p| PathBuf::from(p).join("Desktop").join("Tooler.lnk"));
        let menu = pd.map(|p| {
            PathBuf::from(p)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Tooler.lnk")
        });
        (desk, menu)
    } else {
        let profile = env::var("USERPROFILE").ok();
        let appdata = env::var("APPDATA").ok();
        let desk = profile.map(|p| PathBuf::from(p).join("Desktop").join("Tooler.lnk"));
        let menu = appdata.map(|p| {
            PathBuf::from(p)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Tooler.lnk")
        });
        (desk, menu)
    }
}

fn print_banner() {
    println!("====================================================");
    println!("  Tooler {VERSION} Setup (Rust) - Installer & Updater");
    println!("  by AFNAN (https://github.com/afnan-nex/tooler)");
    println!("====================================================\n");
}

fn print_help() {
    print_banner();
    println!("Usage:");
    println!("  tooler-setup              Install Tooler for current user (%LOCALAPPDATA%\\Tooler)");
    println!("  tooler-setup --update     Check latest.yml on GitHub and download latest tooler.exe");
    println!("  tooler-setup --system     Install system-wide (%ProgramData%\\tooler, needs Admin)");
    println!("  tooler-setup --no-launch  Install without launching tooler.exe afterwards");
    println!("  tooler-setup --uninstall  Remove installed Tooler files, shortcuts, and PATH entry");
    println!("  tooler-setup --version    Show version number");
    println!("  tooler-setup --help       Show this help message");
}

fn run_uninstall(system: bool) -> i32 {
    print_banner();
    stop_running_tooler();
    let dir = install_dir(system);
    println!("[1/3] Removing shortcuts...");
    let (desk, menu) = shortcut_paths(system);
    if let Some(d) = desk {
        let _ = fs::remove_file(d);
    }
    if let Some(m) = menu {
        let _ = fs::remove_file(m);
    }

    println!("[2/3] Removing {} from PATH...", dir.display());
    match update_path(&dir, system, true) {
        Ok(true) => println!("  Removed from PATH."),
        Ok(false) => println!("  PATH entry not present."),
        Err(e) => eprintln!("  Warning: {e}"),
    }

    println!("[3/3] Removing installed directory {}...", dir.display());
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
    println!("\n>>> Tooler uninstalled successfully.");
    0
}

fn run_install(system: bool, no_launch: bool, force_update: bool) -> i32 {
    print_banner();
    let dir = install_dir(system);
    let target_exe = dir.join(EXE_NAME);
    let target_setup = dir.join(SETUP_NAME);
    let target_ico = dir.join(ICON_NAME);
    let target_ps1 = dir.join(PS1_NAME);

    println!("Install directory: {}\n", dir.display());

    if let Err(e) = fs::create_dir_all(&dir) {
        eprintln!("[ERROR] Failed to create install directory: {e}");
        return 1;
    }

    // Stop any running tooler.exe so we can overwrite it cleanly
    stop_running_tooler();

    // Check GitHub Releases API (instant, uncached), fallback to latest.yml
    let (remote_ver, remote_tooler_url) = fetch_latest_release();
    if let Some(ref rv) = remote_ver {
        println!(">>> Latest version on GitHub: v{rv}\n");
    }

    let download_url = remote_tooler_url
        .unwrap_or_else(|| format!("{GITHUB_RAW_BASE}/rust-binary/{EXE_NAME}"));

    // 1. Download latest or copy local tooler.exe
    print!("[1/4] Installing {EXE_NAME}... ");
    let installed_ok = if force_update {
        let tmp_new = dir.join("tooler.exe.new");
        let _ = fs::remove_file(&tmp_new);
        match download_file(&download_url, &tmp_new) {
            Ok(_) => {
                let valid_size = fs::metadata(&tmp_new).map(|m| m.len() > 50_000).unwrap_or(false);
                if !valid_size {
                    let _ = fs::remove_file(&tmp_new);
                    eprintln!("\n  Warning: Downloaded file was too small/invalid.");
                    false
                } else {
                    stop_running_tooler();
                    match replace_file_with_retry(&tmp_new, &target_exe) {
                        Ok(_) => {
                            let _ = fs::remove_file(&tmp_new);
                            println!("Done (downloaded latest from GitHub)");
                            true
                        }
                        Err(e) => {
                            let _ = fs::remove_file(&tmp_new);
                            eprintln!("\n  Warning: {e}");
                            false
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("\n  Warning: {e}");
                false
            }
        }
    } else {
        false
    };

    if !installed_ok {
        if let Some(local_exe) = find_local_file(EXE_NAME) {
            stop_running_tooler();
            if let Err(e) = replace_file_with_retry(&local_exe, &target_exe) {
                println!("FAILED");
                eprintln!("[ERROR] {e}");
                return 1;
            }
            println!("Done (local: {})", local_exe.display());
        } else {
            let tmp_new = dir.join("tooler.exe.new");
            if let Err(e) = download_file(&download_url, &tmp_new) {
                println!("FAILED");
                eprintln!("[ERROR] {e}");
                return 1;
            }
            stop_running_tooler();
            if let Err(e) = replace_file_with_retry(&tmp_new, &target_exe) {
                let _ = fs::remove_file(&tmp_new);
                println!("FAILED");
                eprintln!("[ERROR] {e}");
                return 1;
            }
            let _ = fs::remove_file(&tmp_new);
            println!("Done (downloaded from GitHub)");
        }
    }

    // Keep a copy of tooler-setup.exe inside the install directory
    if let Ok(cur) = env::current_exe() {
        if !cur.to_string_lossy().eq_ignore_ascii_case(&target_setup.to_string_lossy()) {
            let _ = fs::copy(&cur, &target_setup);
        }
    }

    // 2. Copy/download Tooler.ico
    print!("[2/4] Installing {ICON_NAME}... ");
    if let Some(local_ico) = find_local_file(ICON_NAME) {
        let _ = fs::copy(&local_ico, &target_ico);
        println!("Done (local copy)");
    } else {
        let url = format!("{GITHUB_RAW_BASE}/cpp-binary/{ICON_NAME}");
        match download_file(&url, &target_ico) {
            Ok(_) => println!("Done (downloaded)"),
            Err(_) => println!("Skipped (optional)"),
        }
    }

    // 3. Copy optional tooler.ps1 helper (used by Touchpad Gestures & ShareX OCR tweaks)
    print!("[3/4] Installing optional {PS1_NAME} helper... ");
    if let Some(local_ps1) = find_local_file(PS1_NAME) {
        let _ = fs::copy(&local_ps1, &target_ps1);
        println!("Done (local copy)");
    } else {
        println!("Skipped (will download on demand if needed)");
    }

    // 4. Update PATH & create shortcuts
    print!("[4/4] Configuring PATH & shortcuts... ");
    match update_path(&dir, system, false) {
        Ok(true) => print!("PATH updated, "),
        Ok(false) => print!("PATH already set, "),
        Err(e) => eprint!("\n  Warning (PATH): {e}\n  "),
    }

    let (desk, menu) = shortcut_paths(system);
    let desc = format!("Tooler {VERSION} (Rust) - Modern Windows Utility & Tool Installer");
    if let Some(d) = desk {
        create_shortcut(&d, &target_exe, &target_ico, &dir, &desc);
    }
    if let Some(m) = menu {
        create_shortcut(&m, &target_exe, &target_ico, &dir, &desc);
    }
    println!("Done");

    println!("\n>>> SUCCESS: Tooler has been installed/updated!");
    println!("  - Install Path: {}", dir.display());
    println!("  - Command:      Type 'tooler' in any new terminal or Win+R");
    println!("  - Update:       Type 'tooler --update' anytime");
    println!("  - Shortcuts:    Added to Desktop and Start Menu\n");

    if !no_launch && target_exe.exists() {
        println!(">>> Launching Tooler GUI...");
        let _ = Command::new(&target_exe).spawn();
    }

    0
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let lower: Vec<String> = args.iter().map(|a| a.to_lowercase()).collect();

    if lower.iter().any(|a| a == "--version" || a == "-v" || a == "/v") {
        println!("Tooler Setup (Rust) version {VERSION}");
        return;
    }
    if lower
        .iter()
        .any(|a| a == "--help" || a == "-h" || a == "/?" || a == "-help")
    {
        print_help();
        return;
    }

    let system = lower.iter().any(|a| a == "--system" || a == "--all-users");
    let no_launch = lower.iter().any(|a| a == "--no-launch");
    let force_update = lower.iter().any(|a| a == "--update" || a == "-u");
    let uninstall = lower.iter().any(|a| a == "--uninstall" || a == "--remove");

    let code = if uninstall {
        run_uninstall(system)
    } else {
        run_install(system, no_launch, force_update)
    };
    std::process::exit(code);
}
