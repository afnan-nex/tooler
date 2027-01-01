#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod exec;
mod sysinfo;

use catalog::{apps_categories, dev_categories, settings_items, tweak_items, Category, SettingItem, TweakItem};
use exec::{execute_action, run_upgrade_all, Action, PkgEngine};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::process::Command;
use std::ptr::{null, null_mut};
use sysinfo::{get_ram_stats, get_system_overview};
use windows_sys::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, InvalidateRect,
    RoundRect, SelectObject, SetBkMode, SetTextColor, CLEARTYPE_QUALITY, DEFAULT_CHARSET,
    DEFAULT_PITCH, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK,
    FF_DONTCARE, FW_BOLD, FW_NORMAL, FW_SEMIBOLD, HDC, HFONT, OUT_DEFAULT_PRECIS, PAINTSTRUCT,
    PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW, GetWindowTextW,
    LoadCursorW, LoadImageW, MessageBoxW, PostQuitMessage, RegisterClassW, SendMessageW, SetTimer,
    SetWindowPos, ShowWindow, TranslateMessage, CREATESTRUCTW, CW_USEDEFAULT, EN_CHANGE,
    ES_AUTOHSCROLL, GWLP_USERDATA, ICON_BIG, ICON_SMALL, IDC_ARROW, IMAGE_ICON, LR_DEFAULTSIZE,
    LR_LOADFROMFILE, MB_ICONINFORMATION, MB_OK, MSG, SWP_NOZORDER, SWP_SHOWWINDOW, SW_SHOW,
    WM_COMMAND, WM_CREATE, WM_CTLCOLOREDIT, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_SETFONT, WM_SETICON, WM_SIZE, WM_TIMER,
    WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW, WS_TABSTOP, WS_VISIBLE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, SetWindowLongPtrW};
const WM_MOUSELEAVE: u32 = 0x02A3;
const EM_SETCUEBANNER: u32 = 0x1501;
const SCROLLBAR_W: i32 = 10;

const VERSION: &str = "v3.7.1";
const LATEST_API_URL: &str = "https://api.github.com/repos/afnan-nex/tooler/releases/latest";
const LATEST_YML_URL: &str = "https://raw.githubusercontent.com/afnan-nex/tooler/main/latest.yml";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const WM_UPDATE_FOUND: u32 = 0x8001; // WM_APP + 1
const WM_SEARCH_ENTER: u32 = 0x8002; // WM_APP + 2
const HEADER_H: i32 = 64;
const FOOTER_H: i32 = 46;
const ID_SEARCH: usize = 1001;
const ID_TIMER_RAM: usize = 2001;
const ID_TIMER_SCROLL: usize = 2002;

// Convert RGB -> Win32 COLORREF (0x00BBGGRR)
const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

// Palette built around #FCCA12 (gold accent) and #45505B (slate steel)
const BG: COLORREF = rgb(0x16, 0x1A, 0x1E);
const HEADER_BG: COLORREF = rgb(0x1F, 0x25, 0x2B);
const CARD_BG: COLORREF = rgb(0x28, 0x2F, 0x36);
const BTN_BG: COLORREF = rgb(0x33, 0x3C, 0x45);
const BTN_HOVER: COLORREF = rgb(0x45, 0x50, 0x5B);
const BORDER: COLORREF = rgb(0x45, 0x50, 0x5B);
const ACCENT: COLORREF = rgb(0xFC, 0xCA, 0x12);
const SUCCESS: COLORREF = rgb(0xFC, 0xCA, 0x12);
const TEXT: COLORREF = rgb(0xEE, 0xF1, 0xF4);
const MUTED: COLORREF = rgb(0x98, 0xA4, 0xB0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Apps,
    Dev,
    Tweaks,
}

#[derive(Clone)]
enum HitAction {
    SwitchTab(ActiveTab),
    OpenSysInfo,
    ToggleSelectAll,
    ToggleAppCheck(usize, usize),
    ToggleDevCheck(usize, usize),
    RunItem { name: &'static str, action: Action },
    SetEngine(PkgEngine),
    UpgradeAll,
    RunSelected,
    TriggerUpdate,
}

#[derive(Clone)]
struct HitBox {
    rect: RECT,
    action: HitAction,
}

struct AppState {
    hwnd: HWND,
    search_hwnd: HWND,
    search_brush: isize,
    font_title: HFONT,
    font_card: HFONT,
    font_ui: HFONT,
    font_small: HFONT,
    tab: ActiveTab,
    engine: PkgEngine,
    beta: bool,
    search: String,
    status: String,
    update_available: Option<String>,
    progress: f32,
    ram_hud: String,
    scroll_y: i32,
    scroll_pos: f64,
    target_scroll_y: f64,
    scroll_animating: bool,
    content_h: i32,
    dragging_scroll: bool,
    drag_offset_y: i32,
    thumb_rect: RECT,
    dpi: u32,
    mouse_x: i32,
    mouse_y: i32,
    tracking_mouse: bool,
    apps: Vec<Category>,
    dev: Vec<Category>,
    tweaks: Vec<TweakItem>,
    settings: Vec<SettingItem>,
    checked_apps: Vec<(usize, usize)>,
    checked_dev: Vec<(usize, usize)>,
    select_all: bool,
    hits: Vec<HitBox>,
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn make_font(height: i32, weight: i32) -> HFONT {
    let face = to_wide("Segoe UI");
    unsafe {
        CreateFontW(
            -height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            0,
            CLEARTYPE_QUALITY as u32,
            (DEFAULT_PITCH | FF_DONTCARE) as u32,
            face.as_ptr(),
        )
    }
}

fn attach_parent_console() {
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn parse_semver(v: &str) -> (u32, u32, u32) {
    let mut parts = v.trim().trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

fn fetch_latest_yml() -> Option<(String, String)> {
    use std::os::windows::process::CommandExt;

    // 1. Primary: GitHub Releases API (instant, never CDN-cached for 5 minutes)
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
        .creation_flags(CREATE_NO_WINDOW)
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
                                "https://github.com/afnan-nex/tooler/releases/download/v{tag}/tooler.exe"
                            );
                            return Some((tag, url));
                        }
                    }
                }
            }
        }
    }

    // 2. Fallback: raw latest.yml manifest
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let url = format!("{LATEST_YML_URL}?v={ts}");
    let out = Command::new("curl.exe")
        .args([
            "-L",
            "-f",
            "-s",
            "-H",
            "Cache-Control: no-cache",
            "--max-time",
            "10",
            &url,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut ver = None;
    let mut tooler_url = String::from(
        "https://raw.githubusercontent.com/afnan-nex/tooler/main/rust-binary/tooler.exe",
    );
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("version:") {
            ver = Some(rest.trim().trim_start_matches('v').to_string());
        } else if let Some(rest) = t.strip_prefix("tooler_url:") {
            tooler_url = rest.trim().to_string();
        }
    }
    ver.map(|v| (v, tooler_url))
}

