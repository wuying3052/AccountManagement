mod account;
mod category;
mod config;
mod storage;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            account::get_accounts,
            account::add_account,
            account::update_account,
            account::delete_account,
            category::get_categories,
            category::add_category,
            category::update_category,
            category::delete_category,
            config::get_current_data_dir,
            config::set_data_dir,
            config::reset_data_dir
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
