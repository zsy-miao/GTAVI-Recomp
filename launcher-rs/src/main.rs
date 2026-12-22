#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod game_settings;
mod hardware;
mod mods;
mod runner;
mod theme;
mod ui;

use std::{
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};

use iced::{
    Size, Subscription, Task, clipboard,
    widget::image,
    window,
};
use tokio::sync::mpsc;

use config::Config;
use game_settings::GameSettings;
use hardware::HardwareInfo;
use mods::ModInventory;
use runner::{RunControl, RunEvent, RunKind};
use ui::{LogEntry, LogFilter, Message, PathField, Tab, ViewState};

#[used]
static BUILD_ID_STAMP: &str = concat!("VODKA-BUILD-ID:", env!("VODKA_BUILD_ID"), ";");

const BACKDROP_BYTES: &[u8] = include_bytes!("../../launcher/public/brand/backdrop.jpg");
const LOGO_BYTES: &[u8] = include_bytes!("../../launcher/src-tauri/icons/icon.png");
const MAX_LOG_LINES: usize = 2000;

fn main() -> iced::Result {
    // Force pure CPU tiny-skia rendering so the launcher uses 0 MB of VRAM.
    if std::env::var_os("ICED_BACKEND").is_none() {
        // SAFETY: called before spawning any threads in iced::application.
        unsafe { std::env::set_var("ICED_BACKEND", "tiny-skia") };
    }
    let icon = window::icon::from_file_data(LOGO_BYTES, None).ok();
    iced::application("Cal", CalApp::update, CalApp::view)
        .subscription(CalApp::subscription)
        .theme(CalApp::theme)
        .window(window::Settings {
            size: Size::new(1080.0, 720.0),
            min_size: Some(Size::new(860.0, 580.0)),
            icon,
            ..Default::default()
        })
        .run_with(CalApp::new)
}

struct CalApp {
    base: PathBuf,
    tab: Tab,
    config: Config,
    game_settings: GameSettings,
    hardware: HardwareInfo,
    mods: ModInventory,
    running: Option<RunKind>,
    control: RunControl,
    rx: Arc<Mutex<Option<mpsc::UnboundedReceiver<RunEvent>>>>,
    status_line: String,
    notice: Option<(String, bool)>,
    logs: Vec<LogEntry>,
    log_filter: LogFilter,
    backdrop: image::Handle,
    logo: image::Handle,
    stream_budget_input: String,
    card_budget_input: String,
    kept_mips_input: String,
}

impl CalApp {
    fn new() -> (Self, Task<Message>) {
        let base = config::resolve_base_dir();
        let config = Config::load(&base).unwrap_or_else(|_| Config::initial(&base));
        let game_settings = GameSettings::load(&config.paths.data_dir).unwrap_or_default();
        let hardware = HardwareInfo::probe(&config, &base);
        let mods = mods::scan(&config, &base);

        let stream_budget_input = config
            .launch
            .stream_budget
            .map_or_else(String::new, |v| v.to_string());
        let card_budget_input = config
            .launch
            .card_budget
            .map_or_else(String::new, |v| v.to_string());
        let kept_mips_input = config
            .launch
            .kept_mips_mb
            .map_or_else(String::new, |v| v.to_string());

        let status_line = if hardware.core_ok && hardware.game_ok {
            "Ready to play · Pure Rust UI (0 MB VRAM)".to_owned()
        } else {
            "Set your Game Folder and cal.exe in Settings -> Paths".to_owned()
        };

        (
            Self {
                base,
                tab: Tab::Home,
                config,
                game_settings,
                hardware,
                mods,
                running: None,
                control: RunControl::default(),
                rx: Arc::new(Mutex::new(None)),
                status_line,
                notice: None,
                logs: Vec::new(),
                log_filter: LogFilter::All,
                backdrop: image::Handle::from_bytes(BACKDROP_BYTES),
                logo: image::Handle::from_bytes(LOGO_BYTES),
                stream_budget_input,
                card_budget_input,
                kept_mips_input,
            },
            Task::none(),
        )
    }

    fn theme(&self) -> iced::Theme {
        theme::cal_theme()
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.running.is_some() {
            iced::time::every(Duration::from_millis(60)).map(|_| Message::PollRunner)
        } else {
            Subscription::none()
        }
    }

