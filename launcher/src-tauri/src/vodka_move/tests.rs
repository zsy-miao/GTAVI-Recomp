use std::{
    fs,
    path::Path,
    sync::atomic::AtomicBool,
    time::{Duration, SystemTime},
};

use tempfile::tempdir;

use super::{
    CalTarget, Item,
    copy::{sha256_file},
    find_vodka_in, move_from_vodka_with,
};
use crate::config::Config;

fn make_source(root: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let roaming = root.join("roaming");
    let vodka_base = roaming.join("app.skuza.vodka");
    let custom_cache = root.join("custom-vodka-cache");
    let vodka_exe_dir = root.join("vodka-bin");
    fs::create_dir_all(vodka_base.join("data").join("achievements")).unwrap();
    fs::create_dir_all(custom_cache.join("shaders")).unwrap();
    fs::create_dir_all(custom_cache.join("pipelines")).unwrap();
    fs::create_dir_all(vodka_exe_dir.join("mods")).unwrap();
    fs::write(vodka_exe_dir.join("vodka.exe"), b"exe").unwrap();

    let mut cfg = Config::default();
    cfg.paths.game_dir = root.join("game");
    cfg.paths.larp_exe = vodka_exe_dir.join("vodka.exe");
    cfg.paths.data_dir = vodka_base.join("data");
    cfg.paths.cache_dir = custom_cache.clone();
    cfg.paths.bindings = vodka_base.join("data").join("bindings.ini");
    fs::write(
        vodka_base.join("launcher-config.json"),
        serde_json::to_string_pretty(&cfg).unwrap(),
    )
    .unwrap();

    fs::write(vodka_base.join("data").join("bindings.ini"), b"jump=Space\n").unwrap();
    fs::write(
        vodka_base.join("data").join("achievements").join("ach.json"),
        b"{\"unlocked\":true}",
    )
    .unwrap();
    fs::write(
        vodka_exe_dir.join("mods").join("cool.asi"),
        b"mod-payload",
    )
    .unwrap();
    fs::write(
        vodka_exe_dir.join("mods").join("disabled.asi.disabled"),
        b"off-mod",
    )
    .unwrap();
    fs::write(custom_cache.join("shaders").join("a.dxil"), b"shader-a").unwrap();
    fs::write(custom_cache.join("pipelines").join("p.bin"), b"pipe-p").unwrap();

    (roaming, custom_cache)
}

fn make_target(root: &Path) -> CalTarget {
    let cal_base = root.join("cal-base");
    let cal_exe_dir = root.join("cal-bin");
    fs::create_dir_all(cal_base.join("data")).unwrap();
    fs::create_dir_all(cal_base.join("cache")).unwrap();
    fs::create_dir_all(cal_exe_dir.join("mods")).unwrap();

    let mut cfg = Config::default();
    cfg.paths.larp_exe = cal_exe_dir.join("vodka.exe");
    cfg.paths.data_dir = cal_base.join("data");
    cfg.paths.cache_dir = cal_base.join("cache");
    cfg.paths.bindings = cal_base.join("data").join("bindings.ini");

    CalTarget {
        base: cal_base.clone(),
        config_path: cal_base.join("launcher-config.json"),
        config: cfg,
        exe_dir: Some(cal_exe_dir),
    }
}

#[test]
fn custom_cache_is_found_and_files_keep_hash_and_mtime() {
    let temp = tempdir().unwrap();
    let (roaming, custom_cache) = make_source(temp.path());
    let shader = custom_cache.join("shaders").join("a.dxil");
    let old_time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    fs::File::options()
        .write(true)
        .open(&shader)
        .unwrap()
        .set_modified(old_time)
        .unwrap();

    let (source, found) = find_vodka_in(None, Some(&roaming)).expect("vodka found");
    assert_eq!(source.cache_dir, custom_cache);
    assert!(found.items.iter().any(|i| i.item == Item::Shaders));

    let target = make_target(temp.path());
    let cancel = AtomicBool::new(false);
    let outcomes = move_from_vodka_with(
        &source,
        &target,
        &[Item::Settings, Item::Mods, Item::Shaders],
        &cancel,
        || false,
        |_| Some(100_000_000),
        |_| {},
    )
    .unwrap();
    assert!(outcomes.iter().all(|o| o.error.is_none()));

    let copied_shader = target.config.paths.cache_dir.join("shaders").join("a.dxil");
    assert_eq!(sha256_file(&copied_shader).unwrap(), sha256_file(&shader).unwrap());
    let copied_mtime = fs::metadata(&copied_shader).unwrap().modified().unwrap();
    assert_eq!(
        copied_mtime.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs(),
        1_700_000_000
    );

    // Cal's own paths survive settings copy, while missing gameDir is adopted.
    let saved: Config =
        serde_json::from_str(&fs::read_to_string(&target.config_path).unwrap()).unwrap();
    assert_eq!(saved.paths.data_dir, target.config.paths.data_dir);
    assert_eq!(saved.paths.cache_dir, target.config.paths.cache_dir);
    assert_eq!(saved.paths.game_dir, temp.path().join("game"));
}

