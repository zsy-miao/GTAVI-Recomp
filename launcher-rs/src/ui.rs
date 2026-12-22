use std::path::PathBuf;

use iced::{
    Alignment, ContentFit, Element, Length,
    widget::{
        Column, Row, Space, button, column, container, image, pick_list, row, scrollable, stack,
        text, text_input, toggler,
    },
};

use crate::{
    config::Config,
    game_settings::GameSettings,
    hardware::HardwareInfo,
    mods::{ModInventory, ModKind},
    runner::RunKind,
    theme,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Home,
    Mods,
    Settings,
    Logs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogFilter {
    All,
    WarnError,
    Shaders,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathField {
    LarpExe,
    GameDir,
    DataDir,
    CacheDir,
    ShaderReplace,
}

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub text: String,
    pub is_err: bool,
}

#[derive(Clone, Debug)]
pub enum Message {
    SelectTab(Tab),
    Launch(RunKind),
    StopRun,
    PollRunner,
    ToggleMod(PathBuf),
    RefreshMods,
    ToggleDisableNativeMods(bool),
    OpenFolder(PathBuf),
    // Paths
    BrowsePath(PathField),
    PickedPath(PathField, Option<PathBuf>),
    PathChanged(PathField, String),
    // Launch & Cal Memory options
    SetConsole(String),
    SetStreamBudget(String),
    SetCardBudget(String),
    SetKeptMips(String),
    SetAsyncCompute(bool),
    SetLazyPipelines(bool),
    SetVsync(bool),
    SetAllowTearing(bool),
    SetUltrawide(bool),
    SetRainFix(bool),
    SetSkipIntro(bool),
    SetPerfOverlay(bool),
    SetAutoMinimize(bool),
    SetCopySlabBudget(bool),
    SetCopySlabBins(bool),
    SetBudgetFit(bool),
    // Game settings.ini overrides
    SetGameSetting(&'static str, String),
    // Logs
    SetLogFilter(LogFilter),
    ClearLogs,
    CopyDiagnostics,
}

pub struct ViewState<'a> {
    pub tab: Tab,
    pub config: &'a Config,
    pub game_settings: &'a GameSettings,
    pub hardware: &'a HardwareInfo,
    pub mods: &'a ModInventory,
    pub running: Option<RunKind>,
    pub status_line: &'a str,
    pub notice: Option<&'a (String, bool)>,
    pub logs: &'a [LogEntry],
    pub log_filter: LogFilter,
    pub backdrop: &'a image::Handle,
    pub logo: &'a image::Handle,
    pub stream_budget_input: &'a str,
    pub card_budget_input: &'a str,
    pub kept_mips_input: &'a str,
}

pub fn view<'a>(state: &ViewState<'a>) -> Element<'a, Message> {
    let top_bar = view_top_bar(state);
    let body = match state.tab {
        Tab::Home => view_home(state),
        Tab::Mods => view_mods(state),
        Tab::Settings => view_settings(state),
        Tab::Logs => view_logs(state),
    };

    column![top_bar, container(body).padding(18).width(Length::Fill).height(Length::Fill)]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_top_bar<'a>(state: &ViewState<'a>) -> Element<'a, Message> {
    let brand = row![
        image(state.logo.clone()).width(28).height(28),
        text("Cal").size(20).color(theme::FG),
        container(text("v0.9.1 · PURE RUST").size(11).color(theme::FLAMINGO))
            .padding([3, 9])
            .style(theme::pill(theme::FLAMINGO)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let tabs = row![
        tab_btn("HOME", Tab::Home, state.tab),
        tab_btn("MODS", Tab::Mods, state.tab),
        tab_btn("SETTINGS", Tab::Settings, state.tab),
        tab_btn("LOGS", Tab::Logs, state.tab),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let (badge_label, badge_color) = match state.running {
        Some(RunKind::Play) => ("RUNNING", theme::OK),
        Some(RunKind::SafeMode) => ("SAFE MODE", theme::WARN),
        Some(RunKind::PrepareShaders) => ("PREPARING SHADERS", theme::CYAN),
        None if state.hardware.core_ok && state.hardware.game_ok => ("READY · 0 MB VRAM", theme::OK),
        None => ("SETUP NEEDED", theme::WARN),
    };

    let status_pill = container(text(badge_label).size(11).color(badge_color))
        .padding([5, 12])
        .style(theme::pill(badge_color));

    container(
        row![
            brand,
            Space::with_width(Length::Fill),
            tabs,
            Space::with_width(Length::Fill),
            status_pill,
        ]
        .align_y(Alignment::Center)
        .padding([12, 20]),
    )
    .width(Length::Fill)
    .style(theme::top_bar)
    .into()
}

fn tab_btn(label: &'static str, target: Tab, active: Tab) -> Element<'static, Message> {
    button(text(label).size(13))
        .padding([7, 16])
        .style(theme::tab_button(target == active))
        .on_press(Message::SelectTab(target))
        .into()
}

fn view_home<'a>(state: &ViewState<'a>) -> Element<'a, Message> {
    let hw = state.hardware;
    let vram_gb = hw.vram_mib as f64 / 1024.0;
    let ram_gb = hw.ram_total_mib as f64 / 1024.0;
    let hw_line = format!(
        "{} ({:.1} GB VRAM) · {:.0} GB RAM · {}T",
        hw.gpu_name, vram_gb, ram_gb, hw.logical_cores
    );

    let hero_bg = image(state.backdrop.clone())
        .width(Length::Fill)
        .height(Length::Fixed(185.0))
        .content_fit(ContentFit::Cover);

    let hero_fg = container(
        column![
            row![
                container(text("XBOX SERIES TRANSLATION").size(11).color(theme::CYAN))
                    .padding([4, 10])
                    .style(theme::pill(theme::CYAN)),
                Space::with_width(Length::Fill),
                container(text(hw_line).size(11).color(theme::FG))
                    .padding([4, 10])
                    .style(theme::pill(theme::FLAMINGO)),
            ],
            Space::with_height(Length::Fill),
            text("GRAND THEFT AUTO VI").size(30).color(theme::FG),
            text("Cal Runtime · Vice Midnight Edition · Low-RAM Pure Rust Launcher")
                .size(13)
                .color(theme::FG_MUTED),
        ]
        .spacing(6)
        .padding(18),
    )
    .width(Length::Fill)
    .height(Length::Fixed(185.0))
    .style(theme::hero_overlay);

    let hero = stack![hero_bg, hero_fg];

    // Action bar with generous spacing
    let is_running = state.running.is_some();
    let play_btn = if is_running {
        button(text("■   STOP").size(15))
            .padding([12, 28])
            .style(theme::danger_button)
            .on_press(Message::StopRun)
    } else {
        button(text("▶   PLAY GAME").size(15))
            .padding([12, 32])
            .style(theme::primary_button)
            .on_press(Message::Launch(RunKind::Play))
    };

    let mut prepare_btn = button(text("Prepare Shaders").size(14))
        .padding([12, 20])
        .style(theme::secondary_button);
    let mut safe_btn = button(text("Safe Mode").size(14))
        .padding([12, 20])
        .style(theme::secondary_button);
    if !is_running {
        prepare_btn = prepare_btn.on_press(Message::Launch(RunKind::PrepareShaders));
        safe_btn = safe_btn.on_press(Message::Launch(RunKind::SafeMode));
    }

    let actions = row![
        Space::with_width(Length::Fill),
        play_btn,
        prepare_btn,
        safe_btn,
        Space::with_width(Length::Fill),
    ]
    .spacing(14)
    .align_y(Alignment::Center);

    let status_text = if let Some((msg, is_err)) = state.notice {
        text(msg)
            .size(12)
            .color(if *is_err { theme::DANGER } else { theme::OK })
    } else {
        text(state.status_line).size(12).color(theme::FG_MUTED)
    };

    // 3 dashboard cards
    let setup_card = view_setup_card(state);
    let memory_card = view_memory_card(state);
    let activity_card = view_activity_card(state);

    let cards = row![setup_card, memory_card, activity_card]
        .spacing(14)
        .height(Length::Fill);

    column![
        hero,
        actions,
        container(status_text).center_x(Length::Fill),
        cards,
    ]
    .spacing(14)
    .into()
}

fn view_setup_card<'a>(state: &ViewState<'a>) -> Element<'a, Message> {
    let hw = state.hardware;
    let mut runtime_pills = Row::new().spacing(6);
    for rt in &hw.runtimes {
        let color = if rt.present { theme::OK } else { theme::DANGER };
        runtime_pills = runtime_pills.push(
            container(text(rt.name).size(10).color(color))
                .padding([3, 7])
                .style(theme::pill(color)),
        );
    }

    let active_mods = state.mods.items.iter().filter(|m| m.enabled).count();
    let vise_label = if hw.vise_ok {
        format!("VISE Ready ({active_mods} active)")
    } else {
        "VISE Not Found".to_owned()
    };

    container(
        column![
            text("SYSTEM & RUNTIMES").size(11).color(theme::FLAMINGO),
            status_row("cal.exe core", hw.core_ok),
            status_row("Game files", hw.game_ok),
            status_row("shader-replace", hw.shaders_ok),
            row![
                text("VISE Loader").size(12).color(theme::FG_MUTED),
                Space::with_width(Length::Fill),
                text(vise_label)
                    .size(12)
                    .color(if hw.vise_ok { theme::OK } else { theme::WARN }),
            ],
            Space::with_height(4),
            runtime_pills,
        ]
        .spacing(8)
        .padding(14),
    )
    .width(Length::FillPortion(1))
    .height(Length::Fill)
    .style(theme::card)
    .into()
}