fn handle_cli_args(args: &[String]) -> Option<i32> {
    if args.len() <= 1 {
        return None;
    }
    match args[1].to_lowercase().as_str() {
        "--version" | "-v" | "/v" => {
            attach_parent_console();
            println!("Tooler (Rust) version {VERSION}");
            Some(0)
        }
        "--help" | "-h" | "/?" | "-help" => {
            attach_parent_console();
            println!("====================================================");
            println!("  Tooler {VERSION} (Rust) - Native Windows Utility & Tool Installer");
            println!("  by AFNAN (https://github.com/afnan-nex/tooler)");
            println!("====================================================\n");
            println!("Usage:");
            println!("  tooler           Launch native Rust Tooler GUI");
            println!("  tooler --setup   Launch tooler-setup.exe installer");
            println!("  tooler --update  Download latest tooler.ps1 helper from GitHub");
            println!("  tooler --beta    Launch Tooler in Beta mode");
            println!("  tooler --version Show version number");
            println!("  tooler --help    Show this help message");
            Some(0)
        }
        "--setup" | "-s" => {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    let setup = dir.join("tooler-setup.exe");
                    if setup.exists() {
                        let _ = Command::new(setup).spawn();
                        return Some(0);
                    }
                }
            }
            let _ = Command::new("tooler-setup.exe").spawn();
            Some(0)
        }
        "--update" | "-u" => {
            attach_parent_console();
            println!(">>> Checking latest.yml on GitHub (current: {VERSION})...");
            match fetch_latest_yml() {
                Some((remote_ver, _)) => {
                    println!(">>> Latest version: v{remote_ver}");
                    if parse_semver(&remote_ver) <= parse_semver(VERSION) {
                        println!(">>> Tooler is already up to date.");
                        return Some(0);
                    }
                    println!(">>> Updating Tooler to v{remote_ver}...");
                }
                None => {
                    println!(">>> Could not read latest.yml; attempting direct update...");
                }
            }
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    let setup = dir.join("tooler-setup.exe");
                    if setup.exists() {
                        let status = Command::new(setup).args(["--update"]).status();
                        return Some(if matches!(status, Ok(s) if s.success()) { 0 } else { 1 });
                    }
                }
            }
            // Fallback: invoke install.ps1 to download & run latest tooler-setup.exe
            let status = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-Command",
                    "irm https://raw.githubusercontent.com/afnan-nex/tooler/main/install.ps1 | iex",
                ])
                .status();
            Some(if matches!(status, Ok(s) if s.success()) { 0 } else { 1 })
        }
        _ => None,
    }
}

fn fill_rect(hdc: HDC, r: &RECT, color: COLORREF) {
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(hdc, r, brush);
        DeleteObject(brush as _);
    }
}

fn draw_round_box(hdc: HDC, r: &RECT, fill: COLORREF, border: COLORREF, radius: i32) {
    unsafe {
        let brush = CreateSolidBrush(fill);
        let pen = CreatePen(PS_SOLID, 1, border);
        let old_b = SelectObject(hdc, brush as _);
        let old_p = SelectObject(hdc, pen as _);
        RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
        SelectObject(hdc, old_b);
        SelectObject(hdc, old_p);
        DeleteObject(brush as _);
        DeleteObject(pen as _);
    }
}

fn draw_text(hdc: HDC, text: &str, r: &RECT, color: COLORREF, font: HFONT, flags: u32) {
    unsafe {
        SetBkMode(hdc, TRANSPARENT as i32);
        SetTextColor(hdc, color);
        let old_f = SelectObject(hdc, font as _);
        let mut wide = to_wide(text);
        let mut rect = *r;
        DrawTextW(hdc, wide.as_mut_ptr(), -1, &mut rect, flags);
        SelectObject(hdc, old_f);
    }
}

fn pt_in_rect(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay)).clamp(0.0, 1.0);
    let dx = pax - bax * h;
    let dy = pay - bay * h;
    (dx * dx + dy * dy).sqrt()
}

fn blend_rgb(bg: COLORREF, fg: COLORREF, a: f32) -> COLORREF {
    let a = a.clamp(0.0, 1.0);
    let br = (bg & 0xFF) as f32;
    let bgc = ((bg >> 8) & 0xFF) as f32;
    let bb = ((bg >> 16) & 0xFF) as f32;
    let fr = (fg & 0xFF) as f32;
    let fgc = ((fg >> 8) & 0xFF) as f32;
    let fb = ((fg >> 16) & 0xFF) as f32;
    let r = (br + (fr - br) * a).round() as u32;
    let g = (bgc + (fgc - bgc) * a).round() as u32;
    let b = (bb + (fb - bb) * a).round() as u32;
    r | (g << 8) | (b << 16)
}

/// Draws a silky-smooth antialiased circle with a bold rounded-cap up-arrow
/// using 4×4 supersampled SDF rendering (zero dependencies, zero jagged edges).
fn draw_update_arrow(
    hdc: HDC,
    r: &RECT,
    bg_color: COLORREF,
    circle_color: COLORREF,
    arrow_color: COLORREF,
) {
    let w = (r.right - r.left).max(1);
    let h = (r.bottom - r.top).max(1);
    let size = w.min(h) as f32;
    let half = size * 0.5;
    let cx = w as f32 * 0.5;
    let cy = h as f32 * 0.5;

    for py in 0..h {
        for px in 0..w {
            let mut cr = 0.0f32;
            let mut cg = 0.0f32;
            let mut cb = 0.0f32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let fx = (px as f32 + (sx as f32 + 0.5) * 0.25 - cx) / half;
                    let fy = (py as f32 + (sy as f32 + 0.5) * 0.25 - cy) / half;
                    let d_circle = (fx * fx + fy * fy).sqrt();
                    let col = if d_circle <= 0.96 {
                        let d_stem = sd_segment(fx, fy, 0.0, 0.45, 0.0, -0.34);
                        let d_left = sd_segment(fx, fy, 0.0, -0.36, -0.37, 0.02);
                        let d_right = sd_segment(fx, fy, 0.0, -0.36, 0.37, 0.02);
                        let d_arrow = d_stem.min(d_left).min(d_right);
                        if d_arrow <= 0.145 {
                            arrow_color
                        } else {
                            circle_color
                        }
                    } else {
                        bg_color
                    };
                    cr += (col & 0xFF) as f32;
                    cg += ((col >> 8) & 0xFF) as f32;
                    cb += ((col >> 16) & 0xFF) as f32;
                }
            }
            let out = ((cr / 16.0).round() as u32)
                | (((cg / 16.0).round() as u32) << 8)
                | (((cb / 16.0).round() as u32) << 16);
            unsafe {
                windows_sys::Win32::Graphics::Gdi::SetPixelV(hdc, r.left + px, r.top + py, out);
            }
        }
    }
}

/// Draws a crisp antialiased WhatsApp-style double tick (`✓✓`) using 4×4 supersampled SDF segments.
fn draw_double_tick(
    hdc: HDC,
    r: &RECT,
    bg_color: COLORREF,
    tick_color: COLORREF,
) {
    let w = (r.right - r.left).max(1);
    let h = (r.bottom - r.top).max(1);
    let cx = w as f32 * 0.5;
    let cy = h as f32 * 0.5;
    let scale = (h as f32) * 0.5;

    for py in 0..h {
        for px in 0..w {
            let mut cr = 0.0f32;
            let mut cg = 0.0f32;
            let mut cb = 0.0f32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let fx = (px as f32 + (sx as f32 + 0.5) * 0.25 - cx) / scale;
                    let fy = (py as f32 + (sy as f32 + 0.5) * 0.25 - cy) / scale;
                    // First checkmark (slightly left)
                    let d1a = sd_segment(fx, fy, -0.78, 0.04, -0.44, 0.40);
                    let d1b = sd_segment(fx, fy, -0.44, 0.40, 0.24, -0.38);
                    // Second checkmark (shifted right, WhatsApp style)
                    let d2a = sd_segment(fx, fy, -0.22, 0.04, 0.12, 0.40);
                    let d2b = sd_segment(fx, fy, 0.12, 0.40, 0.80, -0.38);
                    let d = d1a.min(d1b).min(d2a).min(d2b);
                    let col = if d <= 0.105 { tick_color } else { bg_color };
                    cr += (col & 0xFF) as f32;
                    cg += ((col >> 8) & 0xFF) as f32;
                    cb += ((col >> 16) & 0xFF) as f32;
                }
            }
            let out = ((cr / 16.0).round() as u32)
                | (((cg / 16.0).round() as u32) << 8)
                | (((cb / 16.0).round() as u32) << 16);
            unsafe {
                windows_sys::Win32::Graphics::Gdi::SetPixelV(hdc, r.left + px, r.top + py, out);
            }
        }
    }
}

