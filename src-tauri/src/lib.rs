mod commands;
mod hid;
mod parser;
mod settings;
mod storage;

use commands::*;
use hid::HidState;
use storage::DbState;
use tauri::Manager;
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

fn resolve_db_path(_app: &tauri::App) -> std::path::PathBuf {
    let base_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    base_dir.join("data").join("k2-records.db")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(HidState::new())
        .invoke_handler(tauri::generate_handler![
            hid_list_devices,
            hid_connect,
            hid_get_status,
            hid_disconnect,
            hid_read_decode,
            get_electrical,
            get_packets,
            get_packets_since,
            get_packet_version,
            get_pdos,
            get_active_pdo,
            get_active_pdo_index,
            get_cable_info,
            get_source_info,
            get_spec_rev,
            clear_packets,
            parse_pd_packet,
            parse_pd_packets,
            export_csv,
            db_get_info,
            db_start_session,
            db_end_session,
            db_record_electrical_sample,
            db_record_event,
            db_set_recording_mode,
            db_list_sessions,
            db_get_session,
            db_load_session_samples,
            db_load_session_packets,
            db_load_session_events,
            db_update_session,
            db_delete_session,
            db_export_session_csv,
            db_export_session_json,
            db_backup,
            db_open_folder,
            settings_load,
            settings_save,
            settings_get_path,
            open_devtools,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                let app = window.app_handle();
                if let Some(db) = app.try_state::<DbState>() {
                    db.shutdown();
                }
                let _ = app.save_window_state(StateFlags::all());
                app.exit(0);
            }
        })
        .setup(|app| {
            let db_path = resolve_db_path(app);
            let db_state = DbState::open(db_path).expect("failed to initialize SQLite database");
            app.manage(db_state);

            if let Some(window) = app.get_webview_window("main") {
                window.show().ok();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