fn view_memory_card<'a>(state: &ViewState<'a>) -> Element<'a, Message> {
    let cfg = state.config;
    let gs = state.game_settings;
    let m = &cfg.cal_memory;

    let slab_state = if m.copy_slab_budget && m.copy_slab_bins {
        "Budget + Bins ON"
    } else {
        "Custom"
    };

    container(
        column![
            text("CAL MEMORY & PROFILE").size(11).color(theme::FLAMINGO),
            kv_row("Console Mode", &cfg.launch.console),
            kv_row("Upscaler", &format!("{} ({})", gs.get("upscaler"), gs.get("upscaler_mode"))),
            kv_row("Frame Gen", &format!("{} ({})", gs.get("frame_generation"), gs.get("frame_generator"))),
            kv_row("Copy Slabs", slab_state),
            kv_row("Budget Fit", if m.budget_fit { "ON (+headroom)" } else { "OFF" }),
            kv_row(
                "Avail RAM",
                &format!("{:.1} GB free", state.hardware.ram_avail_mib as f64 / 1024.0),
            ),
        ]
        .spacing(8)
        .padding(14),
    )
    .width(Length::FillPortion(1))
    .height(Length::Fill)
    .style(theme::card)
    .into()
}

fn view_activity_card<'a>(state: &ViewState<'a>) -> Element<'a, Message> {
    let mut lines_col = Column::new().spacing(4);
    let tail_start = state.logs.len().saturating_sub(7);
    if state.logs.is_empty() {
        lines_col = lines_col.push(
            text("No runtime output yet. Click PLAY GAME or Prepare Shaders.")
                .size(12)
                .color(theme::FG_MUTED),
        );
    } else {
        for entry in &state.logs[tail_start..] {
            let color = if entry.is_err { theme::WARN } else { theme::FG_MUTED };
            lines_col = lines_col.push(text(&entry.text).size(11).color(color));
        }
    }

    container(
        column![
            row![
                text("LATEST ACTIVITY").size(11).color(theme::FLAMINGO),
                Space::with_width(Length::Fill),
                button(text("All Logs →").size(11))
                    .padding([3, 8])
                    .style(theme::secondary_button)
                    .on_press(Message::SelectTab(Tab::Logs)),
            ]
            .align_y(Alignment::Center),
            scrollable(lines_col).style(theme::scroll_style).height(Length::Fill),
        ]
        .spacing(8)
        .padding(14),
    )
    .width(Length::FillPortion(1))
    .height(Length::Fill)
    .style(theme::card)
    .into()
}

