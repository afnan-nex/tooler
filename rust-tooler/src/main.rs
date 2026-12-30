#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod exec;
mod sysinfo;

use catalog::{apps_categories, dev_categories, settings_items, tweak_items, Category, SettingItem, TweakItem};
use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke, Vec2};
use exec::{execute_action, open_url_or_shell, run_upgrade_all, PkgEngine};
use std::collections::HashSet;
use std::process::Command;
use std::time::{Duration, Instant};
use sysinfo::{get_ram_stats, get_system_overview, SystemOverview};

const VERSION: &str = "v3.0.0";

// Palette matching tooler.ps1 XAML
const BG: Color32 = Color32::from_rgb(0x12, 0x12, 0x1C);
const HEADER_BG: Color32 = Color32::from_rgb(0x18, 0x18, 0x26);
const CARD_BG: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x30);
const BTN_BG: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x44);
const BTN_HOVER: Color32 = Color32::from_rgb(0x3C, 0x3C, 0x60);
const BORDER: Color32 = Color32::from_rgb(0x30, 0x30, 0x4E);
const ACCENT: Color32 = Color32::from_rgb(0x63, 0xB3, 0xED);
const SUCCESS: Color32 = Color32::from_rgb(0x48, 0xC7, 0x8E);
const TEXT: Color32 = Color32::from_rgb(0xDA, 0xDA, 0xE8);
const MUTED: Color32 = Color32::from_rgb(0x78, 0x78, 0x9B);

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Apps,
    Dev,
    Tweaks,
}

