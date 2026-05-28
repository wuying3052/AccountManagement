use serde::{de::DeserializeOwned, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

static STORAGE_LOCK: Mutex<()> = Mutex::new(());

pub fn lock() -> Result<MutexGuard<'static, ()>, String> {
    STORAGE_LOCK
        .lock()
        .map_err(|_| "Storage lock poisoned".to_string())
}

pub fn read_json_vec<T: DeserializeOwned>(path: &PathBuf) -> Result<Vec<T>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    if content.trim().is_empty() {
        return Ok(Vec::new());
    }

    serde_json::from_str(&content).map_err(|e| format!("Invalid JSON data: {}", e))
}

pub fn write_json_vec<T: Serialize>(path: &PathBuf, items: &[T]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "Invalid data file path".to_string())?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;

    let content = serde_json::to_string_pretty(items).map_err(|e| e.to_string())?;
    let tmp_path = path.with_extension(format!(
        "tmp-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos()
    ));

    {
        let mut tmp_file = File::create(&tmp_path).map_err(|e| e.to_string())?;
        tmp_file
            .write_all(content.as_bytes())
            .map_err(|e| e.to_string())?;
        tmp_file.sync_all().map_err(|e| e.to_string())?;
    }

    replace_file(&tmp_path, path)?;

    Ok(())
}

#[cfg(windows)]
fn replace_file(source: &Path, target: &Path) -> Result<(), String> {
    if target.exists() {
        fs::remove_file(target).map_err(|e| {
            let _ = fs::remove_file(source);
            e.to_string()
        })?;
    }
    fs::rename(source, target).map_err(|e| {
        let _ = fs::remove_file(source);
        e.to_string()
    })
}

#[cfg(not(windows))]
fn replace_file(source: &Path, target: &Path) -> Result<(), String> {
    fs::rename(source, target).map_err(|e| {
        let _ = fs::remove_file(source);
        e.to_string()
    })
}
