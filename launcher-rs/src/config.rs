use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const GAME_EXE: &str = "game_scarlett_master.exe";

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Paths {
    pub game_dir: PathBuf,
    pub larp_exe: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub bindings: PathBuf,
    pub shader_replace: PathBuf,
    pub mods_dir: PathBuf,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LaunchOptions {
    pub console: String,
    pub resolution: String,
    pub skip_intro: bool,
    pub stream_budget: Option<u64>,
    pub card_budget: Option<u64>,
    pub kept_mips_mb: Option<u64>,
    pub ultimate_edition: bool,
    pub vice_city_pack: bool,
    pub dlss_preset: String,
    pub dlss_int8: String,
    pub rt: String,
    pub mip_bias: Option<f32>,
    pub subrender_workers: u8,
    pub lazy_pipelines: bool,
    pub prepare_mode: String,
    pub perf_overlay: bool,
    pub hide_pipeline_banner: bool,
    pub auto_minimize: bool,
    pub auto_runtimes: bool,
    pub game_language: String,
    pub ultrawide: bool,
    pub disable_native_mods: bool,
    pub no_letterbox: bool,
    pub allow_tearing: bool,
    pub vsync: bool,
    pub async_compute: bool,
    pub weather_fix: bool,
    pub rain_fix: bool,
    pub gpu_crash_diagnostics: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for LaunchOptions {
    fn default() -> Self {
        Self {
            console: "series-s".to_owned(),
            resolution: "default".to_owned(),
            skip_intro: false,
            stream_budget: None,
            card_budget: None,
            kept_mips_mb: None,
            ultimate_edition: false,
            vice_city_pack: false,
            dlss_preset: "default".to_owned(),
            dlss_int8: "off".to_owned(),
            rt: "hardware".to_owned(),
            mip_bias: None,
            subrender_workers: 0,
            lazy_pipelines: false,
            prepare_mode: "full".to_owned(),
            perf_overlay: false,
            hide_pipeline_banner: false,
            auto_minimize: false,
            auto_runtimes: true,
            game_language: "auto".to_owned(),
            ultrawide: false,
            disable_native_mods: false,
            no_letterbox: false,
            allow_tearing: true,
            vsync: false,
            async_compute: true,
            weather_fix: false,
            rain_fix: true,
            gpu_crash_diagnostics: false,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CalMemoryFlags {
    pub copy_slab_budget: bool,
    pub copy_slab_bins: bool,
    pub budget_fit: bool,
}

impl CalMemoryFlags {
    pub fn default_on() -> Self {
        Self {
            copy_slab_budget: true,
            copy_slab_bins: true,
            budget_fit: true,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub paths: Paths,
    pub launch: LaunchOptions,
    pub cal_memory: CalMemoryFlags,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            paths: Paths::default(),
            launch: LaunchOptions::default(),
            cal_memory: CalMemoryFlags::default_on(),
            extra: BTreeMap::new(),
        }
    }
}

/// Portable directory detection matching `launcher/src-tauri/src/main.rs`.
pub fn is_portable_dir(dir: &Path) -> bool {
    dir.join("cal-portable.txt").is_file()
        || dir.join("launcher-config.json").is_file()
        || dir.join("data").is_dir()
}

pub fn resolve_base_dir() -> PathBuf {
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
        && is_portable_dir(dir)
    {
        return dir.to_path_buf();
    }
    if let Some(appdata) = env::var_os("APPDATA").filter(|v| !v.is_empty()) {
        return PathBuf::from(appdata).join("app.skuza.vodka");
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

impl Config {
    pub fn initial(base: &Path) -> Self {
        let from_env = |key| {
            env::var_os(key)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        let cwd = env::current_dir().ok();
        let exe = env::current_exe().ok();
        let beside = exe.as_deref().and_then(Path::parent);

        let game_dir = from_env("LARP_GAME_DIR")
            .or_else(|| {
                [cwd.as_deref(), beside, beside.and_then(Path::parent)]
                    .into_iter()
                    .flatten()
                    .find(|dir| dir.join(GAME_EXE).is_file())
                    .map(Path::to_owned)
            })
            .unwrap_or_default();

        let larp_exe = [beside, cwd.as_deref(), Some(game_dir.as_path())]
            .into_iter()
            .flatten()
            .filter(|dir| !dir.as_os_str().is_empty())
            .flat_map(|dir| [dir.join("cal.exe"), dir.join("vodka.exe"), dir.join("larp.exe")])
            .find(|file| file.is_file())
            .unwrap_or_default();

        let data_dir = from_env("LARP_DATA_DIR")
            .or_else(|| beside.map(|d| d.join("data")).filter(|d| d.is_dir()))
            .unwrap_or_else(|| base.join("data"));

        let cache_dir = from_env("LARP_CACHE_DIR")
            .or_else(|| beside.map(|d| d.join("cache")).filter(|d| d.is_dir()))
            .unwrap_or_else(|| base.join("cache"));

        Self {
            paths: Paths {
                game_dir,
                larp_exe,
                data_dir,
                cache_dir,
                bindings: from_env("LARP_MNK_BINDINGS").unwrap_or_default(),
                shader_replace: from_env("LARP_SHADER_REPLACE").unwrap_or_default(),
                mods_dir: PathBuf::new(),
                extra: BTreeMap::new(),
            },
            ..Self::default()
        }
    }

    pub fn load(base: &Path) -> Result<Self> {
        let path = base.join("launcher-config.json");
        let raw = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::initial(base)),
            Err(e) => return Err(e).with_context(|| format!("Reading {}", path.display())),
        };
        let trimmed = raw.trim_start_matches('\u{feff}');
        let mut cfg: Config = serde_json::from_str(trimmed)
            .with_context(|| format!("Parsing {}", path.display()))?;
        cfg.fill_missing_defaults(base);
        Ok(cfg)
    }

    fn fill_missing_defaults(&mut self, base: &Path) {
        let defaults = Self::initial(base);
        if self.paths.larp_exe.as_os_str().is_empty() || !self.paths.larp_exe.is_file() {
            if defaults.paths.larp_exe.is_file() {
                self.paths.larp_exe = defaults.paths.larp_exe;
            }
        }
        if self.paths.game_dir.as_os_str().is_empty() {
            self.paths.game_dir = defaults.paths.game_dir;
        }
        if self.paths.data_dir.as_os_str().is_empty() {
            self.paths.data_dir = defaults.paths.data_dir;
        }
        if self.paths.cache_dir.as_os_str().is_empty() {
            self.paths.cache_dir = defaults.paths.cache_dir;
        }
    }

    pub fn save(&self, base: &Path) -> Result<()> {
        fs::create_dir_all(base).with_context(|| format!("Creating {}", base.display()))?;
        let path = base.join("launcher-config.json");
        let tmp = base.join("launcher-config.json.tmp");
        let json = serde_json::to_string_pretty(self).context("Serializing launcher config")?;
        fs::write(&tmp, format!("{json}\n"))
            .with_context(|| format!("Writing {}", tmp.display()))?;
        fs::rename(&tmp, &path).with_context(|| format!("Replacing {}", path.display()))?;
        Ok(())
    }

    pub fn runtime_root(&self, base: &Path) -> PathBuf {
        self.paths
            .larp_exe
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| base.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_preserves_unknown_tauri_fields() {
        let dir = std::env::temp_dir().join(format!("cal-rs-cfg-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let original = r##"{
  "language": "en",
  "theme": { "preset": "dusk", "colors": { "accent": "#FF4D9D" } },
  "profiles": { "Custom": { "launch": { "console": "series-x" } } },
  "paths": {
    "gameDir": "D:\\Games\\GTA6",
    "larpExe": "C:\\Games\\Cal\\cal.exe",
    "customPathField": "keep-me"
  },
  "launch": {
    "console": "series-s",
    "useMfgUnlocker": true
  }
}"##;
        fs::write(dir.join("launcher-config.json"), original).unwrap();

        let mut cfg = Config::load(&dir).unwrap();
        assert_eq!(cfg.launch.console, "series-s");
        assert!(cfg.cal_memory.budget_fit);
        cfg.launch.console = "series-x".to_owned();
        cfg.save(&dir).unwrap();

        let reloaded: Value =
            serde_json::from_str(&fs::read_to_string(dir.join("launcher-config.json")).unwrap())
                .unwrap();
        assert_eq!(reloaded["language"], "en");
        assert_eq!(reloaded["theme"]["preset"], "dusk");
        assert_eq!(reloaded["profiles"]["Custom"]["launch"]["console"], "series-x");
        assert_eq!(reloaded["paths"]["customPathField"], "keep-me");
        assert_eq!(reloaded["launch"]["useMfgUnlocker"], true);
        assert_eq!(reloaded["launch"]["console"], "series-x");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn portable_dir_detects_markers() {
        let dir = std::env::temp_dir().join(format!("cal-rs-port-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert!(!is_portable_dir(&dir));
        fs::write(dir.join("cal-portable.txt"), "").unwrap();
        assert!(is_portable_dir(&dir));
        let _ = fs::remove_dir_all(&dir);
    }
}
