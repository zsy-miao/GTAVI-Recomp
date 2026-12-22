use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameSettings {
    pub values: BTreeMap<String, String>,
    raw_lines: Vec<String>,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            values: BTreeMap::new(),
            raw_lines: Vec::new(),
        }
    }
}

pub fn settings_ini_path(data_dir: &Path) -> PathBuf {
    data_dir.join("7952987A").join("settings.ini")
}

impl GameSettings {
    pub fn load(data_dir: &Path) -> Result<Self> {
        let path = settings_ini_path(data_dir);
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e).with_context(|| format!("Reading {}", path.display())),
        };
        Ok(Self::parse(&text))
    }

    pub fn parse(text: &str) -> Self {
        let mut values = BTreeMap::new();
        let mut raw_lines = Vec::new();
        for line in text.trim_start_matches('\u{feff}').lines() {
            raw_lines.push(line.to_owned());
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with([';', '#', '[']) {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                let key = k.trim().to_owned();
                let val = v.split([';', '#']).next().unwrap_or("").trim().to_owned();
                if !key.is_empty() {
                    values.insert(key, val);
                }
            }
        }
        Self { values, raw_lines }
    }

    pub fn get(&self, key: &str) -> &str {
        self.values.get(key).map(String::as_str).unwrap_or("default")
    }

    pub fn set(&mut self, key: &str, value: &str) {
        if value == "default" {
            self.values.remove(key);
        } else {
            self.values.insert(key.to_owned(), value.to_owned());
        }
    }

    pub fn save(&self, data_dir: &Path) -> Result<()> {
        let path = settings_ini_path(data_dir);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Creating {}", parent.display()))?;
        }
        let text = self.render();
        let tmp = path.with_extension("ini.tmp");
        fs::write(&tmp, text).with_context(|| format!("Writing {}", tmp.display()))?;
        fs::rename(&tmp, &path).with_context(|| format!("Replacing {}", path.display()))?;
        Ok(())
    }

    pub fn render(&self) -> String {
        let mut out = Vec::new();
        let mut written = std::collections::HashSet::new();

        for line in &self.raw_lines {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with([';', '#', '[']) {
                out.push(line.clone());
                continue;
            }
            if let Some((k, _)) = trimmed.split_once('=') {
                let key = k.trim();
                if let Some(val) = self.values.get(key) {
                    out.push(format!("{key} = {val}"));
                    written.insert(key.to_owned());
                }
                continue;
            }
            out.push(line.clone());
        }

        for (k, v) in &self.values {
            if !written.contains(k) {
                out.push(format!("{k} = {v}"));
            }
        }

        if out.is_empty() {
            String::new()
        } else {
            format!("{}\r\n", out.join("\r\n"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_preserves_comments_and_unknown_keys() {
        let ini = "; Cal game overrides\r\n[Settings]\r\nupscaler = dlss\r\ncustom_unknown = 42\r\nmotion_blur = on\r\n";
        let mut gs = GameSettings::parse(ini);
        assert_eq!(gs.get("upscaler"), "dlss");
        assert_eq!(gs.get("frame_rate"), "default");

        gs.set("motion_blur", "off");
        gs.set("frame_rate", "60");
        let rendered = gs.render();

        assert!(rendered.contains("; Cal game overrides"));
        assert!(rendered.contains("[Settings]"));
        assert!(rendered.contains("custom_unknown = 42"));
        assert!(rendered.contains("motion_blur = off"));
        assert!(rendered.contains("frame_rate = 60"));
    }
}
