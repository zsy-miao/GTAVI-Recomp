use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State, async_runtime};

use crate::{Launcher, Reply, begin_operation, config::Config, reply};

mod copy;
#[cfg(test)]
mod tests;

use copy::{
    copy_file_atomic, copy_tree_skip_existing, dir_is_empty, free_space_bytes, plain_dir,
    plain_file, sha256_file, tree_size,
};

pub(crate) static CANCEL_MOVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Item {
    Saves,
    Settings,
    Mods,
    Shaders,
    GameData,
    Runtimes,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub base: PathBuf,
    pub items: Vec<FoundItem>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundItem {
    pub item: Item,
    pub bytes: u64,
    pub default_on: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub item: Item,
    pub copied: u64,
    pub skipped: u64,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub item: Item,
    pub done: u64,
    pub total: u64,
}

#[derive(Clone, Debug)]
pub(crate) struct VodkaSource {
    pub base: PathBuf,
    pub config_path: PathBuf,
    pub config: Option<Config>,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub mods_dirs: Vec<PathBuf>,
    pub bindings: PathBuf,
    pub exe_dir: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub(crate) struct CalTarget {
    pub base: PathBuf,
    pub config_path: PathBuf,
    pub config: Config,
    pub exe_dir: Option<PathBuf>,
}

fn non_empty_path(path: &Path) -> Option<PathBuf> {
    (!path.as_os_str().is_empty()).then(|| path.to_path_buf())
}

fn read_vodka_config(config_path: &Path) -> Option<Config> {
    if !plain_file(config_path) {
        return None;
    }
    let text = fs::read_to_string(config_path).ok()?;
    serde_json::from_str::<Config>(&text).ok()
}

pub(crate) fn inspect_vodka_base(base: &Path) -> Option<VodkaSource> {
    if !plain_dir(base) {
        return None;
    }
    let config_path = base.join("launcher-config.json");
    let config = read_vodka_config(&config_path);
    let data_dir = config
        .as_ref()
        .and_then(|c| non_empty_path(&c.paths.data_dir))
        .unwrap_or_else(|| base.join("data"));
    let cache_dir = config
        .as_ref()
        .and_then(|c| non_empty_path(&c.paths.cache_dir))
        .unwrap_or_else(|| base.join("cache"));
    let exe_dir = config
        .as_ref()
        .and_then(|c| non_empty_path(&c.paths.larp_exe))
        .and_then(|p| p.parent().map(Path::to_path_buf));

    let mut mods_dirs = Vec::new();
    if let Some(custom_mods) = config.as_ref().and_then(|c| non_empty_path(&c.paths.mods_dir)) {
        mods_dirs.push(custom_mods);
    }
    if let Some(ref dir) = exe_dir {
        let default_mods = dir.join("mods");
        if !mods_dirs.contains(&default_mods) {
            mods_dirs.push(default_mods);
        }
    }
    let base_mods = base.join("mods");
    if !mods_dirs.contains(&base_mods) {
        mods_dirs.push(base_mods);
    }

    let bindings = config
        .as_ref()
        .and_then(|c| non_empty_path(&c.paths.bindings))
        .unwrap_or_else(|| data_dir.join("bindings.ini"));

    let source = VodkaSource {
        base: base.to_path_buf(),
        config_path,
        config,
        data_dir,
        cache_dir,
        mods_dirs,
        bindings,
        exe_dir,
    };

    if build_found(&source).items.is_empty() {
        return None;
    }
    Some(source)
}

fn candidate_bases(local: Option<&Path>, roaming: Option<&Path>) -> Vec<PathBuf> {
    let mut bases = Vec::new();
    for root in [roaming, local].into_iter().flatten() {
        bases.push(root.join("app.skuza.vodka"));
    }
    if let Some(local) = local {
        bases.push(local.join("VODKA"));
        bases.push(local.join("larp"));
    }
    bases
}

pub(crate) fn find_vodka_in(
    local: Option<&Path>,
    roaming: Option<&Path>,
) -> Option<(VodkaSource, Found)> {
    for base in candidate_bases(local, roaming) {
        if let Some(source) = inspect_vodka_base(&base) {
            let found = build_found(&source);
            if !found.items.is_empty() {
                return Some((source, found));
            }
        }
    }
    None
}

fn runtime_files_size(exe_dir: Option<&Path>) -> u64 {
    let Some(dir) = exe_dir else {
        return 0;
    };
    let mut total = 0u64;
    for (rel, _) in crate::runtimes::known_runtime_members() {
        let path = dir.join(&rel);
        if plain_file(&path)
            && let Ok(meta) = fs::symlink_metadata(&path)
        {
            total = total.saturating_add(meta.len());
        }
    }
    total
}

fn build_found(source: &VodkaSource) -> Found {
    let mut items = Vec::new();

    let saves_bytes = tree_size(&source.data_dir.join("7952987A"))
        .saturating_add(tree_size(&source.data_dir.join("achievements")));
    if saves_bytes > 0 {
        items.push(FoundItem {
            item: Item::Saves,
            bytes: saves_bytes,
            default_on: true,
        });
    }

    let settings_bytes = [
        &source.config_path,
        &source.bindings,
        &source.data_dir.join("settings.ini"),
    ]
    .into_iter()
    .filter(|p| plain_file(p))
    .filter_map(|p| fs::symlink_metadata(p).ok().map(|m| m.len()))
    .sum::<u64>();
    if settings_bytes > 0 {
        items.push(FoundItem {
            item: Item::Settings,
            bytes: settings_bytes,
            default_on: true,
        });
    }

    let mods_bytes: u64 = source.mods_dirs.iter().map(|d| tree_size(d)).sum();
    if mods_bytes > 0 {
        items.push(FoundItem {
            item: Item::Mods,
            bytes: mods_bytes,
            default_on: true,
        });
    }

    let shaders_bytes = tree_size(&source.cache_dir.join("shaders"))
        .saturating_add(tree_size(&source.cache_dir.join("pipelines")));
    if shaders_bytes > 0 {
        items.push(FoundItem {
            item: Item::Shaders,
            bytes: shaders_bytes,
            default_on: true,
        });
    }

    let gamedata_bytes = tree_size(&source.cache_dir.join("dstorage"))
        .saturating_add(tree_size(&source.cache_dir.join("images")));
    if gamedata_bytes > 0 {
        items.push(FoundItem {
            item: Item::GameData,
            bytes: gamedata_bytes,
            default_on: false,
        });
    }

    let runtimes_bytes = runtime_files_size(source.exe_dir.as_deref());
    if runtimes_bytes > 0 {
        items.push(FoundItem {
            item: Item::Runtimes,
            bytes: runtimes_bytes,
            default_on: true,
        });
    }

    Found {
        base: source.base.clone(),
        items,
    }
}

fn is_vodka_running_now() -> bool {
    #[cfg(windows)]
    {
        return crate::platform::checks::processes()
            .iter()
            .any(|p| p == "vodka.exe" || p == "vodka-launcher.exe");
    }
    #[cfg(not(windows))]
    false
}

fn copy_saves(
    source: &VodkaSource,
    target: &CalTarget,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(u64),
) -> Result<(u64, u64)> {
    let mut copied = 0u64;
    let mut skipped = 0u64;
    if plain_dir(&source.data_dir.join(crate::save_import::TITLE)) {
        crate::save_import::import(&source.data_dir, &target.config.paths.data_dir, None, Some("VODKA"))?;
        copied += 1;
        emit(tree_size(&source.data_dir.join(crate::save_import::TITLE)));
    }
    let src_ach = source.data_dir.join("achievements");
    let dst_ach = target.config.paths.data_dir.join("achievements");
    if plain_dir(&src_ach) {
        let (c, s) = copy_tree_skip_existing(&src_ach, &dst_ach, cancel, emit)?;
        copied += c;
        skipped += s;
    }
    Ok((copied, skipped))
}

fn copy_settings(
    source: &VodkaSource,
    target: &CalTarget,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(u64),
) -> Result<(u64, u64)> {
    let mut copied = 0u64;
    let mut skipped = 0u64;

    if let Some(vodka_cfg) = &source.config {
        let mut merged = vodka_cfg.clone();
        // Keep Cal's own folders, identity, theme, and language; only adopt gameDir if Cal has none.
        merged.paths = target.config.paths.clone();
        if merged.paths.game_dir.as_os_str().is_empty() && !vodka_cfg.paths.game_dir.as_os_str().is_empty() {
            merged.paths.game_dir = vodka_cfg.paths.game_dir.clone();
        }
        merged.theme = target.config.theme.clone();
        merged.language = target.config.language.clone();

        let parent = target
            .config_path
            .parent()
            .context("Cal config path has no parent")?;
        fs::create_dir_all(parent)?;
        let json = serde_json::to_string_pretty(&merged)?;
        let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
        std::io::Write::write_all(&mut tmp, json.as_bytes())?;
        tmp.persist(&target.config_path)
            .map_err(|e| anyhow::anyhow!("Could not save {}: {}", target.config_path.display(), e.error))?;
        copied += 1;
        emit(json.len() as u64);
    }

    if plain_file(&source.bindings) {
        let dst_bindings = non_empty_path(&target.config.paths.bindings)
            .unwrap_or_else(|| target.config.paths.data_dir.join("bindings.ini"));
        if dst_bindings.exists() {
            skipped += 1;
        } else {
            copy_file_atomic(&source.bindings, &dst_bindings, cancel, emit)?;
            copied += 1;
        }
    }

    let src_ini = source.data_dir.join("settings.ini");
    let dst_ini = target.config.paths.data_dir.join("settings.ini");
    if plain_file(&src_ini) {
        if dst_ini.exists() {
            skipped += 1;
        } else {
            copy_file_atomic(&src_ini, &dst_ini, cancel, emit)?;
            copied += 1;
        }
    }

    Ok((copied, skipped))
}

fn copy_mods(
    source: &VodkaSource,
    target: &CalTarget,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(u64),
) -> Result<(u64, u64)> {
    let dst_mods = non_empty_path(&target.config.paths.mods_dir)
        .or_else(|| target.exe_dir.as_ref().map(|d| d.join("mods")))
        .unwrap_or_else(|| target.base.join("mods"));

    let mut copied = 0u64;
    let mut skipped = 0u64;
    for src_dir in &source.mods_dirs {
        if plain_dir(src_dir) {
            let (c, s) = copy_tree_skip_existing(src_dir, &dst_mods, cancel, emit)?;
            copied += c;
            skipped += s;
        }
    }
    Ok((copied, skipped))
}

fn copy_shaders(
    source: &VodkaSource,
    target: &CalTarget,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(u64),
) -> Result<(u64, u64)> {
    let mut copied = 0u64;
    let mut skipped = 0u64;
    for sub in ["shaders", "pipelines"] {
        let src = source.cache_dir.join(sub);
        let dst = target.config.paths.cache_dir.join(sub);
        if plain_dir(&src) {
            let (c, s) = copy_tree_skip_existing(&src, &dst, cancel, emit)?;
            copied += c;
            skipped += s;
        }
    }
    Ok((copied, skipped))
}

fn copy_game_data(
    source: &VodkaSource,
    target: &CalTarget,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(u64),
) -> Result<(u64, u64)> {
    let mut copied = 0u64;
    let mut skipped = 0u64;
    for sub in ["dstorage", "images"] {
        let src = source.cache_dir.join(sub);
        let dst = target.config.paths.cache_dir.join(sub);
        if !plain_dir(&src) {
            continue;
        }
        if dst.exists() && !dir_is_empty(&dst) {
            skipped += 1;
            emit(tree_size(&src));
            continue;
        }
        let (c, s) = copy_tree_skip_existing(&src, &dst, cancel, emit)?;
        copied += c;
        skipped += s;
    }
    Ok((copied, skipped))
}

fn copy_runtimes(
    source: &VodkaSource,
    target: &CalTarget,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(u64),
) -> Result<(u64, u64)> {
    let Some(src_dir) = source.exe_dir.as_deref() else {
        return Ok((0, 0));
    };
    let dst_dir = target
        .exe_dir
        .as_deref()
        .unwrap_or(&target.base);

    let mut copied = 0u64;
    let mut skipped = 0u64;
    for (rel, expected_sha256) in crate::runtimes::known_runtime_members() {
        if cancel.load(Ordering::Relaxed) {
            bail!("Cancelled");
        }
        let src = src_dir.join(&rel);
        if !plain_file(&src) {
            continue;
        }
        let dst = dst_dir.join(&rel);
        if dst.exists() {
            skipped += 1;
            continue;
        }
        let actual = sha256_file(&src)?;
        if !actual.eq_ignore_ascii_case(expected_sha256) {
            skipped += 1;
            continue;
        }
        copy_file_atomic(&src, &dst, cancel, emit)?;
        copied += 1;
    }
    Ok((copied, skipped))
}

pub(crate) fn move_from_vodka_with(
    source: &VodkaSource,
    target: &CalTarget,
    items: &[Item],
    cancel: &AtomicBool,
    is_running: impl Fn() -> bool,
    free_space: impl Fn(&Path) -> Option<u64>,
    mut on_progress: impl FnMut(Progress),
) -> Result<Vec<Outcome>> {
    ensure!(!is_running(), "Close VODKA before copying its files.");

    let found = build_found(source);
    let needed: u64 = items
        .iter()
        .filter_map(|item| found.items.iter().find(|f| f.item == *item).map(|f| f.bytes))
        .sum();
    if let Some(available) = free_space(&target.base)
        && available < needed
    {
        bail!(
            "Not enough free disk space: need {} bytes, only {} bytes available.",
            needed,
            available
        );
    }

    let mut outcomes = Vec::with_capacity(items.len());
    for &item in items {
        if cancel.load(Ordering::Relaxed) {
            outcomes.push(Outcome {
                item,
                copied: 0,
                skipped: 0,
                error: Some("Cancelled".into()),
            });
            continue;
        }
        let total = found
            .items
            .iter()
            .find(|f| f.item == item)
            .map_or(0, |f| f.bytes);
        let mut done = 0u64;
        let mut emit = |delta: u64| {
            done = done.saturating_add(delta).min(total);
            on_progress(Progress { item, done, total });
        };

        let result = match item {
            Item::Saves => copy_saves(source, target, cancel, &mut emit),
            Item::Settings => copy_settings(source, target, cancel, &mut emit),
            Item::Mods => copy_mods(source, target, cancel, &mut emit),
            Item::Shaders => copy_shaders(source, target, cancel, &mut emit),
            Item::GameData => copy_game_data(source, target, cancel, &mut emit),
            Item::Runtimes => copy_runtimes(source, target, cancel, &mut emit),
        };

        match result {
            Ok((copied, skipped)) => {
                on_progress(Progress {
                    item,
                    done: total,
                    total,
                });
                outcomes.push(Outcome {
                    item,
                    copied,
                    skipped,
                    error: None,
                });
            }
            Err(err) => {
                outcomes.push(Outcome {
                    item,
                    copied: 0,
                    skipped: 0,
                    error: Some(err.to_string()),
                });
            }
        }
    }

    Ok(outcomes)
}

#[tauri::command]
pub(crate) async fn find_vodka() -> Reply<Option<Found>> {
    async_runtime::spawn_blocking(|| {
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
        let roaming = std::env::var_os("APPDATA").map(PathBuf::from);
        Ok(find_vodka_in(local.as_deref(), roaming.as_deref()).map(|(_, found)| found))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub(crate) async fn move_from_vodka(
    app: AppHandle,
    state: State<'_, Launcher>,
    items: Vec<Item>,
) -> Reply<Vec<Outcome>> {
    let state = state.inner().clone();
    async_runtime::spawn_blocking(move || {
        reply((|| -> Result<Vec<Outcome>> {
            let (_operation, _settings) =
                begin_operation(&state, "Another launcher operation is in progress")
                    .map_err(anyhow::Error::msg)?;
            ensure!(
                !state.runner.busy(),
                "Close the game before copying files from VODKA."
            );
            let _transaction = crate::updater::begin_file_transaction()?;

            CANCEL_MOVE.store(false, Ordering::Relaxed);
            let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
            let roaming = std::env::var_os("APPDATA").map(PathBuf::from);
            let (source, _) = find_vodka_in(local.as_deref(), roaming.as_deref())
                .context("No VODKA setup was found.")?;

            let config = Config::load(&state.base)?;
            let exe_dir = non_empty_path(&config.paths.larp_exe)
                .and_then(|p| p.parent().map(Path::to_path_buf));
            let target = CalTarget {
                base: state.base.clone(),
                config_path: state.base.join("launcher-config.json"),
                config,
                exe_dir,
            };

            let outcomes = move_from_vodka_with(
                &source,
                &target,
                &items,
                &CANCEL_MOVE,
                is_vodka_running_now,
                free_space_bytes,
                |progress| {
                    let _ = app.emit("vodka-move-progress", progress);
                },
            )?;

            Ok(outcomes)
        })())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub(crate) fn cancel_vodka_move() {
    CANCEL_MOVE.store(true, Ordering::Relaxed);
}