impl AppState {
    fn new(hwnd: HWND, beta: bool) -> Self {
        let ram = get_ram_stats();
        let search_brush = unsafe { CreateSolidBrush(HEADER_BG) as isize };
        Self {
            hwnd,
            search_hwnd: null_mut(),
            search_brush,
            font_title: make_font(19, FW_BOLD as i32),
            font_card: make_font(13, FW_BOLD as i32),
            font_ui: make_font(12, FW_NORMAL as i32),
            font_small: make_font(10, FW_SEMIBOLD as i32),
            tab: ActiveTab::Apps,
            engine: PkgEngine::Choco,
            beta,
            search: String::new(),
            status: "Ready".to_string(),
            update_available: None,
            progress: 0.0,
            ram_hud: ram.hud_text(),
            scroll_y: 0,
            scroll_pos: 0.0,
            target_scroll_y: 0.0,
            scroll_animating: false,
            content_h: 0,
            dragging_scroll: false,
            drag_offset_y: 0,
            thumb_rect: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            dpi: 96,
            mouse_x: -1,
            mouse_y: -1,
            tracking_mouse: false,
            apps: apps_categories(),
            dev: dev_categories(),
            tweaks: tweak_items(),
            settings: settings_items(),
            checked_apps: Vec::new(),
            checked_dev: Vec::new(),
            select_all: false,
            hits: Vec::new(),
        }
    }

    fn query_lower(&self) -> String {
        self.search.trim().to_lowercase()
    }

    fn matches(&self, text: &str) -> bool {
        let q = self.query_lower();
        q.is_empty() || text.to_lowercase().contains(&q)
    }

    fn s(&self, px: i32) -> i32 {
        (px * self.dpi as i32 + 48) / 96
    }

    fn apply_dpi(&mut self, dpi: u32) {
        if dpi == 0 || dpi == self.dpi {
            return;
        }
        self.dpi = dpi;
        unsafe {
            DeleteObject(self.font_title as _);
            DeleteObject(self.font_card as _);
            DeleteObject(self.font_ui as _);
            DeleteObject(self.font_small as _);
        }
        self.font_title = make_font(self.s(19), FW_BOLD as i32);
        self.font_card = make_font(self.s(13), FW_BOLD as i32);
        self.font_ui = make_font(self.s(12), FW_NORMAL as i32);
        self.font_small = make_font(self.s(10), FW_SEMIBOLD as i32);
        if !self.search_hwnd.is_null() {
            unsafe {
                SendMessageW(self.search_hwnd, WM_SETFONT, self.font_ui as usize, 1);
            }
        }
    }

    fn header_h(&self) -> i32 {
        self.s(HEADER_H)
    }

    fn footer_h(&self) -> i32 {
        self.s(FOOTER_H)
    }

    fn clamp_scroll(&mut self, view_h: i32) {
        let max_scroll = (self.content_h - view_h).max(0);
        if self.scroll_y > max_scroll {
            self.scroll_y = max_scroll;
            self.scroll_pos = max_scroll as f64;
        }
        if self.scroll_y < 0 {
            self.scroll_y = 0;
            self.scroll_pos = 0.0;
        }
        if self.target_scroll_y > max_scroll as f64 {
            self.target_scroll_y = max_scroll as f64;
        }
        if self.target_scroll_y < 0.0 {
            self.target_scroll_y = 0.0;
        }
    }

    fn reset_scroll(&mut self) {
        self.scroll_y = 0;
        self.scroll_pos = 0.0;
        self.target_scroll_y = 0.0;
        self.scroll_animating = false;
    }

    fn start_scroll_timer(&mut self) {
        if !self.scroll_animating {
            self.scroll_animating = true;
            unsafe {
                SetTimer(self.hwnd, ID_TIMER_SCROLL, 16, None);
            }
        }
    }

    fn layout_search(&self, width: i32) {
        if !self.search_hwnd.is_null() {
            let sw = self.s(164);
            let sh = self.s(20);
            let sx = width - self.s(22) - sw;
            let sy = (self.header_h() - sh) / 2;
            unsafe {
                SetWindowPos(
                    self.search_hwnd,
                    null_mut(),
                    sx,
                    sy,
                    sw,
                    sh,
                    SWP_NOZORDER | SWP_SHOWWINDOW,
                );
            }
        }
    }