#[test]
fn existing_cal_mod_survives_and_source_stays_untouched() {
    let temp = tempdir().unwrap();
    let (roaming, _) = make_source(temp.path());
    let (source, _) = find_vodka_in(None, Some(&roaming)).unwrap();
    let target = make_target(temp.path());
    let cal_mod = target.exe_dir.as_ref().unwrap().join("mods").join("cool.asi");
    fs::write(&cal_mod, b"cal-existing-mod").unwrap();

    let cancel = AtomicBool::new(false);
    let outcomes = move_from_vodka_with(
        &source,
        &target,
        &[Item::Mods],
        &cancel,
        || false,
        |_| Some(100_000_000),
        |_| {},
    )
    .unwrap();
    assert_eq!(outcomes[0].skipped, 1);
    assert_eq!(outcomes[0].copied, 1);
    assert_eq!(fs::read(&cal_mod).unwrap(), b"cal-existing-mod");
}

#[test]
fn cancelled_copy_leaves_no_partial_file_and_second_run_finishes() {
    let temp = tempdir().unwrap();
    let (roaming, _) = make_source(temp.path());
    let (source, _) = find_vodka_in(None, Some(&roaming)).unwrap();
    let target = make_target(temp.path());

    let cancel = AtomicBool::new(true);
    let outcomes = move_from_vodka_with(
        &source,
        &target,
        &[Item::Shaders],
        &cancel,
        || false,
        |_| Some(100_000_000),
        |_| {},
    )
    .unwrap();
    assert!(outcomes[0].error.is_some());
    assert!(!target.config.paths.cache_dir.join("shaders").join("a.dxil").exists());

    cancel.store(false, std::sync::atomic::Ordering::Relaxed);
    let outcomes2 = move_from_vodka_with(
        &source,
        &target,
        &[Item::Shaders],
        &cancel,
        || false,
        |_| Some(100_000_000),
        |_| {},
    )
    .unwrap();
    assert!(outcomes2[0].error.is_none());
    assert!(target.config.paths.cache_dir.join("shaders").join("a.dxil").exists());
}

#[test]
fn refuses_running_vodka_and_insufficient_free_space() {
    let temp = tempdir().unwrap();
    let (roaming, _) = make_source(temp.path());
    let (source, found) = find_vodka_in(None, Some(&roaming)).unwrap();
    let target = make_target(temp.path());
    let cancel = AtomicBool::new(false);

    let err = move_from_vodka_with(
        &source,
        &target,
        &[Item::Shaders],
        &cancel,
        || true,
        |_| Some(100_000_000),
        |_| {},
    )
    .unwrap_err();
    assert!(err.to_string().contains("Close VODKA"));

    let shader_bytes = found.items.iter().find(|i| i.item == Item::Shaders).unwrap().bytes;
    let err_space = move_from_vodka_with(
        &source,
        &target,
        &[Item::Shaders],
        &cancel,
        || false,
        |_| Some(1),
        |_| {},
    )
    .unwrap_err();
    assert!(err_space.to_string().contains(&shader_bytes.to_string()));
    assert!(!target.config.paths.cache_dir.join("shaders").join("a.dxil").exists());
}

#[test]
fn wrong_checksum_runtime_is_skipped() {
    let temp = tempdir().unwrap();
    let (roaming, _) = make_source(temp.path());
    let vodka_exe_dir = temp.path().join("vodka-bin");
    fs::write(vodka_exe_dir.join("SDL3.dll"), b"corrupt-sdl3").unwrap();

    let (source, _) = find_vodka_in(None, Some(&roaming)).unwrap();
    let target = make_target(temp.path());
    let cancel = AtomicBool::new(false);
    let outcomes = move_from_vodka_with(
        &source,
        &target,
        &[Item::Runtimes],
        &cancel,
        || false,
        |_| Some(100_000_000),
        |_| {},
    )
    .unwrap();
    assert_eq!(outcomes[0].copied, 0);
    assert_eq!(outcomes[0].skipped, 1);
    assert!(!target.exe_dir.as_ref().unwrap().join("SDL3.dll").exists());
}

#[cfg(windows)]
#[test]
fn symlink_inside_source_is_not_followed() {
    let temp = tempdir().unwrap();
    let (roaming, custom_cache) = make_source(temp.path());
    let outside = temp.path().join("secret.txt");
    fs::write(&outside, b"secret").unwrap();
    let link = custom_cache.join("shaders").join("link.dxil");
    if std::os::windows::fs::symlink_file(&outside, &link).is_err() {
        // Symlink creation may require Developer Mode on Windows; skip if unprivileged.
        return;
    }

    let (source, _) = find_vodka_in(None, Some(&roaming)).unwrap();
    let target = make_target(temp.path());
    let cancel = AtomicBool::new(false);
    let _ = move_from_vodka_with(
        &source,
        &target,
        &[Item::Shaders],
        &cancel,
        || false,
        |_| Some(100_000_000),
        |_| {},
    )
    .unwrap();
    assert!(!target.config.paths.cache_dir.join("shaders").join("link.dxil").exists());
}

#[test]
fn save_candidates_puts_vodka_first() {
    let temp = tempdir().unwrap();
    let local = temp.path().join("local");
    let roaming = temp.path().join("roaming");
    let list = crate::platform::save_candidates_in(Some(&local), Some(&roaming));
    assert_eq!(list[0].1, "VODKA");
    assert_eq!(list[0].0, roaming.join("app.skuza.vodka").join("data"));
}