fn attach_parent_console() {
    #[cfg(target_os = "windows")]
    unsafe {
        use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn handle_cli_args(args: &[String]) -> Option<i32> {
    if args.len() <= 1 {
        return None;
    }
    let flag = args[1].to_lowercase();
    match flag.as_str() {
        "--version" | "-v" | "/v" => {
            attach_parent_console();
            println!("Tooler (Rust) version {VERSION}");
            Some(0)
        }
        "--help" | "-h" | "/?" | "-help" => {
            attach_parent_console();
            println!("====================================================");
            println!("  Tooler {VERSION} (Rust) - Modern Windows Utility & Tool Installer");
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
        "--beta" | "-b" => None,
        _ => None,
    }
}

struct ToolerApp {
    tab: ActiveTab,
    engine: PkgEngine,
    beta: bool,
    search: String,
    status: String,
    progress: f32,
    ram_hud: String,
    last_ram_poll: Instant,
    show_sysinfo: bool,
    sysinfo_data: Option<SystemOverview>,
    apps: Vec<Category>,
    dev: Vec<Category>,
    tweaks: Vec<TweakItem>,
    settings: Vec<SettingItem>,
    checked_apps: HashSet<(usize, usize)>,
    checked_dev: HashSet<(usize, usize)>,
    select_all: bool,
}

impl ToolerApp {
    fn new(cc: &eframe::CreationContext<'_>, beta: bool) -> Self {
        Self::configure_style(&cc.egui_ctx);
        let ram = get_ram_stats();
        Self {
            tab: ActiveTab::Apps,
            engine: PkgEngine::Choco,
            beta,
            search: String::new(),
            status: "Ready".to_string(),
            progress: 0.0,
            ram_hud: ram.hud_text(),
            last_ram_poll: Instant::now(),
            show_sysinfo: false,
            sysinfo_data: None,
            apps: apps_categories(),
            dev: dev_categories(),
            tweaks: tweak_items(),
            settings: settings_items(),
            checked_apps: HashSet::new(),
            checked_dev: HashSet::new(),
            select_all: false,
        }
    }

    fn configure_style(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG;
        visuals.window_fill = CARD_BG;
        visuals.window_stroke = Stroke::new(1.0, BORDER);
        visuals.override_text_color = Some(TEXT);
        visuals.widgets.noninteractive.bg_fill = CARD_BG;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        visuals.widgets.inactive.bg_fill = BTN_BG;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        visuals.widgets.hovered.bg_fill = BTN_HOVER;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        visuals.widgets.active.bg_fill = ACCENT;
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, BG);
        visuals.widgets.inactive.rounding = Rounding::same(4.0);
        visuals.widgets.hovered.rounding = Rounding::same(4.0);
        visuals.widgets.active.rounding = Rounding::same(4.0);
        visuals.selection.bg_fill = ACCENT;
        visuals.selection.stroke = Stroke::new(1.0, BG);
        ctx.set_visuals(visuals);
    }

    fn query_lower(&self) -> String {
        self.search.trim().to_lowercase()
    }

    fn matches(&self, text: &str) -> bool {
        let q = self.query_lower();
        q.is_empty() || text.to_lowercase().contains(&q)
    }

    fn run_selected(&mut self) {
        let mut jobs: Vec<(&'static str, exec::Action)> = Vec::new();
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

    fn single_search_match(&self) -> Option<(&'static str, exec::Action)> {
        if self.query_lower().is_empty() {
            return None;
        }
        let mut found: Vec<(&'static str, exec::Action)> = Vec::new();
        match self.tab {
            ActiveTab::Apps => {
                for cat in &self.apps {
                    for item in &cat.items {
                        if self.matches(item.name) {
                            found.push((item.name, item.action.clone()));
                        }
                    }
                }
            }
            ActiveTab::Dev => {
                for cat in &self.dev {
                    for item in &cat.items {
                        if self.matches(item.name) {
                            found.push((item.name, item.action.clone()));
                        }
                    }
                }
            }
            ActiveTab::Tweaks => {
                for tw in &self.tweaks {
                    if self.matches(tw.name) {
                        found.push((tw.name, tw.on.clone()));
                    }
                }
                for st in &self.settings {
                    if self.matches(st.name) {
                        found.push((st.name, st.action.clone()));
                    }
                }
            }
        }
        if found.len() == 1 {
            found.pop()
        } else {
            None
        }
    }

    fn render_header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("header")
            .exact_height(64.0)
            .frame(
                egui::Frame::none()
                    .fill(HEADER_BG)
                    .inner_margin(Margin::symmetric(14.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            let title = if self.beta { "Tooler Beta" } else { "Tooler" };
                            ui.label(RichText::new(title).size(19.0).strong().color(ACCENT));
                            ui.add_space(10.0);

                            // Segmented tab bar
                            egui::Frame::none()
                                .fill(BG)
                                .stroke(Stroke::new(1.0, BORDER))
                                .rounding(Rounding::same(14.0))
                                .inner_margin(Margin::symmetric(3.0, 2.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
                                        for (tab, label) in [
                                            (ActiveTab::Apps, "Apps"),
                                            (ActiveTab::Dev, "Dev"),
                                            (ActiveTab::Tweaks, "Tweaks"),
                                        ] {
                                            let selected = self.tab == tab;
                                            let btn = egui::Button::new(
                                                RichText::new(label)
                                                    .size(11.5)
                                                    .strong()
                                                    .color(if selected { BG } else { MUTED }),
                                            )
                                            .fill(if selected { ACCENT } else { Color32::TRANSPARENT })
                                            .stroke(Stroke::NONE)
                                            .rounding(Rounding::same(11.0))
                                            .min_size(Vec2::new(66.0, 22.0));
                                            if ui.add(btn).clicked() {
                                                self.tab = tab;
                                                self.select_all = false;
                                            }
                                        }
                                    });
                                });

                            ui.add_space(10.0);

                            // RAM HUD pill
                            let hud_btn = egui::Button::new(
                                RichText::new(format!("RAM: {}", self.ram_hud))
                                    .size(11.0)
                                    .strong()
                                    .color(TEXT),
                            )
                            .fill(BG)
                            .stroke(Stroke::new(1.0, BORDER))
                            .rounding(Rounding::same(14.0))
                            .min_size(Vec2::new(120.0, 24.0));
                            if ui
                                .add(hud_btn)
                                .on_hover_text("Click for System Hardware & OS Overview")
                                .clicked()
                            {
                                self.sysinfo_data = Some(get_system_overview());
                                self.show_sysinfo = true;
                            }
                        });

                        ui.label(
                            RichText::new(
                                "Check items for batch run   |   Click a button for immediate single execution",
                            )
                            .size(11.0)
                            .color(MUTED),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let search_resp = ui.add(
                            egui::TextEdit::singleline(&mut self.search)
                                .hint_text("Search...")
                                .desired_width(160.0),
                        );
                        if search_resp.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                        {
                            if let Some((name, action)) = self.single_search_match() {
                                self.status = execute_action(name, &action, self.engine);
                                self.progress = 1.0;
                            }
                        }

                        ui.add_space(8.0);
                        if ui
                            .add(egui::Button::new("GitHub").min_size(Vec2::new(76.0, 26.0)))
                            .clicked()
                        {
                            open_url_or_shell("https://github.com/afnan-nex", "");
                            self.status = "Opened GitHub".to_string();
                        }

                        ui.add_space(8.0);
                        if self.tab != ActiveTab::Tweaks {
                            if ui.checkbox(&mut self.select_all, "Select All").changed() {
                                self.toggle_select_all();
                            }
                        }
                    });
                });
            });
    }

    fn render_bottom(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("footer")
            .exact_height(46.0)
            .frame(
                egui::Frame::none()
                    .fill(HEADER_BG)
                    .stroke(Stroke::new(1.0, BORDER))
                    .inner_margin(Margin::symmetric(12.0, 6.0)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&self.status).size(12.0).color(MUTED));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Run selected").strong().color(TEXT),
                                    )
                                    .min_size(Vec2::new(105.0, 26.0)),
                                )
                                .clicked()
                            {
                                self.run_selected();
                            }

                            ui.add_space(6.0);
                            if ui
                                .add(
                                    egui::Button::new(self.engine.update_button_label())
                                        .min_size(Vec2::new(105.0, 26.0)),
                                )
                                .clicked()
                            {
                                self.status = run_upgrade_all(self.engine);
                            }

                            ui.add_space(8.0);
                            egui::Frame::none()
                                .fill(BG)
                                .stroke(Stroke::new(1.0, BORDER))
                                .rounding(Rounding::same(14.0))
                                .inner_margin(Margin::symmetric(3.0, 2.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
                                        for eng in [PkgEngine::Choco, PkgEngine::Winget] {
                                            let selected = self.engine == eng;
                                            let btn = egui::Button::new(
                                                RichText::new(eng.label())
                                                    .size(11.0)
                                                    .strong()
                                                    .color(if selected { BG } else { MUTED }),
                                            )
                                            .fill(if selected { ACCENT } else { Color32::TRANSPARENT })
                                            .stroke(Stroke::NONE)
                                            .rounding(Rounding::same(11.0))
                                            .min_size(Vec2::new(66.0, 22.0));
                                            if ui.add(btn).clicked() {
                                                self.engine = eng;
                                                self.status = format!(
                                                    "Package manager set to {}",
                                                    eng.label()
                                                );
                                            }
                                        }
                                    });
                                });
                        });
                    });

                    let bar = egui::ProgressBar::new(self.progress)
                        .desired_height(4.0)
                        .fill(SUCCESS);
                    ui.add(bar);
                });
            });
    }

    fn render_category_columns(
        ui: &mut egui::Ui,
        categories: &[Category],
        checked: &mut HashSet<(usize, usize)>,
        query: &str,
        engine: PkgEngine,
        status: &mut String,
        progress: &mut f32,
    ) {
        let q = query.trim().to_lowercase();
        let col_count = 5usize;
        let available = ui.available_width().max(800.0);
        let spacing = 10.0;
        let col_width = (available - spacing * (col_count as f32 - 1.0)) / col_count as f32;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = spacing;
            for col in 0..col_count {
                ui.allocate_ui_with_layout(
                    Vec2::new(col_width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        for (ci, cat) in categories.iter().enumerate() {
                            if cat.col != col {
                                continue;
                            }
                            let cat_matches = q.is_empty() || cat.title.to_lowercase().contains(&q);
                            let visible_items: Vec<(usize, &catalog::ToolItem)> = cat
                                .items
                                .iter()
                                .enumerate()
                                .filter(|(_, item)| {
                                    cat_matches || item.name.to_lowercase().contains(&q)
                                })
                                .collect();
                            if visible_items.is_empty() {
                                continue;
                            }

                            egui::Frame::none()
                                .fill(CARD_BG)
                                .stroke(Stroke::new(1.0, BORDER))
                                .rounding(Rounding::same(6.0))
                                .inner_margin(Margin::same(0.0))
                                .show(ui, |ui| {
                                    ui.set_width(col_width);
                                    egui::Frame::none()
                                        .fill(HEADER_BG)
                                        .rounding(Rounding {
                                            nw: 5.0,
                                            ne: 5.0,
                                            sw: 0.0,
                                            se: 0.0,
                                        })
                                        .inner_margin(Margin::symmetric(8.0, 6.0))
                                        .show(ui, |ui| {
                                            ui.set_width(col_width - 16.0);
                                            ui.label(
                                                RichText::new(cat.title)
                                                    .size(13.0)
                                                    .strong()
                                                    .color(ACCENT),
                                            );
                                        });

                                    egui::Frame::none()
                                        .inner_margin(Margin::same(8.0))
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing.y = 4.0;
                                            for (ii, item) in visible_items {
                                                ui.horizontal(|ui| {
                                                    let mut is_checked =
                                                        checked.contains(&(ci, ii));
                                                    if ui.checkbox(&mut is_checked, "").changed() {
                                                        if is_checked {
                                                            checked.insert((ci, ii));
                                                        } else {
                                                            checked.remove(&(ci, ii));
                                                        }
                                                    }
                                                    let btn_w = (col_width - 42.0).max(80.0);
                                                    let btn = egui::Button::new(
                                                        RichText::new(item.name)
                                                            .size(12.0)
                                                            .color(TEXT),
                                                    )
                                                    .min_size(Vec2::new(btn_w, 24.0));
                                                    if ui.add(btn).clicked() {
                                                        *status = execute_action(
                                                            item.name,
                                                            &item.action,
                                                            engine,
                                                        );
                                                        *progress = 1.0;
                                                    }
                                                });
                                            }
                                        });
                                });
                            ui.add_space(10.0);
                        }
                    },
                );
            }
        });
    }

    fn render_tweaks(&mut self, ui: &mut egui::Ui) {
        let q = self.query_lower();
        let total_w = ui.available_width().max(760.0);
        let right_w = 320.0_f32.min(total_w * 0.35);
        let left_w = (total_w - right_w - 18.0).max(400.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 18.0;

            // Left: System Tweaks, Maintenance, PowerShell Tweaks
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    for cat_name in ["System Tweaks", "Maintenance", "PowerShell Tweaks"] {
                        let visible: Vec<&TweakItem> = self
                            .tweaks
                            .iter()
                            .filter(|t| {
                                t.category == cat_name
                                    && (q.is_empty()
                                        || t.name.to_lowercase().contains(&q)
                                        || t.description.to_lowercase().contains(&q)
                                        || cat_name.to_lowercase().contains(&q))
                            })
                            .collect();
                        if visible.is_empty() {
                            continue;
                        }

                        egui::Frame::none()
                            .fill(CARD_BG)
                            .stroke(Stroke::new(1.0, BORDER))
                            .rounding(Rounding::same(6.0))
                            .show(ui, |ui| {
                                ui.set_width(left_w);
                                egui::Frame::none()
                                    .fill(HEADER_BG)
                                    .inner_margin(Margin::symmetric(10.0, 7.0))
                                    .show(ui, |ui| {
                                        ui.set_width(left_w - 20.0);
                                        ui.label(
                                            RichText::new(cat_name)
                                                .size(13.0)
                                                .strong()
                                                .color(ACCENT),
                                        );
                                    });
                                egui::Frame::none().inner_margin(Margin::same(10.0)).show(ui, |ui| {
                                    for tw in visible {
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.set_width((left_w - 175.0).max(200.0));
                                                ui.label(
                                                    RichText::new(tw.name)
                                                        .size(12.5)
                                                        .strong()
                                                        .color(TEXT),
                                                );
                                                ui.label(
                                                    RichText::new(tw.description)
                                                        .size(10.5)
                                                        .color(MUTED),
                                                );
                                            });
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if let Some(ref off) = tw.off {
                                                        if ui
                                                            .add(
                                                                egui::Button::new("Revert")
                                                                    .min_size(Vec2::new(62.0, 24.0)),
                                                            )
                                                            .clicked()
                                                        {
                                                            self.status = execute_action(
                                                                &format!("{} (Revert)", tw.name),
                                                                off,
                                                                self.engine,
                                                            );
                                                            self.progress = 1.0;
                                                        }
                                                    }
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                RichText::new("Run")
                                                                    .strong()
                                                                    .color(BG),
                                                            )
                                                            .fill(ACCENT)
                                                            .min_size(Vec2::new(58.0, 24.0)),
                                                        )
                                                        .clicked()
                                                    {
                                                        self.status = execute_action(
                                                            tw.name,
                                                            &tw.on,
                                                            self.engine,
                                                        );
                                                        self.progress = 1.0;
                                                    }
                                                },
                                            );
                                        });
                                        ui.add_space(6.0);
                                        ui.separator();
                                        ui.add_space(4.0);
                                    }
                                });
                            });
                        ui.add_space(12.0);
                    }
                },
            );

            // Right: Windows Settings / Control Panel
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let visible: Vec<&SettingItem> = self
                        .settings
                        .iter()
                        .filter(|s| q.is_empty() || s.name.to_lowercase().contains(&q))
                        .collect();
                    if !visible.is_empty() {
                        egui::Frame::none()
                            .fill(CARD_BG)
                            .stroke(Stroke::new(1.0, BORDER))
                            .rounding(Rounding::same(6.0))
                            .show(ui, |ui| {
                                ui.set_width(right_w);
                                egui::Frame::none()
                                    .fill(HEADER_BG)
                                    .inner_margin(Margin::symmetric(10.0, 7.0))
                                    .show(ui, |ui| {
                                        ui.set_width(right_w - 20.0);
                                        ui.label(
                                            RichText::new("Settings")
                                                .size(13.0)
                                                .strong()
                                                .color(ACCENT),
                                        );
                                    });
                                egui::Frame::none().inner_margin(Margin::same(10.0)).show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    for item in visible {
                                        if ui
                                            .add(
                                                egui::Button::new(item.name)
                                                    .min_size(Vec2::new(right_w - 20.0, 26.0)),
                                            )
                                            .clicked()
                                        {
                                            self.status = execute_action(
                                                item.name,
                                                &item.action,
                                                self.engine,
                                            );
                                            self.progress = 1.0;
                                        }
                                    }
                                });
                            });
                    }
                },
            );
        });
    }

    fn render_sysinfo_modal(&mut self, ctx: &egui::Context) {
        if !self.show_sysinfo {
            return;
        }
        let mut open = self.show_sysinfo;
        egui::Window::new("System Hardware & OS Overview")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .min_width(520.0)
            .show(ctx, |ui| {
                if let Some(ref info) = self.sysinfo_data {
                    egui::Grid::new("sysinfo_grid")
                        .num_columns(2)
                        .spacing([20.0, 8.0])
                        .show(ui, |ui| {
                            let rows = [
                                ("Operating System", info.os_name.as_str(), TEXT),
                                ("Architecture", info.architecture.as_str(), TEXT),
                                ("Processor (CPU)", info.cpu.as_str(), ACCENT),
                                ("CPU Threads", info.cpu_threads.as_str(), TEXT),
                                ("Memory (RAM)", info.ram_summary.as_str(), SUCCESS),
                                ("System Drive (C:)", info.system_drive.as_str(), TEXT),
                                ("Computer & User", info.host_and_user.as_str(), TEXT),
                                ("Administrator Role", info.is_admin.as_str(), Color32::from_rgb(0xFF, 0xD1, 0x66)),
                                ("System Uptime", info.uptime.as_str(), TEXT),
                            ];
                            for (label, val, color) in rows {
                                ui.label(RichText::new(label).color(MUTED).size(12.0));
                                ui.label(RichText::new(val).color(color).strong().size(12.0));
                                ui.end_row();
                            }
                        });
                }
            });
        self.show_sysinfo = open;
    }
}