    fn run_selected(&mut self) {
        let mut jobs: Vec<(&'static str, Action)> = Vec::new();
        for (ci, cat) in self.apps.iter().enumerate() {
            for (ii, item) in cat.items.iter().enumerate() {
                if self.checked_apps.contains(&(ci, ii)) {
                    jobs.push((item.name, item.action.clone()));
                }
            }
        }
        for (ci, cat) in self.dev.iter().enumerate() {
            for (ii, item) in cat.items.iter().enumerate() {
                if self.checked_dev.contains(&(ci, ii)) {
                    jobs.push((item.name, item.action.clone()));
                }
            }
        }
        if jobs.is_empty() {
            self.status = "No items selected.".to_string();
            return;
        }
        let total = jobs.len();
        for (name, action) in jobs {
            let _ = execute_action(name, &action, self.engine);
        }
        self.checked_apps.clear();
        self.checked_dev.clear();
        self.select_all = false;
        self.progress = 1.0;
        self.status = format!("Launched {total} selected item(s).");
    }

    fn toggle_select_all(&mut self) {
        self.select_all = !self.select_all;
        match self.tab {
            ActiveTab::Apps => {
                if self.select_all {
                    for (ci, cat) in self.apps.iter().enumerate() {
                        for (ii, item) in cat.items.iter().enumerate() {
                            if (self.matches(item.name) || self.matches(cat.title))
                                && !self.checked_apps.contains(&(ci, ii))
                            {
                                self.checked_apps.push((ci, ii));
                            }
                        }
                    }
                } else {
                    self.checked_apps.clear();
                }
            }
            ActiveTab::Dev => {
                if self.select_all {
                    for (ci, cat) in self.dev.iter().enumerate() {
                        for (ii, item) in cat.items.iter().enumerate() {
                            if (self.matches(item.name) || self.matches(cat.title))
                                && !self.checked_dev.contains(&(ci, ii))
                            {
                                self.checked_dev.push((ci, ii));
                            }
                        }
                    }
                } else {
                    self.checked_dev.clear();
                }
            }
            ActiveTab::Tweaks => {}
        }
    }

    fn show_sysinfo(&self) {
        let info = get_system_overview();
        let body = format!(
            "Operating System: {}\nArchitecture: {}\nProcessor (CPU): {}\nCPU Threads: {}\nMemory (RAM): {}\nSystem Drive (C:): {}\nComputer & User: {}\nAdministrator Role: {}\nSystem Uptime: {}",
            info.os_name,
            info.architecture,
            info.cpu,
            info.cpu_threads,
            info.ram_summary,
            info.system_drive,
            info.host_and_user,
            info.is_admin,
            info.uptime
        );
        let wbody = to_wide(&body);
        let wtitle = to_wide("System Hardware & OS Overview");
        unsafe {
            MessageBoxW(self.hwnd, wbody.as_ptr(), wtitle.as_ptr(), MB_OK | MB_ICONINFORMATION);
        }
    }

    fn handle_click(&mut self, action: HitAction) {
        match action {
            HitAction::SwitchTab(t) => {
                self.tab = t;
                self.select_all = false;
                self.reset_scroll();
                if !self.search.is_empty() {
                    self.search.clear();
                    if !self.search_hwnd.is_null() {
                        let empty = to_wide("");
                        unsafe {
                            windows_sys::Win32::UI::WindowsAndMessaging::SetWindowTextW(
                                self.search_hwnd,
                                empty.as_ptr(),
                            );
                        }
                    }
                }
            }
            HitAction::OpenSysInfo => self.show_sysinfo(),
            HitAction::ToggleSelectAll => self.toggle_select_all(),
            HitAction::ToggleAppCheck(ci, ii) => {
                if let Some(pos) = self.checked_apps.iter().position(|x| *x == (ci, ii)) {
                    self.checked_apps.swap_remove(pos);
                } else {
                    self.checked_apps.push((ci, ii));
                }
            }
            HitAction::ToggleDevCheck(ci, ii) => {
                if let Some(pos) = self.checked_dev.iter().position(|x| *x == (ci, ii)) {
                    self.checked_dev.swap_remove(pos);
                } else {
                    self.checked_dev.push((ci, ii));
                }
            }
            HitAction::RunItem { name, action } => {
                self.status = execute_action(name, &action, self.engine);
                self.progress = 1.0;
            }
            HitAction::SetEngine(eng) => {
                self.engine = eng;
                self.status = format!("Package manager set to {}", eng.label());
            }
            HitAction::UpgradeAll => {
                self.status = run_upgrade_all(self.engine);
            }
            HitAction::RunSelected => {
                self.run_selected();
            }
            HitAction::TriggerUpdate => {
                self.trigger_update();
            }
        }
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }

    fn trigger_update(&mut self) {
        self.status = "Starting updater...".to_string();
        let spawned = if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let setup = dir.join("tooler-setup.exe");
                if setup.exists() {
                    Command::new(setup).args(["--update"]).spawn().is_ok()
                } else {
                    false
                }
            } else {
                false
            }
        } else {
            false
        };
        if !spawned {
            let _ = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-Command",
                    "irm https://raw.githubusercontent.com/afnan-nex/tooler/main/install.ps1 | iex",
                ])
                .spawn();
        }
        // Close this running instance immediately so the updater can replace tooler.exe cleanly
        unsafe {
            PostQuitMessage(0);
        }
    }

    fn single_search_match(&self) -> Option<(&'static str, Action)> {
        if self.query_lower().is_empty() {
            return None;
        }
        let mut found: Vec<(&'static str, Action)> = Vec::new();
        for cat in &self.apps {
            let cat_m = self.matches(cat.title);
            for item in &cat.items {
                if cat_m || self.matches(item.name) {
                    found.push((item.name, item.action.clone()));
                }
            }
        }
        for cat in &self.dev {
            let cat_m = self.matches(cat.title);
            for item in &cat.items {
                if cat_m || self.matches(item.name) {
                    found.push((item.name, item.action.clone()));
                }
            }
        }
        for tw in &self.tweaks {
            if self.matches(tw.name) || self.matches(tw.description) || self.matches(tw.category) {
                found.push((tw.name, tw.on.clone()));
            }
        }
        for st in &self.settings {
            if self.matches(st.name) {
                found.push((st.name, st.action.clone()));
            }
        }
        if found.len() == 1 {
            found.pop()
        } else {
            None
        }
    }

    fn paint(&mut self, hdc: HDC, w: i32, h: i32) {
        self.hits.clear();

        let header_h = self.header_h();
        let footer_h = self.footer_h();
        let sb_w = self.s(SCROLLBAR_W);
        let content_w = (w - sb_w).max(200);

        // Background
        let full = RECT { left: 0, top: 0, right: w, bottom: h };
        fill_rect(hdc, &full, BG);

        // 1. Scrollable content area
        let body_top = header_h;
        let body_bottom = h - footer_h;
        let view_h = (body_bottom - body_top).max(1);

        if !self.query_lower().is_empty() {
            self.paint_global_search(hdc, content_w, body_top, body_bottom);
        } else {
            match self.tab {
                ActiveTab::Apps => self.paint_columns(hdc, content_w, body_top, body_bottom, false),
                ActiveTab::Dev => self.paint_columns(hdc, content_w, body_top, body_bottom, true),
                ActiveTab::Tweaks => self.paint_tweaks(hdc, content_w, body_top, body_bottom),
            }
        }
        self.clamp_scroll(view_h);

        // Custom dark-theme vertical scrollbar
        let track_r = RECT { left: w - sb_w, top: body_top, right: w, bottom: body_bottom };
        fill_rect(hdc, &track_r, BG);
        if self.content_h > view_h {
            let track_h = view_h;
            let thumb_h = ((view_h as f64 / self.content_h as f64) * track_h as f64)
                .round()
                .max(self.s(28) as f64) as i32;
            let max_scroll = (self.content_h - view_h).max(1);
            let max_thumb_y = (track_h - thumb_h).max(1);
            let thumb_y = body_top + ((self.scroll_y as f64 / max_scroll as f64) * max_thumb_y as f64).round() as i32;
            let tr = RECT {
                left: w - sb_w + 2,
                top: thumb_y + 2,
                right: w - 2,
                bottom: (thumb_y + thumb_h - 2).min(body_bottom - 2),
            };
            self.thumb_rect = tr;
            let col = if self.dragging_scroll { ACCENT } else { BORDER };
            draw_round_box(hdc, &tr, col, col, self.s(4));
        } else {
            self.thumb_rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        }

        // 2. Header bar
        let header = RECT { left: 0, top: 0, right: w, bottom: header_h };
        fill_rect(hdc, &header, HEADER_BG);
        let hline = RECT { left: 0, top: header_h - 1, right: w, bottom: header_h };
        fill_rect(hdc, &hline, BORDER);

        let title = if self.beta { "Tooler Beta" } else { "Tooler" };
        let title_r = RECT { left: self.s(16), top: self.s(8), right: self.s(92), bottom: self.s(36) };
        draw_text(hdc, title, &title_r, ACCENT, self.font_title, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        // Subtle version badge right beside title
        let ver_r = RECT { left: self.s(76), top: self.s(15), right: self.s(122), bottom: self.s(33) };
        if !self.beta {
            draw_round_box(hdc, &ver_r, BG, BORDER, self.s(6));
            draw_text(hdc, VERSION, &ver_r, MUTED, self.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }

        let sub_r = RECT { left: self.s(16), top: self.s(38), right: w - self.s(380), bottom: self.s(58) };
        draw_text(
            hdc,
            "Check items for batch run   |   Click a button for immediate single execution",
            &sub_r,
            MUTED,
            self.font_small,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        // Segmented tabs
        let pill_x = self.s(128);
        let pill_r = RECT { left: pill_x, top: self.s(10), right: pill_x + self.s(216), bottom: self.s(38) };
        draw_round_box(hdc, &pill_r, BG, BORDER, self.s(16));
        for (i, (tab, label)) in [
            (ActiveTab::Apps, "Apps"),
            (ActiveTab::Dev, "Dev"),
            (ActiveTab::Tweaks, "Tweaks"),
        ]
        .iter()
        .enumerate()
        {
            let tx = pill_x + self.s(3) + (i as i32) * self.s(70);
            let tr = RECT { left: tx, top: self.s(13), right: tx + self.s(68), bottom: self.s(35) };
            let active = self.tab == *tab;
            let hov = self.hover_matches(&tr);
            if active {
                draw_round_box(hdc, &tr, ACCENT, ACCENT, self.s(14));
            } else if hov {
                draw_round_box(hdc, &tr, BTN_HOVER, BTN_HOVER, self.s(14));
            }
            let tc = if active { BG } else if hov { TEXT } else { MUTED };
            draw_text(hdc, label, &tr, tc, self.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            self.hits.push(HitBox { rect: tr, action: HitAction::SwitchTab(*tab) });
        }

        // RAM HUD pill
        let hud_r = RECT { left: pill_x + self.s(228), top: self.s(10), right: pill_x + self.s(376), bottom: self.s(38) };
        let hud_hover = self.hover_matches(&hud_r);
        draw_round_box(hdc, &hud_r, if hud_hover { BTN_HOVER } else { BG }, if hud_hover { ACCENT } else { BORDER }, self.s(16));
        let hud_txt = format!("RAM: {}", self.ram_hud);
        draw_text(hdc, &hud_txt, &hud_r, TEXT, self.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        self.hits.push(HitBox { rect: hud_r, action: HitAction::OpenSysInfo });

        // Smooth antialiased SDF circle + bold rounded-cap up-arrow matching RAM HUD pill height
        if self.update_available.is_some() {
            let h_sz = hud_r.bottom - hud_r.top;
            let upd_pill = RECT {
                left: hud_r.right + self.s(8),
                top: hud_r.top,
                right: hud_r.right + self.s(8) + h_sz,
                bottom: hud_r.bottom,
            };
            let hov = self.hover_matches(&upd_pill);
            let circle_col = if hov { blend_rgb(ACCENT, TEXT, 0.22) } else { ACCENT };
            draw_update_arrow(hdc, &upd_pill, HEADER_BG, circle_col, BG);
            self.hits.push(HitBox { rect: upd_pill, action: HitAction::TriggerUpdate });
        }

        // Crisp rounded border around native Search EDIT control
        let sbox_r = RECT {
            left: w - self.s(16) - self.s(176),
            top: (header_h - self.s(28)) / 2,
            right: w - self.s(16),
            bottom: (header_h + self.s(28)) / 2,
        };
        draw_round_box(hdc, &sbox_r, BG, BORDER, self.s(5));

        // WhatsApp-style double-tick Select All icon button (next to search box)
        if self.tab != ActiveTab::Tweaks {
            let sa_right = sbox_r.left - self.s(10);
            let sa_top = (header_h - self.s(28)) / 2;
            let sa_bot = (header_h + self.s(28)) / 2;
            let sa_r = RECT {
                left: sa_right - self.s(36),
                top: sa_top,
                right: sa_right,
                bottom: sa_bot,
            };
            let sa_hov = self.hover_matches(&sa_r);
            let sa_bg = if sa_hov { BTN_HOVER } else { HEADER_BG };
            let tick_col = if self.select_all {
                ACCENT
            } else if sa_hov {
                TEXT
            } else {
                MUTED
            };
            draw_round_box(hdc, &sa_r, sa_bg, if self.select_all { ACCENT } else { BORDER }, self.s(6));
            let inner = RECT {
                left: sa_r.left + self.s(3),
                top: sa_r.top + self.s(3),
                right: sa_r.right - self.s(3),
                bottom: sa_r.bottom - self.s(3),
            };
            draw_double_tick(hdc, &inner, sa_bg, tick_col);
            self.hits.push(HitBox { rect: sa_r, action: HitAction::ToggleSelectAll });
        }

        // 3. Footer bar
        let footer = RECT { left: 0, top: body_bottom, right: w, bottom: h };
        fill_rect(hdc, &footer, HEADER_BG);
        let fline = RECT { left: 0, top: body_bottom, right: w, bottom: body_bottom + 2 };
        fill_rect(hdc, &fline, BORDER);

        let total_tools: usize = self.apps.iter().map(|c| c.items.len()).sum::<usize>()
            + self.dev.iter().map(|c| c.items.len()).sum::<usize>();
        let selected_count = self.checked_apps.len() + self.checked_dev.len();
        let status_text = if selected_count > 0 {
            format!("{}   •   {} tools   •   {} selected", self.status, total_tools, selected_count)
        } else {
            format!("{}   •   {} tools", self.status, total_tools)
        };
        let st_r = RECT { left: self.s(14), top: body_bottom + self.s(6), right: w - self.s(415), bottom: h - self.s(8) };
        draw_text(hdc, &status_text, &st_r, MUTED, self.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

        // Run selected button
        let run_r = RECT { left: w - self.s(120), top: body_bottom + self.s(9), right: w - self.s(12), bottom: h - self.s(11) };
        let run_hov = self.hover_matches(&run_r);
        draw_round_box(hdc, &run_r, if run_hov { ACCENT } else { BTN_BG }, if run_hov { ACCENT } else { BORDER }, self.s(6));
        draw_text(hdc, "Run selected", &run_r, if run_hov { BG } else { TEXT }, self.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        self.hits.push(HitBox { rect: run_r, action: HitAction::RunSelected });

        // Update all button
        let upd_r = RECT { left: run_r.left - self.s(118), top: body_bottom + self.s(9), right: run_r.left - self.s(8), bottom: h - self.s(11) };
        let upd_hov = self.hover_matches(&upd_r);
        draw_round_box(hdc, &upd_r, if upd_hov { BTN_HOVER } else { BTN_BG }, if upd_hov { ACCENT } else { BORDER }, self.s(6));
        draw_text(hdc, self.engine.update_button_label(), &upd_r, TEXT, self.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        self.hits.push(HitBox { rect: upd_r, action: HitAction::UpgradeAll });

        // Engine pill
        let ep_r = RECT { left: upd_r.left - self.s(154), top: body_bottom + self.s(9), right: upd_r.left - self.s(10), bottom: h - self.s(11) };
        draw_round_box(hdc, &ep_r, BG, BORDER, self.s(14));
        for (i, eng) in [PkgEngine::Choco, PkgEngine::Winget].iter().enumerate() {
            let ex = ep_r.left + self.s(3) + (i as i32) * self.s(69);
            let er = RECT { left: ex, top: ep_r.top + self.s(3), right: ex + self.s(67), bottom: ep_r.bottom - self.s(3) };
            let active = self.engine == *eng;
            if active {
                draw_round_box(hdc, &er, ACCENT, ACCENT, self.s(12));
            }
            draw_text(hdc, eng.label(), &er, if active { BG } else { MUTED }, self.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            self.hits.push(HitBox { rect: er, action: HitAction::SetEngine(*eng) });
        }

        // Progress bar
        let pbar_h = self.s(4).max(3);
        let pbar_bg = RECT { left: 0, top: h - pbar_h, right: w, bottom: h };
        fill_rect(hdc, &pbar_bg, CARD_BG);
        if self.progress > 0.0 {
            let pw = ((w as f32) * self.progress.clamp(0.0, 1.0)) as i32;
            let pbar_fg = RECT { left: 0, top: h - pbar_h, right: pw, bottom: h };
            fill_rect(hdc, &pbar_fg, SUCCESS);
        }
    }

    fn hover_matches(&self, r: &RECT) -> bool {
        pt_in_rect(r, self.mouse_x, self.mouse_y)
    }

    fn paint_global_search(&mut self, hdc: HDC, w: i32, body_top: i32, body_bottom: i32) {
        let pad = 16;
        let card_w = (w - pad * 2).max(320);
        let q = self.query_lower();
        let mut y = 12;
        let mut any_match = false;

        // 1. Matching Apps & Dev items
        for (is_dev, section_label) in [(false, "Apps"), (true, "Dev")] {
            let cats: Vec<Category> = if is_dev { self.dev.clone() } else { self.apps.clone() };
            let mut rows: Vec<(usize, usize, &'static str, &'static str, Action)> = Vec::new();
            for (ci, cat) in cats.iter().enumerate() {
                let cm = cat.title.to_lowercase().contains(&q);
                for (ii, item) in cat.items.iter().enumerate() {
                    if cm || item.name.to_lowercase().contains(&q) {
                        rows.push((ci, ii, cat.title, item.name, item.action.clone()));
                    }
                }
            }
            if rows.is_empty() {
                continue;
            }
            any_match = true;
            let row_h = 30;
            let card_h = 34 + 10 + (rows.len() as i32) * row_h;
            let top = body_top + y - self.scroll_y;
            let bot = top + card_h;
            if bot >= body_top && top <= body_bottom {
                let cr = RECT { left: pad, top, right: pad + card_w, bottom: bot };
                draw_round_box(hdc, &cr, CARD_BG, BORDER, 8);
                let hr = RECT { left: pad + 1, top: top + 1, right: pad + card_w - 1, bottom: top + 30 };
                fill_rect(hdc, &hr, HEADER_BG);
                let ht = RECT { left: pad + 12, top, right: pad + card_w - 10, bottom: top + 30 };
                draw_text(hdc, section_label, &ht, ACCENT, self.font_card, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

                let mut ry = top + 36;
                for (ci, ii, cat_title, name, action) in &rows {
                    if ry + 26 >= body_top && ry <= body_bottom {
                        let checked = if is_dev {
                            self.checked_dev.contains(&(*ci, *ii))
                        } else {
                            self.checked_apps.contains(&(*ci, *ii))
                        };
                        let cb_r = RECT { left: pad + 10, top: ry, right: pad + 34, bottom: ry + 24 };
                        draw_round_box(hdc, &cb_r, if checked { ACCENT } else { BG }, if checked { ACCENT } else { BORDER }, 4);
                        self.hits.push(HitBox {
                            rect: cb_r,
                            action: if is_dev {
                                HitAction::ToggleDevCheck(*ci, *ii)
                            } else {
                                HitAction::ToggleAppCheck(*ci, *ii)
                            },
                        });

                        let btn_r = RECT { left: cb_r.right + 2, top: ry, right: pad + card_w - 180, bottom: ry + 24 };
                        let hov = self.hover_matches(&btn_r);
                        draw_round_box(hdc, &btn_r, if hov { BTN_HOVER } else { BTN_BG }, if hov { ACCENT } else { BORDER }, 4);
                        let bt = RECT { left: btn_r.left + 8, top: btn_r.top, right: btn_r.right - 6, bottom: btn_r.bottom };
                        draw_text(hdc, name, &bt, TEXT, self.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                        self.hits.push(HitBox {
                            rect: btn_r,
                            action: HitAction::RunItem { name, action: action.clone() },
                        });

                        let cat_r = RECT { left: btn_r.right + 10, top: ry, right: pad + card_w - 10, bottom: ry + 24 };
                        draw_text(hdc, cat_title, &cat_r, MUTED, self.font_small, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                    }
                    ry += row_h;
                }
            }
            y += card_h + 14;
        }

        // 2. Matching Tweaks
        let vis_tw: Vec<TweakItem> = self
            .tweaks
            .iter()
            .filter(|t| {
                t.name.to_lowercase().contains(&q)
                    || t.description.to_lowercase().contains(&q)
                    || t.category.to_lowercase().contains(&q)
            })
            .cloned()
            .collect();
        if !vis_tw.is_empty() {
            any_match = true;
            let row_h = 48;
            let card_h = 34 + 10 + (vis_tw.len() as i32) * row_h;
            let top = body_top + y - self.scroll_y;
            let bot = top + card_h;
            if bot >= body_top && top <= body_bottom {
                let cr = RECT { left: pad, top, right: pad + card_w, bottom: bot };
                draw_round_box(hdc, &cr, CARD_BG, BORDER, 8);
                let hr = RECT { left: pad + 1, top: top + 1, right: pad + card_w - 1, bottom: top + 30 };
                fill_rect(hdc, &hr, HEADER_BG);
                let ht = RECT { left: pad + 12, top, right: pad + card_w - 10, bottom: top + 30 };
                draw_text(hdc, "Tweaks", &ht, ACCENT, self.font_card, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

                let mut ry = top + 36;
                for tw in &vis_tw {
                    if ry + row_h >= body_top && ry <= body_bottom {
                        let tr = RECT { left: pad + 12, top: ry + 2, right: pad + card_w - 150, bottom: ry + 22 };
                        draw_text(hdc, tw.name, &tr, TEXT, self.font_card, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                        let dr = RECT { left: pad + 12, top: ry + 22, right: pad + card_w - 150, bottom: ry + 42 };
                        draw_text(hdc, tw.description, &dr, MUTED, self.font_small, DT_LEFT | DT_VCENTER | DT_WORDBREAK | DT_END_ELLIPSIS);

                        let run_r = RECT { left: pad + card_w - 68, top: ry + 10, right: pad + card_w - 12, bottom: ry + 34 };
                        let run_hov = self.hover_matches(&run_r);
                        draw_round_box(hdc, &run_r, ACCENT, if run_hov { TEXT } else { ACCENT }, 5);
                        draw_text(hdc, "Run", &run_r, BG, self.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                        self.hits.push(HitBox {
                            rect: run_r,
                            action: HitAction::RunItem { name: tw.name, action: tw.on.clone() },
                        });

                        if let Some(ref off) = tw.off {
                            let rev_r = RECT { left: run_r.left - 66, top: ry + 10, right: run_r.left - 8, bottom: ry + 34 };
                            let hov = self.hover_matches(&rev_r);
                            draw_round_box(hdc, &rev_r, if hov { BTN_HOVER } else { BTN_BG }, if hov { ACCENT } else { BORDER }, 5);
                            draw_text(hdc, "Revert", &rev_r, TEXT, self.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                            self.hits.push(HitBox {
                                rect: rev_r,
                                action: HitAction::RunItem { name: tw.name, action: off.clone() },
                            });
                        }

                        let sep = RECT { left: pad + 10, top: ry + row_h - 1, right: pad + card_w - 10, bottom: ry + row_h };
                        fill_rect(hdc, &sep, BORDER);
                    }
                    ry += row_h;
                }
            }
            y += card_h + 14;
        }

        // 3. Matching Settings
        let vis_s: Vec<SettingItem> = self
            .settings
            .iter()
            .filter(|s| s.name.to_lowercase().contains(&q) || "settings control panel".contains(&q))
            .cloned()
            .collect();
        if !vis_s.is_empty() {
            any_match = true;
            let row_h = 30;
            let card_h = 34 + 10 + (vis_s.len() as i32) * row_h;
            let top = body_top + y - self.scroll_y;
            let bot = top + card_h;
            if bot >= body_top && top <= body_bottom {
                let cr = RECT { left: pad, top, right: pad + card_w, bottom: bot };
                draw_round_box(hdc, &cr, CARD_BG, BORDER, 8);
                let hr = RECT { left: pad + 1, top: top + 1, right: pad + card_w - 1, bottom: top + 30 };
                fill_rect(hdc, &hr, HEADER_BG);
                let ht = RECT { left: pad + 12, top, right: pad + card_w - 10, bottom: top + 30 };
                draw_text(hdc, "Settings", &ht, ACCENT, self.font_card, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

                let mut sy = top + 36;
                for st in &vis_s {
                    let br = RECT { left: pad + 10, top: sy, right: pad + card_w - 10, bottom: sy + 25 };
                    if br.bottom >= body_top && br.top <= body_bottom {
                        let hov = self.hover_matches(&br);
                        draw_round_box(hdc, &br, if hov { BTN_HOVER } else { BTN_BG }, if hov { ACCENT } else { BORDER }, 4);
                        let bt = RECT { left: br.left + 8, top: br.top, right: br.right - 6, bottom: br.bottom };
                        draw_text(hdc, st.name, &bt, TEXT, self.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                        self.hits.push(HitBox {
                            rect: br,
                            action: HitAction::RunItem { name: st.name, action: st.action.clone() },
                        });
                    }
                    sy += row_h;
                }
            }
            y += card_h + 14;
        }

        if !any_match {
            let empty_r = RECT { left: pad, top: body_top + 48, right: pad + card_w, bottom: body_top + 88 };
            let msg = format!("No results found for \"{}\"", self.search.trim());
            draw_text(hdc, &msg, &empty_r, MUTED, self.font_card, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }

        self.content_h = y + 12;
    }

    fn paint_columns(&mut self, hdc: HDC, w: i32, body_top: i32, body_bottom: i32, is_dev: bool) {
        let pad = 12;
        let gap = 10;
        let cols = 5;
        let col_w = ((w - pad * 2 - gap * (cols - 1)) / cols).max(130);
        let q = self.query_lower();
        let cats: Vec<Category> = if is_dev { self.dev.clone() } else { self.apps.clone() };
        let mut max_y = 0;

        for col in 0..cols as usize {
            let x = pad + (col as i32) * (col_w + gap);
            let mut y = 12;

            for (ci, cat) in cats.iter().enumerate() {
                if cat.col != col {
                    continue;
                }
                let cat_matches = q.is_empty() || cat.title.to_lowercase().contains(&q);
                let vis: Vec<(usize, &catalog::ToolItem)> = cat
                    .items
                    .iter()
                    .enumerate()
                    .filter(|(_, it)| cat_matches || it.name.to_lowercase().contains(&q))
                    .collect();
                if vis.is_empty() {
                    continue;
                }

                let card_h = 32 + 10 + (vis.len() as i32) * 29;
                let top = body_top + y - self.scroll_y;
                let bot = top + card_h;

                if bot >= body_top && top <= body_bottom {
                    let card_r = RECT { left: x, top, right: x + col_w, bottom: bot };
                    draw_round_box(hdc, &card_r, CARD_BG, BORDER, 8);
                    let hdr_r = RECT { left: x + 1, top: top + 1, right: x + col_w - 1, bottom: top + 30 };
                    fill_rect(hdc, &hdr_r, HEADER_BG);
                    let hdr_txt = RECT { left: x + 10, top, right: x + col_w - 8, bottom: top + 30 };
                    draw_text(hdc, cat.title, &hdr_txt, ACCENT, self.font_card, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

                    let mut ry = top + 36;
                    for (ii, item) in &vis {
                        let checked = if is_dev {
                            self.checked_dev.contains(&(ci, *ii))
                        } else {
                            self.checked_apps.contains(&(ci, *ii))
                        };
                        let cb_r = RECT { left: x + 8, top: ry, right: x + 32, bottom: ry + 24 };
                        if ry + 24 >= body_top && ry <= body_bottom {
                            draw_round_box(hdc, &cb_r, if checked { ACCENT } else { BG }, if checked { ACCENT } else { BORDER }, 4);
                            self.hits.push(HitBox {
                                rect: cb_r,
                                action: if is_dev {
                                    HitAction::ToggleDevCheck(ci, *ii)
                                } else {
                                    HitAction::ToggleAppCheck(ci, *ii)
                                },
                            });

                            let btn_r = RECT { left: cb_r.right + 2, top: ry, right: x + col_w - 8, bottom: ry + 24 };
                            let hov = self.hover_matches(&btn_r);
                            draw_round_box(hdc, &btn_r, if hov { BTN_HOVER } else { BTN_BG }, if hov { ACCENT } else { BORDER }, 4);
                            let bt = RECT { left: btn_r.left + 8, top: btn_r.top, right: btn_r.right - 6, bottom: btn_r.bottom };
                            draw_text(hdc, item.name, &bt, TEXT, self.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                            self.hits.push(HitBox {
                                rect: btn_r,
                                action: HitAction::RunItem { name: item.name, action: item.action.clone() },
                            });
                        }
                        ry += 29;
                    }
                }
                y += card_h + 12;
            }
            if y > max_y {
                max_y = y;
            }
        }
        self.content_h = max_y + 12;
    }

    fn paint_tweaks(&mut self, hdc: HDC, w: i32, body_top: i32, body_bottom: i32) {
        let pad = 16;
        let gap = 16;
        let right_w = 300.min((w as f32 * 0.34) as i32);
        let left_w = (w - pad * 2 - gap - right_w).max(360);
        let q = self.query_lower();

        let mut ly = 12;
        for cat_name in ["System Tweaks", "Maintenance", "PowerShell Tweaks"] {
            let vis: Vec<TweakItem> = self
                .tweaks
                .iter()
                .filter(|t| {
                    t.category == cat_name
                        && (q.is_empty()
                            || t.name.to_lowercase().contains(&q)
                            || t.description.to_lowercase().contains(&q)
                            || cat_name.to_lowercase().contains(&q))
                })
                .cloned()
                .collect();
            if vis.is_empty() {
                continue;
            }

            let row_h = 48;
            let card_h = 34 + 10 + (vis.len() as i32) * row_h;
            let top = body_top + ly - self.scroll_y;
            let bot = top + card_h;
            if bot >= body_top && top <= body_bottom {
                let cr = RECT { left: pad, top, right: pad + left_w, bottom: bot };
                draw_round_box(hdc, &cr, CARD_BG, BORDER, 8);
                let hr = RECT { left: pad + 1, top: top + 1, right: pad + left_w - 1, bottom: top + 30 };
                fill_rect(hdc, &hr, HEADER_BG);
                let ht = RECT { left: pad + 12, top, right: pad + left_w - 10, bottom: top + 30 };
                draw_text(hdc, cat_name, &ht, ACCENT, self.font_card, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

                let mut ry = top + 36;
                for tw in &vis {
                    if ry + row_h >= body_top && ry <= body_bottom {
                        let tr = RECT { left: pad + 12, top: ry + 2, right: pad + left_w - 150, bottom: ry + 22 };
                        draw_text(hdc, tw.name, &tr, TEXT, self.font_card, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                        let dr = RECT { left: pad + 12, top: ry + 22, right: pad + left_w - 150, bottom: ry + 42 };
                        draw_text(hdc, tw.description, &dr, MUTED, self.font_small, DT_LEFT | DT_VCENTER | DT_WORDBREAK | DT_END_ELLIPSIS);

                        let run_r = RECT { left: pad + left_w - 68, top: ry + 10, right: pad + left_w - 12, bottom: ry + 34 };
                        let run_hov = self.hover_matches(&run_r);
                        draw_round_box(hdc, &run_r, ACCENT, if run_hov { TEXT } else { ACCENT }, 5);
                        draw_text(hdc, "Run", &run_r, BG, self.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                        self.hits.push(HitBox {
                            rect: run_r,
                            action: HitAction::RunItem { name: tw.name, action: tw.on.clone() },
                        });

                        if let Some(ref off) = tw.off {
                            let rev_r = RECT { left: run_r.left - 66, top: ry + 10, right: run_r.left - 8, bottom: ry + 34 };
                            let hov = self.hover_matches(&rev_r);
                            draw_round_box(hdc, &rev_r, if hov { BTN_HOVER } else { BTN_BG }, if hov { ACCENT } else { BORDER }, 5);
                            draw_text(hdc, "Revert", &rev_r, TEXT, self.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                            self.hits.push(HitBox {
                                rect: rev_r,
                                action: HitAction::RunItem { name: tw.name, action: off.clone() },
                            });
                        }

                        let sep = RECT { left: pad + 10, top: ry + row_h - 1, right: pad + left_w - 10, bottom: ry + row_h };
                        fill_rect(hdc, &sep, BORDER);
                    }
                    ry += row_h;
                }
            }
            ly += card_h + 14;
        }

        // Right column: Settings
        let rx = pad + left_w + gap;
        let vis_s: Vec<SettingItem> = self
            .settings
            .iter()
            .filter(|s| {
                q.is_empty()
                    || s.name.to_lowercase().contains(&q)
                    || "settings control panel".contains(&q)
            })
            .cloned()
            .collect();
        let mut ry_total = 12;
        if !vis_s.is_empty() {
            let card_h = 34 + 10 + (vis_s.len() as i32) * 30;
            let top = body_top + 12 - self.scroll_y;
            let bot = top + card_h;
            if bot >= body_top && top <= body_bottom {
                let cr = RECT { left: rx, top, right: rx + right_w, bottom: bot };
                draw_round_box(hdc, &cr, CARD_BG, BORDER, 8);
                let hr = RECT { left: rx + 1, top: top + 1, right: rx + right_w - 1, bottom: top + 30 };
                fill_rect(hdc, &hr, HEADER_BG);
                let ht = RECT { left: rx + 12, top, right: rx + right_w - 10, bottom: top + 30 };
                draw_text(hdc, "Settings", &ht, ACCENT, self.font_card, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

                let mut sy = top + 36;
                for st in &vis_s {
                    let br = RECT { left: rx + 10, top: sy, right: rx + right_w - 10, bottom: sy + 25 };
                    if br.bottom >= body_top && br.top <= body_bottom {
                        let hov = self.hover_matches(&br);
                        draw_round_box(hdc, &br, if hov { BTN_HOVER } else { BTN_BG }, if hov { ACCENT } else { BORDER }, 4);
                        let bt = RECT { left: br.left + 8, top: br.top, right: br.right - 6, bottom: br.bottom };
                        draw_text(hdc, st.name, &bt, TEXT, self.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                        self.hits.push(HitBox {
                            rect: br,
                            action: HitAction::RunItem { name: st.name, action: st.action.clone() },
                        });
                    }
                    sy += 30;
                }
            }
            ry_total = card_h + 24;
        }

        self.content_h = ly.max(ry_total) + 12;
    }
}

static mut ORIG_EDIT_PROC: isize = 0;

unsafe extern "system" fn search_edit_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_KEYDOWN && wparam == 0x0D {
        let parent = windows_sys::Win32::UI::WindowsAndMessaging::GetParent(hwnd);
        windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(parent, WM_SEARCH_ENTER, 0, 0);
        return 0;
    }
    let orig: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT> =
        std::mem::transmute(ORIG_EDIT_PROC);
    windows_sys::Win32::UI::WindowsAndMessaging::CallWindowProcW(orig, hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_CREATE {
        let cs = &*(lparam as *const CREATESTRUCTW);
        let state = cs.lpCreateParams as *mut AppState;
        (*state).hwnd = hwnd;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as isize);

        // Enable Windows 10/11 dark title bar
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const _ as _,
            std::mem::size_of::<i32>() as u32,
        );

        // Apply crisp monitor DPI scaling
        let dpi = GetDpiForWindow(hwnd);
        if dpi > 0 {
            (*state).apply_dpi(dpi);
        }

        // Set window icon (embedded resource ID 1, or Tooler.ico fallback)
        let hinst = GetModuleHandleW(null());
        let mut hicon = LoadImageW(hinst, 1 as *const u16, IMAGE_ICON, 0, 0, LR_DEFAULTSIZE);
        if hicon.is_null() {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    let ico = dir.join("Tooler.ico");
                    if ico.exists() {
                        let wico = to_wide(&ico.to_string_lossy());
                        hicon = LoadImageW(
                            null_mut(),
                            wico.as_ptr(),
                            IMAGE_ICON,
                            0,
                            0,
                            LR_LOADFROMFILE | LR_DEFAULTSIZE,
                        );
                    }
                }
            }
        }
        if !hicon.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, hicon as isize);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, hicon as isize);
        }

        // Dark brush for Search EDIT control matching our rounded search box (BG)
        DeleteObject((*state).search_brush as _);
        (*state).search_brush = CreateSolidBrush(BG) as isize;

        // Native search Edit control
        let cls = to_wide("EDIT");
        let empty = to_wide("");
        let edit = CreateWindowExW(
            0,
            cls.as_ptr(),
            empty.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            0,
            0,
            164,
            20,
            hwnd,
            ID_SEARCH as _,
            hinst,
            null(),
        );
        (*state).search_hwnd = edit;
        SendMessageW(edit, WM_SETFONT, (*state).font_ui as usize, 1);
        let cue = to_wide("Search...");
        SendMessageW(edit, EM_SETCUEBANNER, 1, cue.as_ptr() as isize);
        ORIG_EDIT_PROC = SetWindowLongPtrW(edit, -4 /* GWLP_WNDPROC */, search_edit_proc as *const () as isize);

        let mut rc: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut rc);
        (*state).layout_search(rc.right - rc.left);

        SetTimer(hwnd, ID_TIMER_RAM, 3000, None);

        // Background check against latest.yml for newer releases
        let hwnd_raw = hwnd as isize;
        std::thread::spawn(move || {
            if let Some((remote_ver, _)) = fetch_latest_yml() {
                if parse_semver(&remote_ver) > parse_semver(VERSION) {
                    let msg = Box::into_raw(Box::new(remote_ver));
                    unsafe {
                        windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                            hwnd_raw as HWND,
                            WM_UPDATE_FOUND,
                            0,
                            msg as isize,
                        );
                    }
                }
            }
        });
        return 0;
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;

    match msg {
        WM_ERASEBKGND => 1,
        WM_SIZE => {
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            state.layout_search(rc.right - rc.left);
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_CTLCOLOREDIT => {
            let hdc = wparam as HDC;
            SetTextColor(hdc, TEXT);
            windows_sys::Win32::Graphics::Gdi::SetBkColor(hdc, BG);
            state.search_brush
        }
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            let code = ((wparam >> 16) & 0xFFFF) as u32;
            if id == ID_SEARCH && code == EN_CHANGE {
                let mut buf = [0u16; 256];
                let len = GetWindowTextW(state.search_hwnd, buf.as_mut_ptr(), buf.len() as i32);
                state.search = String::from_utf16_lossy(&buf[..len.max(0) as usize]);
                state.reset_scroll();
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_TIMER => {
            if wparam == ID_TIMER_RAM {
                state.ram_hud = get_ram_stats().hud_text();
                let hud_area = RECT { left: state.s(340), top: 0, right: state.s(540), bottom: state.header_h() };
                InvalidateRect(hwnd, &hud_area, 0);
            } else if wparam == ID_TIMER_SCROLL {
                let diff = state.target_scroll_y - state.scroll_pos;
                if diff.abs() < 0.6 {
                    state.scroll_pos = state.target_scroll_y;
                    state.scroll_y = state.scroll_pos.round() as i32;
                    state.scroll_animating = false;
                    windows_sys::Win32::UI::WindowsAndMessaging::KillTimer(hwnd, ID_TIMER_SCROLL);
                } else {
                    state.scroll_pos += diff * 0.24;
                    state.scroll_y = state.scroll_pos.round() as i32;
                }
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_MOUSEMOVE => {
            if !state.tracking_mouse {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut tme);
                state.tracking_mouse = true;
            }
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            if state.dragging_scroll {
                let mut rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut rc);
                let h = rc.bottom - rc.top;
                let body_top = state.header_h();
                let view_h = (h - state.footer_h() - body_top).max(1);
                let thumb_h = (state.thumb_rect.bottom - state.thumb_rect.top).max(1);
                let max_thumb_y = (view_h - thumb_h).max(1);
                let max_scroll = (state.content_h - view_h).max(0);
                let rel = (y - state.drag_offset_y - body_top).clamp(0, max_thumb_y);
                let new_y = ((rel as f64 / max_thumb_y as f64) * max_scroll as f64).round();
                state.scroll_pos = new_y;
                state.target_scroll_y = new_y;
                state.scroll_y = new_y as i32;
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            state.mouse_x = x;
            state.mouse_y = y;
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_MOUSELEAVE => {
            state.tracking_mouse = false;
            state.mouse_x = -1;
            state.mouse_y = -1;
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_LBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            if pt_in_rect(&state.thumb_rect, x, y) {
                state.dragging_scroll = true;
                state.drag_offset_y = y - state.thumb_rect.top;
                SetCapture(hwnd);
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            if let Some(hit) = state.hits.iter().find(|h| pt_in_rect(&h.rect, x, y)).cloned() {
                state.handle_click(hit.action);
            }
            0
        }
        WM_LBUTTONUP => {
            if state.dragging_scroll {
                state.dragging_scroll = false;
                ReleaseCapture();
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) & 0xFFFF) as i16 as f64;
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let view_h = ((rc.bottom - rc.top) - state.header_h() - state.footer_h()).max(1);
            let max_scroll = (state.content_h - view_h).max(0) as f64;
            let step = (delta / 120.0) * state.s(96) as f64;
            state.target_scroll_y = (state.target_scroll_y - step).clamp(0.0, max_scroll);
            state.start_scroll_timer();
            0
        }
        WM_KEYDOWN => {
            if wparam == 0x0D && (!state.checked_apps.is_empty() || !state.checked_dev.is_empty()) {
                state.run_selected();
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let w = (rc.right - rc.left).max(1);
            let h = (rc.bottom - rc.top).max(1);

            let mem_dc = CreateCompatibleDC(hdc);
            let bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, bmp as _);

            state.paint(mem_dc, w, h);

            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(bmp as _);
            DeleteDC(mem_dc);
            EndPaint(hwnd, &ps);
            0
        }
        WM_UPDATE_FOUND => {
            if lparam != 0 {
                let ver = Box::from_raw(lparam as *mut String);
                state.status = format!("Update available: v{} — click ↑ above to update", *ver);
                state.update_available = Some(*ver);
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_SEARCH_ENTER => {
            if let Some((name, action)) = state.single_search_match() {
                state.status = execute_action(name, &action, state.engine);
                state.progress = 1.0;
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(code) = handle_cli_args(&args) {
        std::process::exit(code);
    }
    let beta = args.iter().any(|a| a.eq_ignore_ascii_case("--beta") || a.eq_ignore_ascii_case("-b"));

    unsafe {
        // Make process Per-Monitor DPI v2 aware so text and UI are razor-sharp
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let hinst: HINSTANCE = GetModuleHandleW(null());
        let cls_name = to_wide("ToolerRustWin32");
        let hicon = LoadImageW(hinst, 1 as *const u16, IMAGE_ICON, 0, 0, LR_DEFAULTSIZE);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst,
            hIcon: hicon as _,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: cls_name.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);

        let mut state = Box::new(AppState::new(null_mut(), beta));
        let title = if beta {
            to_wide("Tooler Beta  -  by AFNAN")
        } else {
            to_wide("Tooler  -  by AFNAN")
        };

        let hwnd = CreateWindowExW(
            0,
            cls_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1200,
            680,
            null_mut(),
            null_mut(),
            hinst,
            &mut *state as *mut AppState as _,
        );
        if hwnd.is_null() {
            return;
        }
        ShowWindow(hwnd, SW_SHOW);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
