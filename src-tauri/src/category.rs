use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use tauri::AppHandle;

const CATEGORY_FILE_NAME: &str = "categories.json";

fn deterministic_uuid(seed: &str) -> String {
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    let hash = hasher.finish();
    format!("{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (hash >> 32) as u32,
        (hash >> 16) as u16 & 0xFFFF,
        hash as u16 & 0xFFFF,
        (hash >> 48) as u16 & 0xFFFF,
        hash & 0xFFFFFFFFFFFF,
    )
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Category {
    pub id: String,
    pub name: String,
}

// 辅助函数：获取文件路径
fn get_category_data_path(app: &AppHandle) -> Result<PathBuf, String> {
    let data_dir = crate::config::get_data_dir_path(app)?;
    Ok(data_dir.join(CATEGORY_FILE_NAME))
}

// 辅助函数：读取分类列表
fn read_categories(path: &PathBuf) -> Result<Vec<Category>, String> {
    crate::storage::read_json_vec(path)
}

// 辅助函数：写入分类列表
fn write_categories(path: &PathBuf, categories: &[Category]) -> Result<(), String> {
    crate::storage::write_json_vec(path, categories)
}

#[tauri::command]
pub fn get_categories(app: AppHandle) -> Result<Vec<Category>, String> {
    let _guard = crate::storage::lock()?;
    let path = get_category_data_path(&app)?;
    let categories = read_categories(&path)?;
    if categories.is_empty() && !path.exists() {
        let defaults = vec![
            Category { id: deterministic_uuid("google"), name: "Google".to_string() },
            Category { id: deterministic_uuid("openai"), name: "OpenAI".to_string() },
        ];
        write_categories(&path, &defaults)?;
        return Ok(defaults);
    }
    Ok(categories)
}

#[tauri::command]
pub fn add_category(app: AppHandle, category: Category) -> Result<(), String> {
    let _guard = crate::storage::lock()?;
    let path = get_category_data_path(&app)?;
    let mut categories = read_categories(&path)?;
    if categories.iter().any(|c| c.id == category.id) {
        return Err("Category already exists".to_string());
    }
    categories.push(category);
    write_categories(&path, &categories)
}

#[tauri::command]
pub fn update_category(app: AppHandle, category: Category) -> Result<(), String> {
    let _guard = crate::storage::lock()?;
    let path = get_category_data_path(&app)?;
    let mut categories = read_categories(&path)?;

    if let Some(index) = categories.iter().position(|c| c.id == category.id) {
        categories[index] = category;
        write_categories(&path, &categories)?;
        Ok(())
    } else {
        Err("Category not found".to_string())
    }
}

#[tauri::command]
pub fn delete_category(app: AppHandle, id: String) -> Result<(), String> {
    let _guard = crate::storage::lock()?;
    let path = get_category_data_path(&app)?;
    let mut categories = read_categories(&path)?;

    let initial_len = categories.len();
    categories.retain(|c| c.id != id);
    if categories.len() != initial_len {
        write_categories(&path, &categories)
    } else {
        Err("Category not found".to_string())
    }
}
