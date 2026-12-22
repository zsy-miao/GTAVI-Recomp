use std::{
    fs, io,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};

use crate::config::Config;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModKind {
    VisePlugin,
    ViseScript,
    NativeMod,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModItem {
    pub name: String,
    pub note: Option<&'static str>,
    pub kind: ModKind,
    pub enabled: bool,
    pub size_bytes: u64,
    pub path: PathBuf,
}

#[derive(Clone, Debug, Default)]
pub struct ModInventory {
    pub vise_installed: bool,
    pub plugins_dir: PathBuf,
    pub scripts_dir: PathBuf,
    pub mods_dir: PathBuf,
    pub items: Vec<ModItem>,
}

fn is_symlink_or_reparse(path: &Path) -> Result<bool> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e).with_context(|| format!("Checking {}", path.display())),
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        Ok(meta.file_attributes() & 0x400 != 0)
    }
    #[cfg(not(windows))]
    {
        Ok(meta.is_symlink())
    }
}

fn scan_dir(dir: &Path, kind: ModKind, valid_exts: &[&str], out: &mut Vec<ModItem>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let lower = file_name.to_ascii_lowercase();
        let (enabled, base_name) = if let Some(stripped) = lower.strip_suffix(".disabled") {
            let orig_len = file_name.len() - ".disabled".len();
            (false, (&file_name[..orig_len], stripped))
        } else {
            (true, (file_name, lower.as_str()))
        };

        let ext_ok = valid_exts
            .iter()
            .any(|ext| base_name.1.ends_with(ext));
        if !ext_ok {
            continue;
        }

        let note = if base_name.1 == "cal_exit.asi" {
            Some("Native Pause Menu Exit Game Button")
        } else {
            None
        };
        let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
        out.push(ModItem {
            name: base_name.0.to_owned(),
            note,
            kind,
            enabled,
            size_bytes,
            path,
        });
    }
}

pub fn scan(config: &Config, base: &Path) -> ModInventory {
    let root = config.runtime_root(base);
    let vise_installed = root.join("vise_core.dll").is_file() && root.join("ViceHook.dll").is_file();
    let plugins_dir = root.join("plugins");
    let scripts_dir = root.join("scripts");
    let mods_dir = if !config.paths.mods_dir.as_os_str().is_empty() {
        config.paths.mods_dir.clone()
    } else {
        root.join("mods")
    };

    let mut items = Vec::new();
    scan_dir(&plugins_dir, ModKind::VisePlugin, &[".asi"], &mut items);
    scan_dir(&scripts_dir, ModKind::ViseScript, &[".luau", ".lua"], &mut items);
    scan_dir(&mods_dir, ModKind::NativeMod, &[".dll", ".asi"], &mut items);
    items.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));

    ModInventory {
        vise_installed,
        plugins_dir,
        scripts_dir,
        mods_dir,
        items,
    }
}

pub fn toggle_item(path: &Path) -> Result<PathBuf> {
    ensure!(!is_symlink_or_reparse(path)?, "Refusing to toggle linked file: {}", path.display());
    let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
        bail!("Invalid mod path: {}", path.display());
    };
    ensure!(
        !file_name.contains(['/', '\\', ':']) && file_name != "." && file_name != "..",
        "Unsafe filename: {file_name}"
    );
    let target_name = if let Some(stripped) = file_name.strip_suffix(".disabled") {
        stripped.to_owned()
    } else {
        format!("{file_name}.disabled")
    };
    let target = path.with_file_name(target_name);
    ensure!(!target.exists(), "Target already exists: {}", target.display());
    fs::rename(path, &target)
        .with_context(|| format!("Renaming {} to {}", path.display(), target.display()))?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_asi_enables_and_disables_cleanly() {
        let dir = std::env::temp_dir().join(format!("cal-rs-mods-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("plugins")).unwrap();

        let asi = dir.join("plugins").join("cal_exit.asi");
        fs::write(&asi, b"mz").unwrap();

        let disabled = toggle_item(&asi).unwrap();
        assert_eq!(disabled.file_name().unwrap(), "cal_exit.asi.disabled");
        assert!(disabled.is_file());
        assert!(!asi.exists());

        let reenabled = toggle_item(&disabled).unwrap();
        assert_eq!(reenabled, asi);
        assert!(asi.is_file());

        let _ = fs::remove_dir_all(&dir);
    }
}
