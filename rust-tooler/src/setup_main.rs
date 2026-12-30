use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};
use winreg::RegKey;

const VERSION: &str = "v3.0.3";
const EXE_NAME: &str = "tooler.exe";
const ICON_NAME: &str = "Tooler.ico";
const PS1_NAME: &str = "tooler.ps1";
const GITHUB_RAW_BASE: &str = "https://raw.githubusercontent.com/afnan-nex/tooler/main";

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
    let status = Command::new("curl.exe")
        .args(["-L", "--retry", "3", "-s", "-o", &dest.to_string_lossy(), url])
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
    println!("  Tooler {VERSION} Setup (Rust) - Installer & PATH Setup");
    println!("  by AFNAN (https://github.com/afnan-nex/tooler)");
    println!("====================================================\n");
}

fn print_help() {
    print_banner();
    println!("Usage:");
    println!("  tooler-setup              Install Tooler for current user (%LOCALAPPDATA%\\Tooler)");
    println!("  tooler-setup --system     Install system-wide (%ProgramData%\\tooler, needs Admin)");
    println!("  tooler-setup --no-launch  Install without launching tooler.exe afterwards");
    println!("  tooler-setup --uninstall  Remove installed Tooler files, shortcuts, and PATH entry");
    println!("  tooler-setup --version    Show version number");
    println!("  tooler-setup --help       Show this help message");
}

fn run_uninstall(system: bool) -> i32 {
    print_banner();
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

fn run_install(system: bool, no_launch: bool) -> i32 {
    print_banner();
    let dir = install_dir(system);
    let target_exe = dir.join(EXE_NAME);
    let target_ico = dir.join(ICON_NAME);
    let target_ps1 = dir.join(PS1_NAME);

    println!("Install directory: {}\n", dir.display());

    if let Err(e) = fs::create_dir_all(&dir) {
        eprintln!("[ERROR] Failed to create install directory: {e}");
        return 1;
    }

    // 1. Copy/download tooler.exe
    print!("[1/4] Installing {EXE_NAME}... ");
    if let Some(local_exe) = find_local_file(EXE_NAME) {
        if let Err(e) = fs::copy(&local_exe, &target_exe) {
            println!("FAILED");
            eprintln!("[ERROR] Could not copy {}: {e}", local_exe.display());
            return 1;
        }
        println!("Done (local: {})", local_exe.display());
    } else {
        let url = format!("{GITHUB_RAW_BASE}/rust-binary/{EXE_NAME}");
        if let Err(e) = download_file(&url, &target_exe) {
            println!("FAILED");
            eprintln!("[ERROR] {e}");
            return 1;
        }
        println!("Done (downloaded)");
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

    println!("\n>>> SUCCESS: Tooler has been installed!");
    println!("  - Install Path: {}", dir.display());
    println!("  - Command:      Type 'tooler' in any new terminal or Win+R");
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
    let uninstall = lower.iter().any(|a| a == "--uninstall" || a == "--remove");

    let code = if uninstall {
        run_uninstall(system)
    } else {
        run_install(system, no_launch)
    };
    std::process::exit(code);
}
