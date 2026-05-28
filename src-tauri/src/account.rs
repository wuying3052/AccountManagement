use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::AppHandle;

const FILE_NAME: &str = "accounts.json";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Account {
    pub id: String,
    pub platform: String,
    pub username: String,
    pub password: Option<String>,
    pub email: Option<String>,
    pub two_fa_secret: Option<String>,
    pub notes: Option<String>,
    pub category_id: Option<String>,
    pub updated_at: i64,
    #[serde(default)]
    pub created_at: i64,
}

fn get_data_path(app: &AppHandle) -> Result<PathBuf, String> {
    let data_dir = crate::config::get_data_dir_path(app)?;
    Ok(data_dir.join(FILE_NAME))
}

fn read_accounts(path: &PathBuf) -> Result<Vec<Account>, String> {
    crate::storage::read_json_vec(path)
}

fn write_accounts(path: &PathBuf, accounts: &[Account]) -> Result<(), String> {
    crate::storage::write_json_vec(path, accounts)
}

#[tauri::command]
pub fn get_accounts(app: AppHandle) -> Result<Vec<Account>, String> {
    let _guard = crate::storage::lock()?;
    let path = get_data_path(&app)?;
    read_accounts(&path)
}

#[tauri::command]
pub fn add_account(app: AppHandle, account: Account) -> Result<(), String> {
    let _guard = crate::storage::lock()?;
    let path = get_data_path(&app)?;
    let mut accounts = read_accounts(&path)?;
    if accounts.iter().any(|x| x.id == account.id) {
        return Err("Account already exists".to_string());
    }
    accounts.push(account);
    write_accounts(&path, &accounts)
}

#[tauri::command]
pub fn update_account(app: AppHandle, account: Account) -> Result<(), String> {
    let _guard = crate::storage::lock()?;
    let path = get_data_path(&app)?;
    let mut accounts = read_accounts(&path)?;

    if let Some(index) = accounts.iter().position(|x| x.id == account.id) {
        accounts[index] = account;
        write_accounts(&path, &accounts)?;
        Ok(())
    } else {
        Err("Account not found".to_string())
    }
}

#[tauri::command]
pub fn delete_account(app: AppHandle, id: String) -> Result<(), String> {
    let _guard = crate::storage::lock()?;
    let path = get_data_path(&app)?;
    let mut accounts = read_accounts(&path)?;

    let initial_len = accounts.len();
    accounts.retain(|x| x.id != id);

    if accounts.len() != initial_len {
        write_accounts(&path, &accounts)
    } else {
        Err("Account not found".to_string())
    }
}
