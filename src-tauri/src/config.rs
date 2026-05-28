use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

const CONFIG_FILE_NAME: &str = "config.json";
const DATA_FILES: [&str; 2] = ["accounts.json", "categories.json"];

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub data_dir: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self { data_dir: None }
    }
}

fn get_config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let path_resolver = app.path();
    let app_config_dir = path_resolver
        .app_local_data_dir()
        .map_err(|e| e.to_string())?;

    if !app_config_dir.exists() {
        fs::create_dir_all(&app_config_dir).map_err(|e| e.to_string())?;
    }

    Ok(app_config_dir.join(CONFIG_FILE_NAME))
}

fn load_config(app: &AppHandle) -> AppConfig {
    let path = match get_config_path(app) {
        Ok(p) => p,
        Err(_) => return AppConfig::default(),
    };

    if !path.exists() {
        return AppConfig::default();
    }

    match fs::read_to_string(path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

fn save_config(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = get_config_path(app)?;
    let content = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    fs::write(path, content).map_err(|e| e.to_string())
}

fn ensure_writable_dir(path: &PathBuf) -> Result<(), String> {
    if !path.exists() {
        return Err("目标路径不存在".to_string());
    }
    if !path.is_dir() {
        return Err("目标路径不是文件夹".to_string());
    }

    let test_file = path.join(".accountmanagement-write-test");
    {
        let mut file = fs::File::create(&test_file).map_err(|e| format!("目标路径不可写: {}", e))?;
        file.write_all(b"test")
            .map_err(|e| format!("目标路径不可写: {}", e))?;
        file.sync_all()
            .map_err(|e| format!("目标路径不可写: {}", e))?;
    }
    fs::remove_file(&test_file).map_err(|e| format!("清理写入测试文件失败: {}", e))?;
    Ok(())
}

fn canonicalize_existing_dir(path: PathBuf) -> Result<PathBuf, String> {
    ensure_writable_dir(&path)?;
    path.canonicalize()
        .map_err(|e| format!("无法解析目标路径: {}", e))
}

fn path_to_display_string(path: &PathBuf) -> Result<String, String> {
    let value = path
        .to_str()
        .ok_or_else(|| "Invalid path string".to_string())?;

    #[cfg(windows)]
    {
        if let Some(stripped) = value.strip_prefix(r"\\?\UNC\") {
            return Ok(format!(r"\\{}", stripped));
        }
        if let Some(stripped) = value.strip_prefix(r"\\?\") {
            return Ok(stripped.to_string());
        }
    }

    Ok(value.to_string())
}

fn default_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let path = app
        .path()
        .home_dir()
        .map_err(|e| e.to_string())?
        .join(".AccountManagement");
    if !path.exists() {
        fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    }
    path.canonicalize().map_err(|e| e.to_string())
}

fn move_data_files(old_path: &PathBuf, new_path: &PathBuf) -> Result<(), String> {
    for file_name in DATA_FILES {
        let old_file = old_path.join(file_name);
        let new_file = new_path.join(file_name);

        if old_file.exists() && new_file.exists() {
            return Err(format!("目标目录已存在 {}，为避免覆盖请先备份或选择空目录", file_name));
        }
    }

    for file_name in DATA_FILES {
        let old_file = old_path.join(file_name);
        if !old_file.exists() {
            continue;
        }

        let new_file = new_path.join(file_name);
        let temp_file = new_path.join(format!("{}.tmp", file_name));
        fs::copy(&old_file, &temp_file).map_err(|e| format!("Copy failed: {}", e))?;
        fs::rename(&temp_file, &new_file).map_err(|e| {
            let _ = fs::remove_file(&temp_file);
            format!("Move into target failed: {}", e)
        })?;
        fs::remove_file(&old_file).map_err(|e| format!("Remove old file failed: {}", e))?;
    }

    Ok(())
}

pub fn get_data_dir_path(app: &AppHandle) -> Result<PathBuf, String> {
    let config = load_config(app);

    let data_path = if let Some(custom_path) = config.data_dir {
        PathBuf::from(custom_path)
    } else {
        default_data_dir(app)?
    };

    if !data_path.exists() {
        fs::create_dir_all(&data_path).map_err(|e| e.to_string())?;
    }

    data_path.canonicalize().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_current_data_dir(app: AppHandle) -> Result<String, String> {
    let path = get_data_dir_path(&app)?;
    path_to_display_string(&path)
}

#[tauri::command]
pub fn set_data_dir(app: AppHandle, new_path: String) -> Result<String, String> {
    let _guard = crate::storage::lock()?;
    let new_path_buf = canonicalize_existing_dir(PathBuf::from(&new_path))?;

    let old_path = get_data_dir_path(&app)?;
    if old_path == new_path_buf {
        return path_to_display_string(&new_path_buf);
    }

    move_data_files(&old_path, &new_path_buf)?;

    let canonical_new_path = path_to_display_string(&new_path_buf)?;

    let mut config = load_config(&app);
    config.data_dir = Some(canonical_new_path.clone());
    save_config(&app, &config)?;

    Ok(canonical_new_path)
}

#[tauri::command]
pub fn reset_data_dir(app: AppHandle) -> Result<String, String> {
    let _guard = crate::storage::lock()?;
    let default_path = default_data_dir(&app)?;
    let old_path = get_data_dir_path(&app)?;

    if old_path != default_path {
        move_data_files(&old_path, &default_path)?;
    }

    let mut config = load_config(&app);
    config.data_dir = None;
    save_config(&app, &config)?;

    path_to_display_string(&default_path)
}
