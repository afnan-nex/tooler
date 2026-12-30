#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod exec;
mod sysinfo;

use catalog::{apps_categories, dev_categories, settings_items, tweak_items, Category, SettingItem, TweakItem};
use exec::{execute_action, open_url_or_shell, run_upgrade_all, Action, PkgEngine};
use std::collections::HashSet;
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
use windows_sys::Win32::UI::Controls::SetScrollInfo;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW, GetWindowTextW,
    LoadCursorW, MessageBoxW, PostQuitMessage, RegisterClassW, SetTimer,
    SetWindowPos, ShowWindow, TranslateMessage, CREATESTRUCTW, CW_USEDEFAULT, EN_CHANGE,
    ES_AUTOHSCROLL, GWLP_USERDATA, IDC_ARROW, MB_ICONINFORMATION, MB_OK, MSG, SB_BOTTOM,
    SB_LINEDOWN, SB_LINEUP, SB_PAGEDOWN, SB_PAGEUP, SB_THUMBPOSITION, SB_THUMBTRACK, SB_TOP,
    SB_VERT, SCROLLINFO, SIF_ALL, SWP_NOZORDER, SW_SHOW, WM_COMMAND, WM_CREATE, WM_CTLCOLOREDIT,
    WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_PAINT, WM_SIZE, WM_TIMER, WM_VSCROLL, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN,
    WS_OVERLAPPEDWINDOW, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};
const WM_MOUSELEAVE: u32 = 0x02A3;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, SetWindowLongPtrW};

const VERSION: &str = "v3.0.1";
const HEADER_H: i32 = 64;
const FOOTER_H: i32 = 46;
const ID_SEARCH: usize = 1001;
const ID_TIMER_RAM: usize = 2001;

// Convert RGB -> Win32 COLORREF (0x00BBGGRR)
const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