impl eframe::App for ToolerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_ram_poll.elapsed() >= Duration::from_secs(3) {
            self.ram_hud = get_ram_stats().hud_text();
            self.last_ram_poll = Instant::now();
        }
        ctx.request_repaint_after(Duration::from_secs(3));

        // Pressing Enter with checked items runs them
        if ctx.input(|i| i.key_pressed(egui::Key::Enter))
            && (!self.checked_apps.is_empty() || !self.checked_dev.is_empty())
            && !ctx.wants_keyboard_input()
        {
            self.run_selected();
        }

        self.render_header(ctx);
        self.render_bottom(ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG).inner_margin(Margin::same(12.0)))
            .show(ctx, |ui| {
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    match self.tab {
                        ActiveTab::Apps => Self::render_category_columns(
                            ui,
                            &self.apps,
                            &mut self.checked_apps,
                            &self.search,
                            self.engine,
                            &mut self.status,
                            &mut self.progress,
                        ),
                        ActiveTab::Dev => Self::render_category_columns(
                            ui,
                            &self.dev,
                            &mut self.checked_dev,
                            &self.search,
                            self.engine,
                            &mut self.status,
                            &mut self.progress,
                        ),
                        ActiveTab::Tweaks => self.render_tweaks(ui),
                    }
                });
            });

        self.render_sysinfo_modal(ctx);
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(code) = handle_cli_args(&args) {
        std::process::exit(code);
    }
    let beta = args.iter().any(|a| a.eq_ignore_ascii_case("--beta") || a.eq_ignore_ascii_case("-b"));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Tooler  -  by AFNAN")
            .with_inner_size([1200.0, 680.0])
            .with_min_inner_size([820.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Tooler",
        options,
        Box::new(move |cc| Ok(Box::new(ToolerApp::new(cc, beta)))),
    )
}