fn view_mods<'a>(state: &ViewState<'a>) -> Element<'a, Message> {
    let inv = state.mods;
    let header = container(
        row![
            column![
                text("MODS & VISE PLUGINS").size(16).color(theme::FG),
                text(if inv.vise_installed {
                    "VISE loader detected (vise_core.dll + ViceHook.dll)"
                } else {
                    "VISE loader not detected beside cal.exe"
                })
                .size(12)
                .color(if inv.vise_installed { theme::OK } else { theme::WARN }),
            ]
            .spacing(3),
            Space::with_width(Length::Fill),
            toggler(state.config.launch.disable_native_mods)
                .label("Disable All Native Mods")
                .on_toggle(Message::ToggleDisableNativeMods),
            button(text("Plugins Folder").size(12))
                .padding([7, 12])
                .style(theme::secondary_button)
                .on_press(Message::OpenFolder(inv.plugins_dir.clone())),
            button(text("Refresh").size(12))
                .padding([7, 12])
                .style(theme::secondary_button)
                .on_press(Message::RefreshMods),
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .padding(14),
    )
    .width(Length::Fill)
    .style(theme::card);

    let mut list = Column::new().spacing(8);
    if inv.items.is_empty() {
        list = list.push(
            container(
                text("No .asi plugins, .luau scripts, or native mods found.")
                    .size(13)
                    .color(theme::FG_MUTED),
            )
            .padding(20)
            .width(Length::Fill)
            .style(theme::card),
        );
    } else {
        for item in &inv.items {
            let kind_badge = match item.kind {
                ModKind::VisePlugin => "VISE Plugin",
                ModKind::ViseScript => "VISE Script",
                ModKind::NativeMod => "Native Mod",
            };
            let size_kb = (item.size_bytes as f64 / 1024.0).max(1.0);
            let sub = match item.note {
                Some(note) => format!("{kind_badge} · {size_kb:.0} KB · {note}"),
                None => format!("{kind_badge} · {size_kb:.0} KB"),
            };
            let toggle_btn = if item.enabled {
                button(text("Enabled").size(12))
                    .padding([6, 14])
                    .style(theme::primary_button)
                    .on_press(Message::ToggleMod(item.path.clone()))
            } else {
                button(text("Disabled").size(12))
                    .padding([6, 14])
                    .style(theme::secondary_button)
                    .on_press(Message::ToggleMod(item.path.clone()))
            };

            let card_style = if item.note.is_some() {
                theme::card_highlight
            } else {
                theme::card
            };

            list = list.push(
                container(
                    row![
                        column![
                            text(&item.name).size(14).color(theme::FG),
                            text(sub).size(11).color(theme::FG_MUTED),
                        ]
                        .spacing(2),
                        Space::with_width(Length::Fill),
                        toggle_btn,
                    ]
                    .align_y(Alignment::Center)
                    .padding([10, 14]),
                )
                .width(Length::Fill)
                .style(card_style),
            );
        }
    }

    column![
        header,
        scrollable(list).style(theme::scroll_style).height(Length::Fill),
    ]
    .spacing(12)
    .into()
}