    fn save_config(&mut self) {
        if let Err(err) = self.config.save(&self.base) {
            self.notice = Some((format!("Saving config failed: {err:#}"), true));
        } else {
            self.hardware = HardwareInfo::probe(&self.config, &self.base);
            self.mods = mods::scan(&self.config, &self.base);
        }
    }

    fn push_log(&mut self, text: String, is_err: bool) {
        if self.logs.len() >= MAX_LOG_LINES {
            self.logs.remove(0);
        }
        self.logs.push(LogEntry { text, is_err });
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SelectTab(tab) => {
                self.tab = tab;
            }
            Message::Launch(kind) => {
                if self.running.is_some() {
                    return Task::none();
                }
                self.notice = None;
                self.status_line = format!("{} running…", kind.label());
                self.running = Some(kind);
                let (tx, rx) = mpsc::unbounded_channel();
                *self.rx.lock().unwrap_or_else(|e| e.into_inner()) = Some(rx);
                runner::spawn(
                    self.config.clone(),
                    self.base.clone(),
                    kind,
                    self.control.clone(),
                    tx,
                );
                if kind != RunKind::PrepareShaders && self.config.launch.auto_minimize {
                    return window::get_latest().and_then(|id| window::minimize(id, true));
                }
            }
            Message::StopRun => {
                self.control.stop();
                self.status_line = "Stopping…".to_owned();
            }
            Message::PollRunner => {
                let mut events = Vec::new();
                if let Ok(mut guard) = self.rx.lock()
                    && let Some(ref mut rx) = *guard
                {
                    while let Ok(ev) = rx.try_recv() {
                        events.push(ev);
                    }
                }
                for ev in events {
                    match ev {
                        RunEvent::Line { text, is_err } => {
                            if text.contains("containers") || text.contains("prepared") {
                                self.status_line = text.clone();
                            }
                            self.push_log(text, is_err);
                        }
                        RunEvent::Finished { kind, code, cancelled } => {
                            self.running = None;
                            *self.rx.lock().unwrap_or_else(|e| e.into_inner()) = None;
                            if cancelled {
                                self.status_line = format!("{} stopped.", kind.label());
                                self.notice = Some((self.status_line.clone(), false));
                            } else if code == Some(0) {
                                self.status_line = format!("{} finished cleanly.", kind.label());
                                self.notice = Some((self.status_line.clone(), false));
                            } else {
                                let msg = format!("{} exited with code {:?}. Check Logs.", kind.label(), code);
                                self.status_line = msg.clone();
                                self.notice = Some((msg, true));
                            }
                        }
                        RunEvent::Error(err) => {
                            self.running = None;
                            *self.rx.lock().unwrap_or_else(|e| e.into_inner()) = None;
                            self.status_line = err.clone();
                            self.notice = Some((err.clone(), true));
                            self.push_log(err, true);
                        }
                    }
                }
            }
            Message::ToggleMod(path) => {
                match mods::toggle_item(&path) {
                    Ok(_) => {
                        self.mods = mods::scan(&self.config, &self.base);
                        self.notice = None;
                    }
                    Err(err) => self.notice = Some((format!("{err:#}"), true)),
                }
            }
            Message::RefreshMods => {
                self.mods = mods::scan(&self.config, &self.base);
            }
            Message::ToggleDisableNativeMods(val) => {
                self.config.launch.disable_native_mods = val;
                self.save_config();
            }
            Message::OpenFolder(dir) => {
                let _ = std::fs::create_dir_all(&dir);
                #[cfg(windows)]
                let _ = Command::new("explorer.exe").arg(&dir).spawn();
            }
            Message::BrowsePath(field) => {
                return Task::perform(
                    async move {
                        let dialog = rfd::AsyncFileDialog::new();
                        let picked = match field {
                            PathField::LarpExe => dialog
                                .add_filter("Executable", &["exe"])
                                .pick_file()
                                .await
                                .map(|h| h.path().to_path_buf()),
                            _ => dialog.pick_folder().await.map(|h| h.path().to_path_buf()),
                        };
                        (field, picked)
                    },
                    |(f, p)| Message::PickedPath(f, p),
                );
            }
            Message::PickedPath(field, Some(path)) => {
                let s = path.to_string_lossy().into_owned();
                return self.update(Message::PathChanged(field, s));
            }
            Message::PickedPath(_, None) => {}
            Message::PathChanged(field, val) => {
                let p = PathBuf::from(val);
                match field {
                    PathField::LarpExe => self.config.paths.larp_exe = p,
                    PathField::GameDir => self.config.paths.game_dir = p,
                    PathField::DataDir => {
                        self.config.paths.data_dir = p;
                        self.game_settings =
                            GameSettings::load(&self.config.paths.data_dir).unwrap_or_default();
                    }
                    PathField::CacheDir => self.config.paths.cache_dir = p,
                    PathField::ShaderReplace => self.config.paths.shader_replace = p,
                }
                self.save_config();
            }
            Message::SetConsole(v) => {
                self.config.launch.console = v;
                self.save_config();
            }
            Message::SetStreamBudget(v) => {
                self.stream_budget_input = v.clone();
                self.config.launch.stream_budget = v.trim().parse::<u64>().ok();
                self.save_config();
            }
            Message::SetCardBudget(v) => {
                self.card_budget_input = v.clone();
                self.config.launch.card_budget = v.trim().parse::<u64>().ok();
                self.save_config();
            }
            Message::SetKeptMips(v) => {
                self.kept_mips_input = v.clone();
                self.config.launch.kept_mips_mb = v.trim().parse::<u64>().ok();
                self.save_config();
            }
            Message::SetAsyncCompute(v) => {
                self.config.launch.async_compute = v;
                self.save_config();
            }
            Message::SetLazyPipelines(v) => {
                self.config.launch.lazy_pipelines = v;
                self.save_config();
            }
            Message::SetVsync(v) => {
                self.config.launch.vsync = v;
                self.save_config();
            }
            Message::SetAllowTearing(v) => {
                self.config.launch.allow_tearing = v;
                self.save_config();
            }
            Message::SetUltrawide(v) => {
                self.config.launch.ultrawide = v;
                self.save_config();
            }
            Message::SetRainFix(v) => {
                self.config.launch.rain_fix = v;
                self.save_config();
            }
            Message::SetSkipIntro(v) => {
                self.config.launch.skip_intro = v;
                self.save_config();
            }
            Message::SetPerfOverlay(v) => {
                self.config.launch.perf_overlay = v;
                self.save_config();
            }
            Message::SetAutoMinimize(v) => {
                self.config.launch.auto_minimize = v;
                self.save_config();
            }
            Message::SetCopySlabBudget(v) => {
                self.config.cal_memory.copy_slab_budget = v;
                self.save_config();
            }
            Message::SetCopySlabBins(v) => {
                self.config.cal_memory.copy_slab_bins = v;
                self.save_config();
            }
            Message::SetBudgetFit(v) => {
                self.config.cal_memory.budget_fit = v;
                self.save_config();
            }
            Message::SetGameSetting(key, val) => {
                self.game_settings.set(key, &val);
                if let Err(err) = self.game_settings.save(&self.config.paths.data_dir) {
                    self.notice = Some((format!("Saving settings.ini failed: {err:#}"), true));
                }
            }
            Message::SetLogFilter(f) => {
                self.log_filter = f;
            }
            Message::ClearLogs => {
                self.logs.clear();
            }
            Message::CopyDiagnostics => {
                let mut report = format!(
                    "Cal v0.9.1 Pure Rust Launcher\nGPU: {} ({} MiB VRAM)\nRAM: {} MiB total / {} MiB free\nCores: {}\nConsole: {}\n\n--- Logs ---\n",
                    self.hardware.gpu_name,
                    self.hardware.vram_mib,
                    self.hardware.ram_total_mib,
                    self.hardware.ram_avail_mib,
                    self.hardware.logical_cores,
                    self.config.launch.console,
                );
                for entry in &self.logs {
                    report.push_str(&entry.text);
                    report.push('\n');
                }
                self.notice = Some(("Diagnostics copied to clipboard.".to_owned(), false));
                return clipboard::write(report);
            }
        }
        Task::none()
    }

    fn view(&self) -> iced::Element<'_, Message> {
        let state = ViewState {
            tab: self.tab,
            config: &self.config,
            game_settings: &self.game_settings,
            hardware: &self.hardware,
            mods: &self.mods,
            running: self.running,
            status_line: &self.status_line,
            notice: self.notice.as_ref(),
            logs: &self.logs,
            log_filter: self.log_filter,
            backdrop: &self.backdrop,
            logo: &self.logo,
            stream_budget_input: &self.stream_budget_input,
            card_budget_input: &self.card_budget_input,
            kept_mips_input: &self.kept_mips_input,
        };
        ui::view(&state)
    }
}