const BG: COLORREF = rgb(0x12, 0x12, 0x1C);
const HEADER_BG: COLORREF = rgb(0x18, 0x18, 0x26);
const CARD_BG: COLORREF = rgb(0x1E, 0x1E, 0x30);
const BTN_BG: COLORREF = rgb(0x2A, 0x2A, 0x44);
const BTN_HOVER: COLORREF = rgb(0x3C, 0x3C, 0x60);
const BORDER: COLORREF = rgb(0x30, 0x30, 0x4E);
const ACCENT: COLORREF = rgb(0x63, 0xB3, 0xED);
const SUCCESS: COLORREF = rgb(0x48, 0xC7, 0x8E);
const TEXT: COLORREF = rgb(0xDA, 0xDA, 0xE8);
const MUTED: COLORREF = rgb(0x78, 0x78, 0x9B);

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
    OpenGithub,
    ToggleAppCheck(usize, usize),
    ToggleDevCheck(usize, usize),
    RunItem { name: &'static str, action: Action },
    SetEngine(PkgEngine),
    UpgradeAll,
    RunSelected,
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
    progress: f32,
    ram_hud: String,
    scroll_y: i32,
    content_h: i32,
    hover_idx: Option<usize>,
    tracking_mouse: bool,
    apps: Vec<Category>,
    dev: Vec<Category>,
    tweaks: Vec<TweakItem>,
    settings: Vec<SettingItem>,
    checked_apps: HashSet<(usize, usize)>,
    checked_dev: HashSet<(usize, usize)>,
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
            println!(">>> Updating Tooler script helper from GitHub...");
            let dest = std::env::var("LOCALAPPDATA")
                .map(|p| std::path::PathBuf::from(p).join("Tooler").join("tooler.ps1"))
                .unwrap_or_else(|_| std::env::temp_dir().join("tooler.ps1"));
            if let Some(parent) = dest.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let status = Command::new("curl.exe")
                .args([
                    "-L",
                    "-s",
                    "-o",
                    &dest.to_string_lossy(),
                    "https://raw.githubusercontent.com/afnan-nex/tooler/main/previous-ps1-scripts/tooler.ps1",
                ])
                .status();
            match status {
                Ok(s) if s.success() => {
                    println!(">>> Updated: {}", dest.display());
                    Some(0)
                }
                _ => {
                    eprintln!("Error: Could not download update from GitHub.");
                    Some(1)
                }
            }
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
            progress: 0.0,
            ram_hud: ram.hud_text(),
            scroll_y: 0,
            content_h: 0,
            hover_idx: None,
            tracking_mouse: false,
            apps: apps_categories(),
            dev: dev_categories(),
            tweaks: tweak_items(),
            settings: settings_items(),
            checked_apps: HashSet::new(),
            checked_dev: HashSet::new(),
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

    fn update_scrollbar(&mut self, view_h: i32) {
        let max_scroll = (self.content_h - view_h).max(0);
        if self.scroll_y > max_scroll {
            self.scroll_y = max_scroll;
        }
        if self.scroll_y < 0 {
            self.scroll_y = 0;
        }
        let si = SCROLLINFO {
            cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
            fMask: SIF_ALL,
            nMin: 0,
            nMax: self.content_h.max(view_h),
            nPage: view_h.max(1) as u32,
            nPos: self.scroll_y,
            nTrackPos: 0,
        };
        unsafe {
            SetScrollInfo(self.hwnd, SB_VERT, &si, 1);
        }
    }

    fn layout_search(&self, width: i32) {
        if !self.search_hwnd.is_null() {
            let sw = 170;
            let sh = 26;
            let sx = width - 16 - sw;
            let sy = (HEADER_H - sh) / 2;
            unsafe {
                SetWindowPos(self.search_hwnd, null_mut(), sx, sy, sw, sh, SWP_NOZORDER);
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
                            if self.matches(item.name) || self.matches(cat.title) {
                                self.checked_apps.insert((ci, ii));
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
                            if self.matches(item.name) || self.matches(cat.title) {
                                self.checked_dev.insert((ci, ii));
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
                self.scroll_y = 0;
            }
            HitAction::OpenSysInfo => self.show_sysinfo(),
            HitAction::ToggleSelectAll => self.toggle_select_all(),
            HitAction::OpenGithub => {
                open_url_or_shell("https://github.com/afnan-nex", "");
                self.status = "Opened GitHub".to_string();
            }
            HitAction::ToggleAppCheck(ci, ii) => {
                if !self.checked_apps.remove(&(ci, ii)) {
                    self.checked_apps.insert((ci, ii));
                }
            }
            HitAction::ToggleDevCheck(ci, ii) => {
                if !self.checked_dev.remove(&(ci, ii)) {
                    self.checked_dev.insert((ci, ii));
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
        }
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }

    fn paint(&mut self, hdc: HDC, w: i32, h: i32) {
        self.hits.clear();

        // Background
        let full = RECT { left: 0, top: 0, right: w, bottom: h };
        fill_rect(hdc, &full, BG);

        // 1. Scrollable content area (drawn first so header/footer cleanly clip over it)
        let body_top = HEADER_H;
        let body_bottom = h - FOOTER_H;
        let view_h = (body_bottom - body_top).max(1);

        match self.tab {
            ActiveTab::Apps => self.paint_columns(hdc, w, body_top, body_bottom, false),
            ActiveTab::Dev => self.paint_columns(hdc, w, body_top, body_bottom, true),
            ActiveTab::Tweaks => self.paint_tweaks(hdc, w, body_top, body_bottom),
        }
        self.update_scrollbar(view_h);

        // 2. Header bar
        let header = RECT { left: 0, top: 0, right: w, bottom: HEADER_H };
        fill_rect(hdc, &header, HEADER_BG);
        let hline = RECT { left: 0, top: HEADER_H - 1, right: w, bottom: HEADER_H };
        fill_rect(hdc, &hline, BORDER);

        let title = if self.beta { "Tooler Beta" } else { "Tooler" };
        let title_r = RECT { left: 16, top: 8, right: 130, bottom: 36 };
        draw_text(hdc, title, &title_r, ACCENT, self.font_title, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        let sub_r = RECT { left: 16, top: 38, right: w - 380, bottom: 58 };
        draw_text(
            hdc,
            "Check items for batch run   |   Click a button for immediate single execution",
            &sub_r,
            MUTED,
            self.font_small,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        // Segmented tabs
        let pill_x = 128;
        let pill_r = RECT { left: pill_x, top: 10, right: pill_x + 216, bottom: 38 };
        draw_round_box(hdc, &pill_r, BG, BORDER, 16);
        for (i, (tab, label)) in [
            (ActiveTab::Apps, "Apps"),
            (ActiveTab::Dev, "Dev"),
            (ActiveTab::Tweaks, "Tweaks"),
        ]
        .iter()
        .enumerate()
        {
            let tx = pill_x + 3 + (i as i32) * 70;
            let tr = RECT { left: tx, top: 13, right: tx + 68, bottom: 35 };
            let active = self.tab == *tab;
            if active {
                draw_round_box(hdc, &tr, ACCENT, ACCENT, 14);
            }
            let tc = if active { BG } else { MUTED };
            draw_text(hdc, label, &tr, tc, self.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            self.hits.push(HitBox { rect: tr, action: HitAction::SwitchTab(*tab) });
        }

        // RAM HUD pill
        let hud_r = RECT { left: pill_x + 228, top: 10, right: pill_x + 372, bottom: 38 };
        let hud_hover = self.hover_matches(&hud_r);
        draw_round_box(hdc, &hud_r, if hud_hover { BTN_BG } else { BG }, BORDER, 16);
        let hud_txt = format!("RAM: {}", self.ram_hud);
        draw_text(hdc, &hud_txt, &hud_r, TEXT, self.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        self.hits.push(HitBox { rect: hud_r, action: HitAction::OpenSysInfo });

        // GitHub button (left of search box)
        let gh_right = w - 16 - 170 - 12;
        let gh_r = RECT { left: gh_right - 74, top: 19, right: gh_right, bottom: 45 };
        draw_round_box(hdc, &gh_r, if self.hover_matches(&gh_r) { BTN_HOVER } else { BTN_BG }, BORDER, 6);
        draw_text(hdc, "GitHub", &gh_r, TEXT, self.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        self.hits.push(HitBox { rect: gh_r, action: HitAction::OpenGithub });

        // Select All checkbox
        if self.tab != ActiveTab::Tweaks {
            let sa_right = gh_r.left - 14;
            let sa_r = RECT { left: sa_right - 88, top: 19, right: sa_right, bottom: 45 };
            let cb = RECT { left: sa_r.left, top: sa_r.top + 5, right: sa_r.left + 16, bottom: sa_r.top + 21 };
            draw_round_box(hdc, &cb, if self.select_all { ACCENT } else { BG }, if self.select_all { ACCENT } else { BORDER }, 4);
            if self.select_all {
                draw_text(hdc, "v", &cb, BG, self.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            }
            let lbl = RECT { left: cb.right + 6, top: sa_r.top, right: sa_r.right, bottom: sa_r.bottom };
            draw_text(hdc, "Select All", &lbl, TEXT, self.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            self.hits.push(HitBox { rect: sa_r, action: HitAction::ToggleSelectAll });
        }

        // 3. Footer bar
        let footer = RECT { left: 0, top: body_bottom, right: w, bottom: h };
        fill_rect(hdc, &footer, HEADER_BG);
        let fline = RECT { left: 0, top: body_bottom, right: w, bottom: body_bottom + 2 };
        fill_rect(hdc, &fline, BORDER);

        let st_r = RECT { left: 14, top: body_bottom + 6, right: w - 410, bottom: h - 10 };
        draw_text(hdc, &self.status, &st_r, MUTED, self.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

        // Run selected button
        let run_r = RECT { left: w - 118, top: body_bottom + 9, right: w - 12, bottom: h - 11 };
        draw_round_box(hdc, &run_r, if self.hover_matches(&run_r) { BTN_HOVER } else { BTN_BG }, BORDER, 6);
        draw_text(hdc, "Run selected", &run_r, TEXT, self.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        self.hits.push(HitBox { rect: run_r, action: HitAction::RunSelected });

        // Update all button
        let upd_r = RECT { left: run_r.left - 116, top: body_bottom + 9, right: run_r.left - 8, bottom: h - 11 };
        draw_round_box(hdc, &upd_r, if self.hover_matches(&upd_r) { BTN_HOVER } else { BTN_BG }, BORDER, 6);
        draw_text(hdc, self.engine.update_button_label(), &upd_r, TEXT, self.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        self.hits.push(HitBox { rect: upd_r, action: HitAction::UpgradeAll });

        // Engine pill
        let ep_r = RECT { left: upd_r.left - 154, top: body_bottom + 9, right: upd_r.left - 10, bottom: h - 11 };
        draw_round_box(hdc, &ep_r, BG, BORDER, 14);
        for (i, eng) in [PkgEngine::Choco, PkgEngine::Winget].iter().enumerate() {
            let ex = ep_r.left + 3 + (i as i32) * 69;
            let er = RECT { left: ex, top: ep_r.top + 3, right: ex + 67, bottom: ep_r.bottom - 3 };
            let active = self.engine == *eng;
            if active {
                draw_round_box(hdc, &er, ACCENT, ACCENT, 12);
            }
            draw_text(hdc, eng.label(), &er, if active { BG } else { MUTED }, self.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            self.hits.push(HitBox { rect: er, action: HitAction::SetEngine(*eng) });
        }

        // Progress bar
        let pbar_bg = RECT { left: 0, top: h - 4, right: w, bottom: h };
        fill_rect(hdc, &pbar_bg, CARD_BG);
        if self.progress > 0.0 {
            let pw = ((w as f32) * self.progress.clamp(0.0, 1.0)) as i32;
            let pbar_fg = RECT { left: 0, top: h - 4, right: pw, bottom: h };
            fill_rect(hdc, &pbar_fg, SUCCESS);
        }
    }

    fn hover_matches(&self, r: &RECT) -> bool {
        if let Some(idx) = self.hover_idx {
            if let Some(h) = self.hits.get(idx) {
                return h.rect.left == r.left && h.rect.top == r.top && h.rect.right == r.right && h.rect.bottom == r.bottom;
            }
        }
        false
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
                        let cb_r = RECT { left: x + 8, top: ry + 4, right: x + 24, bottom: ry + 20 };
                        if ry + 24 >= body_top && ry <= body_bottom {
                            draw_round_box(hdc, &cb_r, if checked { ACCENT } else { BG }, if checked { ACCENT } else { BORDER }, 4);
                            if checked {
                                draw_text(hdc, "v", &cb_r, BG, self.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                            }
                            self.hits.push(HitBox {
                                rect: cb_r,
                                action: if is_dev {
                                    HitAction::ToggleDevCheck(ci, *ii)
                                } else {
                                    HitAction::ToggleAppCheck(ci, *ii)
                                },
                            });

                            let btn_r = RECT { left: x + 30, top: ry, right: x + col_w - 8, bottom: ry + 24 };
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

                        let run_right = if tw.off.is_some() { pad + left_w - 76 } else { pad + left_w - 12 };
                        let run_r = RECT { left: run_right - 56, top: ry + 10, right: run_right, bottom: ry + 34 };
                        draw_round_box(hdc, &run_r, ACCENT, ACCENT, 5);
                        draw_text(hdc, "Run", &run_r, BG, self.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                        self.hits.push(HitBox {
                            rect: run_r,
                            action: HitAction::RunItem { name: tw.name, action: tw.on.clone() },
                        });

                        if let Some(ref off) = tw.off {
                            let rev_r = RECT { left: pad + left_w - 70, top: ry + 10, right: pad + left_w - 12, bottom: ry + 34 };
                            let hov = self.hover_matches(&rev_r);
                            draw_round_box(hdc, &rev_r, if hov { BTN_HOVER } else { BTN_BG }, BORDER, 5);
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
            .filter(|s| q.is_empty() || s.name.to_lowercase().contains(&q))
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

        // Native search Edit control
        let cls = to_wide("EDIT");
        let empty = to_wide("");
        let hinst = GetModuleHandleW(null());
        let edit = CreateWindowExW(
            0,
            cls.as_ptr(),
            empty.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            0,
            0,
            170,
            26,
            hwnd,
            ID_SEARCH as _,
            hinst,
            null(),
        );
        (*state).search_hwnd = edit;
        windows_sys::Win32::UI::WindowsAndMessaging::SendMessageW(
            edit,
            0x0030, // WM_SETFONT
            (*state).font_ui as usize,
            1,
        );
        // Set cue banner "Search..."
        let cue = to_wide("Search...");
        windows_sys::Win32::UI::WindowsAndMessaging::SendMessageW(
            edit,
            0x1501, // EM_SETCUEBANNER
            1,
            cue.as_ptr() as isize,
        );

        SetTimer(hwnd, ID_TIMER_RAM, 3000, None);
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
            windows_sys::Win32::Graphics::Gdi::SetBkColor(hdc, HEADER_BG);
            state.search_brush
        }
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            let code = ((wparam >> 16) & 0xFFFF) as u32;
            if id == ID_SEARCH && code == EN_CHANGE {
                let mut buf = [0u16; 256];
                let len = GetWindowTextW(state.search_hwnd, buf.as_mut_ptr(), buf.len() as i32);
                state.search = String::from_utf16_lossy(&buf[..len.max(0) as usize]);
                state.scroll_y = 0;
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_TIMER => {
            if wparam == ID_TIMER_RAM {
                state.ram_hud = get_ram_stats().hud_text();
                let hud_area = RECT { left: 340, top: 0, right: 540, bottom: HEADER_H };
                InvalidateRect(hwnd, &hud_area, 0);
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
            let new_hover = state.hits.iter().position(|h| pt_in_rect(&h.rect, x, y));
            if new_hover != state.hover_idx {
                state.hover_idx = new_hover;
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_MOUSELEAVE => {
            state.tracking_mouse = false;
            if state.hover_idx.take().is_some() {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            if let Some(hit) = state.hits.iter().find(|h| pt_in_rect(&h.rect, x, y)).cloned() {
                state.handle_click(hit.action);
            }
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) & 0xFFFF) as i16 as i32;
            state.scroll_y -= (delta / 120) * 48;
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_VSCROLL => {
            let req = (wparam & 0xFFFF) as i32;
            match req {
                SB_LINEUP => state.scroll_y -= 32,
                SB_LINEDOWN => state.scroll_y += 32,
                SB_PAGEUP => state.scroll_y -= 240,
                SB_PAGEDOWN => state.scroll_y += 240,
                SB_TOP => state.scroll_y = 0,
                SB_BOTTOM => state.scroll_y = state.content_h,
                SB_THUMBTRACK | SB_THUMBPOSITION => {
                    state.scroll_y = ((wparam >> 16) & 0xFFFF) as i16 as i32;
                }
                _ => {}
            }
            InvalidateRect(hwnd, null(), 0);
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
        let hinst: HINSTANCE = GetModuleHandleW(null());
        let cls_name = to_wide("ToolerRustWin32");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst,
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
            WS_OVERLAPPEDWINDOW | WS_VSCROLL | WS_CLIPCHILDREN,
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