fn view_settings<'a>(state: &ViewState<'a>) -> Element<'a, Message> {
    let cfg = state.config;
    let gs = state.game_settings;

    let paths_section = container(
        column![
            text("PATHS & FOLDERS").size(12).color(theme::FLAMINGO),
            path_row("Cal Core (cal.exe)", PathField::LarpExe, &cfg.paths.larp_exe),
            path_row("Game Folder", PathField::GameDir, &cfg.paths.game_dir),
            path_row("Data / Saves Folder", PathField::DataDir, &cfg.paths.data_dir),
            path_row("Shader Cache Folder", PathField::CacheDir, &cfg.paths.cache_dir),
            path_row("Shader-Replace Folder", PathField::ShaderReplace, &cfg.paths.shader_replace),
        ]
        .spacing(10)
        .padding(16),
    )
    .width(Length::Fill)
    .style(theme::card);

    let graphics_section = container(
        column![
            text("DISPLAY & GRAPHICS (settings.ini + Launch)").size(12).color(theme::FLAMINGO),
            row![
                pick_row("Console Target", &cfg.launch.console, &["series-s", "series-x"], Message::SetConsole),
                pick_row("Display Mode", gs.get("display_mode"), &["default", "borderless", "fullscreen", "windowed"], |v| Message::SetGameSetting("display_mode", v)),
            ]
            .spacing(16),
            row![
                pick_row("Upscaler", gs.get("upscaler"), &["default", "dlss", "fsr", "xess", "off"], |v| Message::SetGameSetting("upscaler", v)),
                pick_row("Upscaler Quality", gs.get("upscaler_mode"), &["default", "dlaa", "quality", "balanced", "performance", "ultra_performance"], |v| Message::SetGameSetting("upscaler_mode", v)),
            ]
            .spacing(16),
            row![
                pick_row("Frame Generation", gs.get("frame_generation"), &["default", "off", "2x", "3x", "4x"], |v| Message::SetGameSetting("frame_generation", v)),
                pick_row("Frame Generator", gs.get("frame_generator"), &["default", "dlss", "fsr", "xess"], |v| Message::SetGameSetting("frame_generator", v)),
            ]
            .spacing(16),
            row![
                pick_row("Frame Rate Cap", gs.get("frame_rate"), &["default", "30", "40", "60", "90", "120", "unlimited"], |v| Message::SetGameSetting("frame_rate", v)),
                pick_row("Texture Detail", gs.get("texture_detail"), &["default", "full", "high", "medium"], |v| Message::SetGameSetting("texture_detail", v)),
            ]
            .spacing(16),
            row![
                pick_row("NVIDIA Reflex", gs.get("reflex"), &["default", "off", "on", "boost"], |v| Message::SetGameSetting("reflex", v)),
                pick_row("Crowd Density", gs.get("crowd_density"), &["default", "100%", "75%", "50%", "25%"], |v| Message::SetGameSetting("crowd_density", v)),
            ]
            .spacing(16),
            row![
                pick_row("Traffic Density", gs.get("traffic_density"), &["default", "100%", "75%", "50%", "25%"], |v| Message::SetGameSetting("traffic_density", v)),
                pick_row("Motion Blur", gs.get("motion_blur"), &["default", "off", "on"], |v| Message::SetGameSetting("motion_blur", v)),
            ]
            .spacing(16),
            row![
                toggler(cfg.launch.vsync).label("VSync").on_toggle(Message::SetVsync),
                toggler(cfg.launch.allow_tearing).label("Allow Tearing").on_toggle(Message::SetAllowTearing),
                toggler(cfg.launch.ultrawide).label("Ultrawide").on_toggle(Message::SetUltrawide),
                toggler(cfg.launch.rain_fix).label("Rain Fix").on_toggle(Message::SetRainFix),
                toggler(cfg.launch.skip_intro).label("Skip Intro").on_toggle(Message::SetSkipIntro),
                toggler(cfg.launch.perf_overlay).label("Perf Overlay").on_toggle(Message::SetPerfOverlay),
            ]
            .spacing(18),
        ]
        .spacing(12)
        .padding(16),
    )
    .width(Length::Fill)
    .style(theme::card);

    let memory_section = container(
        column![
            text("CAL MEMORY & VRAM ENGINE (8 GB / 16 GB Tuning)").size(12).color(theme::FLAMINGO),
            row![
                num_input_row("Stream Budget (MB)", state.stream_budget_input, "Auto", Message::SetStreamBudget),
                num_input_row("Card VRAM Budget (MB)", state.card_budget_input, "Auto", Message::SetCardBudget),
                num_input_row("Kept Mips (MB)", state.kept_mips_input, "Auto", Message::SetKeptMips),
            ]
            .spacing(14),
            row![
                toggler(cfg.cal_memory.copy_slab_budget).label("Copy Slab Budget Gate").on_toggle(Message::SetCopySlabBudget),
                toggler(cfg.cal_memory.copy_slab_bins).label("Copy Slab Bins").on_toggle(Message::SetCopySlabBins),
                toggler(cfg.cal_memory.budget_fit).label("Budget Fit (+Headroom)").on_toggle(Message::SetBudgetFit),
            ]
            .spacing(20),
            row![
                toggler(cfg.launch.async_compute).label("Async Compute").on_toggle(Message::SetAsyncCompute),
                toggler(cfg.launch.lazy_pipelines).label("Lazy Pipelines").on_toggle(Message::SetLazyPipelines),
                toggler(cfg.launch.auto_minimize).label("Auto-Minimize on Play").on_toggle(Message::SetAutoMinimize),
            ]
            .spacing(20),
        ]
        .spacing(12)
        .padding(16),
    )
    .width(Length::Fill)
    .style(theme::card);

    scrollable(column![paths_section, graphics_section, memory_section].spacing(14))
        .style(theme::scroll_style)
        .height(Length::Fill)
        .into()
}

