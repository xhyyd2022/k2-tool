mod parser;
mod hid;
mod commands;

use commands::*;
use hid::HidState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(HidState::new())
        .invoke_handler(tauri::generate_handler![
            hid_list_devices,
            hid_connect,
            hid_disconnect,
            hid_read_decode,
            get_electrical,
            get_packets,
            get_packet_version,
            get_pdos,
            get_active_pdo,
            get_active_pdo_index,
            get_cable_info,
            get_source_info,
            get_spec_rev,
            clear_packets,
            parse_pd_packet,
            export_csv,
            open_devtools,
        ])
        .on_window_event(|_window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                // 确保进程退出，而非仅关闭窗口
                // window.close() 只会隐藏窗口，setTimeout/setInterval 仍在运行
                std::process::exit(0);
            }
        })
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                window.show().ok();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
