use std::{
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use anyhow::{Result, ensure};
use tokio::sync::mpsc;

use crate::config::{Config, GAME_EXE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunKind {
    Play,
    SafeMode,
    PrepareShaders,
}

impl RunKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Play => "Play",
            Self::SafeMode => "Safe Mode",
            Self::PrepareShaders => "Prepare Shaders",
        }
    }
}

#[derive(Clone, Debug)]
pub enum RunEvent {
    Line { text: String, is_err: bool },
    Finished { kind: RunKind, code: Option<i32>, cancelled: bool },
    Error(String),
}

#[derive(Clone, Default)]
pub struct RunControl {
    child: Arc<Mutex<Option<Child>>>,
    cancelled: Arc<AtomicBool>,
}

impl RunControl {
    pub fn stop(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
        if let Ok(mut guard) = self.child.lock()
            && let Some(ref mut child) = *guard
        {
            let _ = child.kill();
        }
    }
}

/// Strip ANSI CSI escape sequences (`\x1b[...m` etc.) without regex overhead.
pub fn strip_ansi(input: &str) -> String {
    if !input.contains('\x1b') {
        return input.to_owned();
    }
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if ('@'..='~').contains(&next) {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn build_command(config: &Config, base: &Path, kind: RunKind) -> Result<Command> {
    let exe = &config.paths.larp_exe;
    ensure!(exe.is_file(), "Cal core executable not found at '{}'. Set it in Settings -> Paths.", exe.display());
    ensure!(
        !config.paths.game_dir.as_os_str().is_empty()
            && config.paths.game_dir.join(GAME_EXE).is_file(),
        "Game folder missing '{}' at '{}'. Set it in Settings -> Paths.",
        GAME_EXE,
        config.paths.game_dir.display()
    );

    let root = config.runtime_root(base);
    let _ = fs::create_dir_all(config.paths.cache_dir.join("shaders"));
    let mut cmd = Command::new(exe);
    cmd.current_dir(&root);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    // Core paths
    cmd.env("LARP_LOG", "info");
    cmd.env("NO_COLOR", "1");
    cmd.env("LARP_GAME_DIR", &config.paths.game_dir);
    cmd.env("LARP_DATA_DIR", &config.paths.data_dir);
    cmd.env("LARP_CACHE_DIR", &config.paths.cache_dir);

    let shader_dir = if !config.paths.shader_replace.as_os_str().is_empty() {
        config.paths.shader_replace.clone()
    } else {
        root.join("shader-replace")
    };
    if shader_dir.is_dir() {
        cmd.env("LARP_SHADER_REPLACE", &shader_dir);
    }
    if !config.paths.bindings.as_os_str().is_empty() {
        cmd.env("LARP_MNK_BINDINGS", &config.paths.bindings);
    }
    if !config.paths.mods_dir.as_os_str().is_empty() {
        cmd.env("LARP_MODS_DIR", &config.paths.mods_dir);
    }

    // Runtime DLL directories beside cal.exe
    for (var, sub) in [
        ("LARP_DLSS_PATH", "dlss"),
        ("LARP_DLSS_INT8_DIR", "dlss-int8"),
        ("LARP_FSR_PATH", "fsr"),
        ("LARP_XESS_PATH", "xess"),
        ("LARP_STREAMLINE_DIR", "streamline"),
    ] {
        let dir = root.join(sub);
        if dir.is_dir() {
            cmd.env(var, dir);
        }
    }

    // Launch options
    let l = &config.launch;
    cmd.env("LARP_RT", &l.rt);
    cmd.env("LARP_OVERLAY_THEME", "dusk");
    if l.dlss_preset != "default" {
        cmd.env("LARP_DLSS_PRESET", &l.dlss_preset);
    }
    if l.dlss_int8 != "off" {
        cmd.env("LARP_DLSS_INT8", &l.dlss_int8);
    }
    if !l.allow_tearing {
        cmd.env("LARP_NO_TEARING", "1");
    }
    if l.vsync {
        cmd.env("LARP_VSYNC", "1");
    }
    cmd.env("LARP_ASYNC_COMPUTE", if l.async_compute { "1" } else { "0" });
    cmd.env("LARP_RAIN_FIX", if l.rain_fix { "1" } else { "0" });
    if l.weather_fix {
        cmd.env("LARP_WEATHER_FIX", "1");
    }
    if l.perf_overlay {
        cmd.env("LARP_PERF_OVERLAY", "1");
    }
    if l.hide_pipeline_banner {
        cmd.env("LARP_HIDE_PIPELINE_BANNER", "1");
    }
    if l.lazy_pipelines {
        cmd.env("LARP_LAZY_PIPELINES", "1");
    }
    if l.ultrawide {
        cmd.env("LARP_ULTRAWIDE", "1");
    }
    if l.no_letterbox {
        cmd.env("LARP_NO_LETTERBOX", "1");
    }
    if l.gpu_crash_diagnostics {
        cmd.env("LARP_D3D12_DRED", "1");
    }
    if l.subrender_workers > 0 {
        cmd.env("LARP_SUBRENDER_WORKERS", l.subrender_workers.to_string());
    }
    if let Some(mb) = l.kept_mips_mb {
        cmd.env("LARP_KEPT_MIPS_MB", mb.to_string());
    }
    if let Some(bias) = l.mip_bias {
        cmd.env("LARP_MIP_BIAS", bias.to_string());
    }
    if l.disable_native_mods || kind == RunKind::SafeMode {
        cmd.env("LARP_DISABLE_NATIVE_MODS", "1");
    }

    // Cal memory/VRAM engine flags
    let m = &config.cal_memory;
    cmd.env("LARP_COPY_SLAB_BUDGET", if m.copy_slab_budget { "1" } else { "0" });
    cmd.env("LARP_COPY_SLAB_BINS", if m.copy_slab_bins { "1" } else { "0" });
    cmd.env("LARP_BUDGET_FIT", if m.budget_fit { "1" } else { "0" });

    match kind {
        RunKind::PrepareShaders => {
            cmd.arg("prepare-shaders")
                .arg(&config.paths.game_dir)
                .args(["--console", &l.console]);
            match l.prepare_mode.as_str() {
                "fast" => {}
                "balanced" => {
                    cmd.args(["--prepare-mode", "balanced"]);
                }
                _ => {
                    cmd.arg("--pipelines");
                }
            }
        }
        RunKind::Play | RunKind::SafeMode => {
            cmd.arg("run")
                .arg(config.paths.game_dir.join(GAME_EXE))
                .arg("--execute")
                .args(["--console", &l.console]);
            if let Some(mb) = l.stream_budget {
                cmd.args(["--stream-budget", &mb.to_string()]);
            }
            if let Some(mb) = l.card_budget {
                cmd.args(["--card-budget", &mb.to_string()]);
            }
            cmd.arg("--");
            if l.skip_intro {
                cmd.arg("-skipToIIS");
            }
        }
    }

    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    Ok(cmd)
}

pub fn spawn(
    config: Config,
    base: PathBuf,
    kind: RunKind,
    control: RunControl,
    tx: mpsc::UnboundedSender<RunEvent>,
) {
    control.cancelled.store(false, Ordering::Relaxed);
    thread::spawn(move || {
        let logs_dir = base.join("logs");
        let _ = fs::create_dir_all(&logs_dir);
        let log_file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(logs_dir.join("launcher-latest.log"))
            .ok();
        let log_file = Arc::new(Mutex::new(log_file));

        let mut cmd = match build_command(&config, &base, kind) {
            Ok(c) => c,
            Err(err) => {
                let _ = tx.send(RunEvent::Error(format!("{err:#}")));
                return;
            }
        };

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(err) => {
                let _ = tx.send(RunEvent::Error(format!("Failed to launch cal.exe: {err}")));
                return;
            }
        };

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        {
            let mut guard = control.child.lock().unwrap_or_else(|e| e.into_inner());
            *guard = Some(child);
        }

        let pump = |stream: Option<Box<dyn std::io::Read + Send>>,
                    is_err: bool,
                    tx: mpsc::UnboundedSender<RunEvent>,
                    log: Arc<Mutex<Option<File>>>| {
            thread::spawn(move || {
                let Some(stream) = stream else { return };
                let reader = BufReader::new(stream);
                for line in reader.lines().map_while(Result::ok) {
                    let clean = strip_ansi(&line);
                    if let Ok(mut guard) = log.lock()
                        && let Some(ref mut f) = *guard
                    {
                        let tag = if is_err { "stderr" } else { "stdout" };
                        let _ = writeln!(f, "[{tag}] {clean}");
                    }
                    let _ = tx.send(RunEvent::Line { text: clean, is_err });
                }
            })
        };

        let t1 = pump(
            stdout.map(|s| Box::new(s) as Box<dyn std::io::Read + Send>),
            false,
            tx.clone(),
            Arc::clone(&log_file),
        );
        let t2 = pump(
            stderr.map(|s| Box::new(s) as Box<dyn std::io::Read + Send>),
            true,
            tx.clone(),
            Arc::clone(&log_file),
        );

        let status = loop {
            let done = {
                let mut guard = control.child.lock().unwrap_or_else(|e| e.into_inner());
                match guard.as_mut() {
                    Some(c) => match c.try_wait() {
                        Ok(Some(st)) => {
                            *guard = None;
                            Some(Ok(st))
                        }
                        Ok(None) => None,
                        Err(e) => {
                            *guard = None;
                            Some(Err(e))
                        }
                    },
                    None => Some(Err(std::io::Error::other("Child handle lost"))),
                }
            };
            if let Some(res) = done {
                break res;
            }
            thread::sleep(std::time::Duration::from_millis(80));
        };

        let _ = t1.join();
        let _ = t2.join();

        let cancelled = control.cancelled.load(Ordering::Relaxed);
        match status {
            Ok(st) => {
                let _ = tx.send(RunEvent::Finished {
                    kind,
                    code: st.code(),
                    cancelled,
                });
            }
            Err(err) => {
                let _ = tx.send(RunEvent::Error(format!("Waiting for cal.exe failed: {err}")));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_ansi_removes_sgr_sequences() {
        assert_eq!(strip_ansi("\x1b[32mINFO\x1b[0m hello"), "INFO hello");
        assert_eq!(strip_ansi("plain text"), "plain text");
    }

    #[test]
    fn build_command_sets_safe_mode_and_cal_memory_envs() {
        let dir = std::env::temp_dir().join(format!("cal-rs-run-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("game")).unwrap();
        let exe = dir.join("cal.exe");
        fs::write(&exe, b"exe").unwrap();
        fs::write(dir.join("game").join(GAME_EXE), b"game").unwrap();

        let mut cfg = Config::default();
        cfg.paths.larp_exe = exe;
        cfg.paths.game_dir = dir.join("game");
        cfg.launch.console = "series-s".to_owned();
        cfg.launch.skip_intro = true;

        let cmd = build_command(&cfg, &dir, RunKind::SafeMode).unwrap();
        let envs: std::collections::HashMap<_, _> = cmd
            .get_envs()
            .filter_map(|(k, v)| Some((k.to_string_lossy().into_owned(), v?.to_string_lossy().into_owned())))
            .collect();
        assert_eq!(envs.get("LARP_DISABLE_NATIVE_MODS").map(String::as_str), Some("1"));
        assert_eq!(envs.get("LARP_COPY_SLAB_BUDGET").map(String::as_str), Some("1"));
        assert_eq!(envs.get("LARP_COPY_SLAB_BINS").map(String::as_str), Some("1"));
        assert_eq!(envs.get("LARP_BUDGET_FIT").map(String::as_str), Some("1"));

        let args: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        let expected_exe = dir.join("game").join(GAME_EXE).to_string_lossy().into_owned();
        assert_eq!(
            args,
            vec!["run", expected_exe.as_str(), "--execute", "--console", "series-s", "--", "-skipToIIS"]
        );

        let prep = build_command(&cfg, &dir, RunKind::PrepareShaders).unwrap();
        let prep_args: Vec<_> = prep.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        let expected_game_dir = dir.join("game").to_string_lossy().into_owned();
        assert_eq!(
            prep_args,
            vec!["prepare-shaders", expected_game_dir.as_str(), "--console", "series-s", "--pipelines"]
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