fn view_logs<'a>(state: &ViewState<'a>) -> Element<'a, Message> {
    let logs_dir = state
        .config
        .runtime_root(&PathBuf::from("."))
        .join("logs");

    let toolbar = row![
        filter_btn("All", LogFilter::All, state.log_filter),
        filter_btn("Warnings / Errors", LogFilter::WarnError, state.log_filter),
        filter_btn("Shaders", LogFilter::Shaders, state.log_filter),
        Space::with_width(Length::Fill),
        button(text("Copy Diagnostics").size(12))
            .padding([6, 12])
            .style(theme::primary_button)
            .on_press(Message::CopyDiagnostics),
        button(text("Open Logs").size(12))
            .padding([6, 12])
            .style(theme::secondary_button)
            .on_press(Message::OpenFolder(logs_dir)),
        button(text("Clear").size(12))
            .padding([6, 12])
            .style(theme::secondary_button)
            .on_press(Message::ClearLogs),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut log_col = Column::new().spacing(3);
    for entry in state.logs.iter().filter(|e| match state.log_filter {
        LogFilter::All => true,
        LogFilter::WarnError => e.is_err || e.text.contains("WARN") || e.text.contains("ERROR"),
        LogFilter::Shaders => {
            e.text.contains("shader")
                || e.text.contains("pipeline")
                || e.text.contains("containers")
        }
    }) {
        let color = if entry.text.contains("ERROR") || entry.is_err {
            theme::WARN
        } else {
            theme::FG_MUTED
        };
        log_col = log_col.push(text(&entry.text).size(12).color(color));
    }

    column![
        toolbar,
        container(scrollable(log_col).style(theme::scroll_style).height(Length::Fill))
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::log_box),
    ]
    .spacing(12)
    .into()
}

