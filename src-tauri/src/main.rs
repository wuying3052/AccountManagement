// 在 Windows Release 模式下防止出现额外的控制台窗口，请勿移除！！
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    accountmanagement_lib::run()
}
