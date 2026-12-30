use std::process::Command;

#[derive(Clone, Debug)]
pub struct RamStats {
    pub total_gb: f64,
    pub used_gb: f64,
    pub free_gb: f64,
    pub percent: u32,
}

impl RamStats {
    pub fn hud_text(&self) -> String {
        if self.total_gb <= 0.0 {
            "--".to_string()
        } else {
            format!("{:.1}/{:.1} GB ({}%)", self.used_gb, self.total_gb, self.percent)
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SystemOverview {
    pub os_name: String,
    pub architecture: String,
    pub cpu: String,
    pub cpu_threads: String,
    pub ram_summary: String,
    pub system_drive: String,
    pub host_and_user: String,
    pub is_admin: String,
    pub uptime: String,
}

pub fn get_ram_stats() -> RamStats {
    #[cfg(target_os = "windows")]
    unsafe {
        use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut status: MEMORYSTATUSEX = std::mem::zeroed();
        status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut status) != 0 {
            let gb = 1024.0 * 1024.0 * 1024.0;
            let total_gb = status.ullTotalPhys as f64 / gb;
            let free_gb = status.ullAvailPhys as f64 / gb;
            let used_gb = (total_gb - free_gb).max(0.0);
            let percent = status.dwMemoryLoad;
            return RamStats {
                total_gb,
                used_gb,
                free_gb,
                percent,
            };
        }
    }
    RamStats {
        total_gb: 0.0,
        used_gb: 0.0,
        free_gb: 0.0,
        percent: 0,
    }
}

fn run_ps_line(script: &str) -> String {
    let output = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script])
        .output();
    match output {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => "Unknown".to_string(),
    }
}

pub fn get_system_overview() -> SystemOverview {
    let ram = get_ram_stats();
    let ram_summary = if ram.total_gb > 0.0 {
        format!(
            "{:.1} / {:.1} GB ({}% used, {:.1} GB free)",
            ram.used_gb, ram.total_gb, ram.percent, ram.free_gb
        )
    } else {
        "Unknown".to_string()
    };

    let os_name = run_ps_line(
        "$os = Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue; if ($os) { \"$($os.Caption) (Build $($os.BuildNumber))\" } else { 'Windows' }",
    );
    let architecture = std::env::var("PROCESSOR_ARCHITECTURE").unwrap_or_else(|_| "x64".to_string());
    let cpu = run_ps_line(
        "((Get-CimInstance Win32_Processor -ErrorAction SilentlyContinue | Select-Object -First 1).Name) -replace '\\s+',' '",
    );
    let cpu_threads = format!(
        "{} Logical Cores / Threads",
        std::env::var("NUMBER_OF_PROCESSORS").unwrap_or_else(|_| "?".to_string())
    );
    let system_drive = run_ps_line(
        "$d = Get-PSDrive C -ErrorAction SilentlyContinue; if ($d) { \"$([Math]::Round($d.Free/1GB,1)) GB free of $([Math]::Round(($d.Used+$d.Free)/1GB,1)) GB\" } else { 'Unknown' }",
    );
    let computer = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Unknown".to_string());
    let user = std::env::var("USERNAME").unwrap_or_else(|_| "Unknown".to_string());
    let is_admin = run_ps_line(
        "if (([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { 'Administrator (Elevated)' } else { 'Standard User' }",
    );
    let uptime = run_ps_line(
        "$u = (Get-Date) - (Get-CimInstance Win32_OperatingSystem).LastBootUpTime; \"$($u.Days)d $($u.Hours)h $($u.Minutes)m\"",
    );

    SystemOverview {
        os_name,
        architecture,
        cpu,
        cpu_threads,
        ram_summary,
        system_drive,
        host_and_user: format!("{computer} \\ {user}"),
        is_admin,
        uptime,
    }
}
