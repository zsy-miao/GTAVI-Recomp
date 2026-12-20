use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

pub(crate) fn is_link_or_reparse(meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    false
}

pub(crate) fn plain_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && !is_link_or_reparse(&m))
}

pub(crate) fn plain_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && !is_link_or_reparse(&m))
}

pub(crate) fn tree_size(root: &Path) -> u64 {
    if !plain_dir(root) {
        return 0;
    }
    let mut total = 0u64;
    let Ok(entries) = fs::read_dir(root) else {
        return 0;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if is_link_or_reparse(&meta) {
            continue;
        }
        if meta.is_dir() {
            total = total.saturating_add(tree_size(&path));
        } else if meta.is_file() {
            total = total.saturating_add(meta.len());
        }
    }
    total
}

pub(crate) fn dir_is_empty(path: &Path) -> bool {
    let Ok(mut entries) = fs::read_dir(path) else {
        return true;
    };
    entries.next().is_none()
}

pub(crate) fn sha256_file(path: &Path) -> Result<String> {
    let mut file = File::open(path).with_context(|| format!("Could not open {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub(crate) fn copy_file_atomic(
    src: &Path,
    dst: &Path,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<u64> {
    if cancel.load(Ordering::Relaxed) {
        bail!("Cancelled");
    }
    let meta = fs::symlink_metadata(src)
        .with_context(|| format!("Could not read metadata for {}", src.display()))?;
    if is_link_or_reparse(&meta) || !meta.is_file() {
        bail!("Refusing to copy non-regular file {}", src.display());
    }
    let mtime = meta.modified().ok();
    let parent = dst
        .parent()
        .context("Destination path has no parent directory")?;
    fs::create_dir_all(parent)?;

    let mut reader = File::open(src).with_context(|| format!("Could not open {}", src.display()))?;
    let mut tmp = NamedTempFile::new_in(parent)
        .with_context(|| format!("Could not create temp file in {}", parent.display()))?;

    let mut buf = vec![0u8; 64 * 1024];
    let mut written = 0u64;
    loop {
        if cancel.load(Ordering::Relaxed) {
            bail!("Cancelled");
        }
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        tmp.write_all(&buf[..n])?;
        written += n as u64;
        on_bytes(n as u64);
    }
    tmp.as_file().sync_all().ok();
    if let Some(time) = mtime {
        tmp.as_file().set_modified(time).ok();
    }
    tmp.persist(dst)
        .map_err(|e| io::Error::new(e.error.kind(), e.error.to_string()))
        .with_context(|| format!("Could not finalize {}", dst.display()))?;
    Ok(written)
}

pub(crate) fn copy_tree_skip_existing(
    src_dir: &Path,
    dst_dir: &Path,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<(u64, u64)> {
    if !plain_dir(src_dir) {
        return Ok((0, 0));
    }
    let mut copied = 0u64;
    let mut skipped = 0u64;
    let mut stack: Vec<(PathBuf, PathBuf)> = vec![(src_dir.to_path_buf(), dst_dir.to_path_buf())];

    while let Some((src, dst)) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            bail!("Cancelled");
        }
        for entry in fs::read_dir(&src)? {
            let entry = entry?;
            let src_path = entry.path();
            let dst_path = dst.join(entry.file_name());
            let Ok(meta) = fs::symlink_metadata(&src_path) else {
                continue;
            };
            if is_link_or_reparse(&meta) {
                skipped += 1;
                continue;
            }
            if meta.is_dir() {
                stack.push((src_path, dst_path));
            } else if meta.is_file() {
                if dst_path.exists() {
                    skipped += 1;
                    on_bytes(meta.len());
                    continue;
                }
                copy_file_atomic(&src_path, &dst_path, cancel, on_bytes)?;
                copied += 1;
            }
        }
    }
    Ok((copied, skipped))
}

#[cfg(windows)]
pub(crate) fn free_space_bytes(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::core::PCWSTR;

    let mut probe = path;
    while !probe.exists() {
        probe = probe.parent()?;
    }
    let wide: Vec<u16> = probe.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut free_available = 0u64;
    // SAFETY: wide is null-terminated and valid for the duration of the call.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            PCWSTR(wide.as_ptr()),
            Some(&mut free_available),
            None,
            None,
        )
    };
    ok.is_ok().then_some(free_available)
}

#[cfg(not(windows))]
pub(crate) fn free_space_bytes(_path: &Path) -> Option<u64> {
    None
}