fn filter_btn(label: &'static str, target: LogFilter, active: LogFilter) -> Element<'static, Message> {
    let style = if target == active {
        theme::primary_button
    } else {
        theme::secondary_button
    };
    button(text(label).size(12))
        .padding([6, 12])
        .style(style)
        .on_press(Message::SetLogFilter(target))
        .into()
}

fn status_row(label: &'static str, ok: bool) -> Element<'static, Message> {
    row![
        text(label).size(12).color(theme::FG_MUTED),
        Space::with_width(Length::Fill),
        text(if ok { "OK" } else { "Missing" })
            .size(12)
            .color(if ok { theme::OK } else { theme::DANGER }),
    ]
    .into()
}

fn kv_row<'a>(label: &'a str, value: &str) -> Element<'a, Message> {
    row![
        text(label).size(12).color(theme::FG_MUTED),
        Space::with_width(Length::Fill),
        text(value.to_owned()).size(12).color(theme::FG),
    ]
    .into()
}

fn path_row(label: &'static str, field: PathField, path: &std::path::Path) -> Element<'static, Message> {
    row![
        text(label).size(12).color(theme::FG_MUTED).width(Length::Fixed(165.0)),
        text_input("Not set", &path.to_string_lossy())
            .on_input(move |v| Message::PathChanged(field, v))
            .style(theme::input_style)
            .padding([6, 10])
            .width(Length::Fill),
        button(text("Browse").size(12))
            .padding([6, 14])
            .style(theme::secondary_button)
            .on_press(Message::BrowsePath(field)),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}

fn pick_row<'a, F>(
    label: &'static str,
    current: &str,
    options: &'static [&'static str],
    on_select: F,
) -> Element<'a, Message>
where
    F: Fn(String) -> Message + 'a,
{
    let opts: Vec<String> = options.iter().map(|s| (*s).to_owned()).collect();
    let selected = Some(current.to_owned());
    row![
        text(label).size(12).color(theme::FG_MUTED).width(Length::Fixed(130.0)),
        pick_list(opts, selected, on_select)
            .style(theme::pick_style)
            .padding([6, 10])
            .width(Length::Fill),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn num_input_row<'a, F>(
    label: &'static str,
    value: &'a str,
    placeholder: &'static str,
    on_input: F,
) -> Element<'a, Message>
where
    F: Fn(String) -> Message + 'a,
{
    column![
        text(label).size(12).color(theme::FG_MUTED),
        text_input(placeholder, value)
            .on_input(on_input)
            .style(theme::input_style)
            .padding([6, 10]),
    ]
    .spacing(4)
    .width(Length::Fill)
    .into()
}
