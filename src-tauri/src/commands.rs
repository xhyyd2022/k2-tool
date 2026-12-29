use std::path::Path;

use tauri::command;
use tauri::Manager;

use crate::hid::{self, DeviceInfo, HidState, ProcessedPacket};
use crate::parser::{self, CableInfo, ElectricalData, ParsedPdPacket, ParsedPdo, SourceInfo};
use crate::settings::{self, AppSettings};
use crate::storage::{
    DbInfo, DbState, ElectricalSampleInput, ElectricalSampleRow, PdPacketRow, SessionEventRow,
    SessionSummary,
};

#[command(async)]
pub fn hid_list_devices() -> Result<Vec<DeviceInfo>, String> {
    hid::enumerate_devices()
}

#[command(async)]
pub fn hid_connect(
    state: tauri::State<'_, HidState>,
    path: Option<String>,
) -> Result<DeviceInfo, String> {
    hid::connect(state.inner(), path)
}

#[command(async)]
pub fn hid_get_status(state: tauri::State<'_, HidState>) -> Option<DeviceInfo> {
    hid::get_device_info(state.inner())
}

#[command(async)]
pub fn hid_disconnect(
    state: tauri::State<'_, HidState>,
    db: tauri::State<'_, DbState>,
    reason: Option<String>,
) -> Result<(), String> {
    hid::disconnect(state.inner());
    parser::clear_chunk_buffer();
    db.end_active_session(&reason.unwrap_or_else(|| "device_disconnect".into()));
    Ok(())
}

/// 读取一帧并解码，返回是否有新数据（同时异步写入 SQLite 会话）
#[command(async)]
pub fn hid_read_decode(
    state: tauri::State<'_, HidState>,
    db: tauri::State<'_, DbState>,
    current_threshold: f32,
    debug_enabled: bool,
) -> Result<bool, String> {
    hid::read_and_decode(state.inner(), Some(db.inner()), current_threshold, debug_enabled)
}

/// 获取最新电参数据
#[command(async)]
pub fn get_electrical(state: tauri::State<'_, HidState>) -> Option<ElectricalData> {
    hid::get_electrical(state.inner())
}

/// 获取所有已解析的 PD 报文
#[command(async)]
pub fn get_packets(state: tauri::State<'_, HidState>) -> Vec<ProcessedPacket> {
    hid::get_packets(state.inner())
}

/// 增量获取 index > since_index 的 PD 报文
#[command(async)]
pub fn get_packets_since(
    state: tauri::State<'_, HidState>,
    since_index: u32,
) -> Vec<ProcessedPacket> {
    hid::get_packets_since(state.inner(), since_index)
}

/// 获取报文列表版本号
#[command(async)]
pub fn get_packet_version(state: tauri::State<'_, HidState>) -> u32 {
    hid::get_packet_version(state.inner())
}

/// 获取当前 PDO 列表
#[command(async)]
pub fn get_pdos(state: tauri::State<'_, HidState>) -> Vec<ParsedPdo> {
    hid::get_pdos(state.inner())
}

/// 获取当前使用的 PDO / RDO 选择
#[command(async)]
pub fn get_active_pdo(state: tauri::State<'_, HidState>) -> String {
    hid::get_active_pdo(state.inner())
}

/// 获取当前使用的 PDO 索引
#[command(async)]
pub fn get_active_pdo_index(state: tauri::State<'_, HidState>) -> Option<u8> {
    hid::get_active_pdo_index(state.inner())
}

/// 获取线缆信息
#[command(async)]
pub fn get_cable_info(state: tauri::State<'_, HidState>) -> CableInfo {
    hid::get_cable_info(state.inner())
}

/// 获取充电源/充电头信息
#[command(async)]
pub fn get_source_info(state: tauri::State<'_, HidState>) -> SourceInfo {
    hid::get_source_info(state.inner())
}

/// 获取 PD 协议版本
#[command(async)]
pub fn get_spec_rev(state: tauri::State<'_, HidState>) -> String {
    hid::get_spec_rev(state.inner())
}

/// 清空内存报文记录（SQLite 历史记录不受影响，保持可追溯）
#[command(async)]
pub fn clear_packets(state: tauri::State<'_, HidState>) {
    hid::clear_packets(state.inner());
    parser::clear_chunk_buffer();
}

/// 解析单个 PD 报文
#[command(async)]
pub fn parse_pd_packet(raw_hex: String) -> Result<ParsedPdPacket, String> {
    Ok(crate::parser::parse_full_packet(&raw_hex))
}

/// 批量按顺序从原始十六进制报文解析（自动维护 Source_Capabilities 上下文，用于 CSV 导入与 SQLite 回放）
#[command(async)]
pub fn parse_pd_packets(raw_hex_list: Vec<String>) -> Result<Vec<ParsedPdPacket>, String> {
    Ok(crate::parser::parse_packet_batch(&raw_hex_list))
}

#[command(async)]
pub fn export_csv(data: String, path: String) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Export path is empty".into());
    }
    let out_path = Path::new(trimmed);
    let ext = out_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    if !matches!(ext.as_str(), "csv" | "json" | "txt") {
        return Err(format!("Unsupported export extension: .{}", ext));
    }
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        }
    }
    std::fs::write(out_path, data).map_err(|e| format!("Failed to write: {}", e))
}

// === SQLite 数据记录与追溯命令 ===

#[command(async)]
pub fn db_get_info(db: tauri::State<'_, DbState>) -> Result<DbInfo, String> {
    db.get_info()
}

#[command(async)]
pub fn db_start_session(
    state: tauri::State<'_, HidState>,
    db: tauri::State<'_, DbState>,
    recording_mode: Option<String>,
) -> Result<(i64, String), String> {
    let info = hid::get_device_info(state.inner())
        .ok_or_else(|| "Device not connected".to_string())?;
    let mode = recording_mode.unwrap_or_else(|| "auto".into());
    let created = db.start_session(&info, &mode)?;

    // 同步当前内存中已捕获的握手快照（线缆/充电头/PDO/协商档位），避免延迟建会话丢失初始信息
    let rev = hid::get_spec_rev(state.inner());
    let active_pdo = hid::get_active_pdo(state.inner());
    let cable = hid::get_cable_info(state.inner());
    let source = hid::get_source_info(state.inner());
    let pdos = hid::get_pdos(state.inner());

    let rev_opt = (rev != "--" && !rev.is_empty()).then_some(rev);
    let pdo_opt = (active_pdo != "--" && !active_pdo.is_empty()).then_some(active_pdo);
    let cable_opt = (cable.vid != "--" || cable.power != "--" || cable.speed != "--").then_some(cable);
    let source_opt = (source.vid != "--"
        || source.pid != "--"
        || source.power != "--"
        || source.manufacturer != "--")
        .then_some(source);
    let pdos_opt = (!pdos.is_empty()).then_some(pdos);

    if rev_opt.is_some()
        || pdo_opt.is_some()
        || cable_opt.is_some()
        || source_opt.is_some()
        || pdos_opt.is_some()
    {
        db.update_snapshot(rev_opt, pdo_opt, cable_opt, source_opt, pdos_opt);
    }

    // 回填当前内存中已缓冲的 PD 报文（由 (session_id, packet_index) 唯一索引保证幂等去重）
    let mut buffered_packets = hid::get_packets(state.inner());
    buffered_packets.sort_by_key(|p| p.index);
    for pkt in buffered_packets {
        db.record_packet(pkt);
    }

    Ok(created)
}

#[command(async)]
pub fn db_end_session(db: tauri::State<'_, DbState>, reason: Option<String>) {
    db.end_active_session(&reason.unwrap_or_else(|| "cleared".into()));
}

#[command(async)]
pub fn db_record_electrical_sample(
    db: tauri::State<'_, DbState>,
    sample: ElectricalSampleInput,
) -> bool {
    db.record_electrical_sample(sample)
}

#[command(async)]
pub fn db_record_event(
    db: tauri::State<'_, DbState>,
    event_type: String,
    payload_json: Option<String>,
) {
    db.record_event(&event_type, payload_json.unwrap_or_else(|| "{}".into()));
}

#[command(async)]
pub fn db_set_recording_mode(db: tauri::State<'_, DbState>, recording_mode: String) {
    db.set_recording_mode(&recording_mode);
}

#[command(async)]
pub fn db_list_sessions(
    db: tauri::State<'_, DbState>,
    limit: Option<i64>,
    offset: Option<i64>,
    search: Option<String>,
) -> Result<Vec<SessionSummary>, String> {
    db.list_sessions(limit, offset, search)
}

#[command(async)]
pub fn db_get_session(
    db: tauri::State<'_, DbState>,
    session_id: i64,
) -> Result<SessionSummary, String> {
    db.get_session(session_id)
}

#[command(async)]
pub fn db_load_session_samples(
    db: tauri::State<'_, DbState>,
    session_id: i64,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<ElectricalSampleRow>, String> {
    db.load_session_samples(session_id, limit, offset)
}

#[command(async)]
pub fn db_load_session_packets(
    db: tauri::State<'_, DbState>,
    session_id: i64,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<PdPacketRow>, String> {
    db.load_session_packets(session_id, limit, offset)
}

#[command(async)]
pub fn db_load_session_events(
    db: tauri::State<'_, DbState>,
    session_id: i64,
) -> Result<Vec<SessionEventRow>, String> {
    db.load_session_events(session_id)
}

#[command(async)]
pub fn db_update_session(
    db: tauri::State<'_, DbState>,
    session_id: i64,
    title: Option<String>,
    notes: Option<String>,
) -> Result<(), String> {
    db.update_session(session_id, title, notes)
}

#[command(async)]
pub fn db_delete_session(
    db: tauri::State<'_, DbState>,
    session_id: i64,
) -> Result<(), String> {
    db.delete_session(session_id)
}

#[command(async)]
pub fn db_export_session_csv(
    db: tauri::State<'_, DbState>,
    session_id: i64,
    kind: String,
    path: String,
) -> Result<(), String> {
    db.export_session_csv(session_id, &kind, &path)
}

#[command(async)]
pub fn db_export_session_json(
    db: tauri::State<'_, DbState>,
    session_id: i64,
    path: String,
) -> Result<(), String> {
    db.export_session_json(session_id, &path)
}

#[command(async)]
pub fn db_backup(db: tauri::State<'_, DbState>, path: String) -> Result<(), String> {
    db.backup_database(&path)
}

#[command(async)]
pub fn db_open_folder(db: tauri::State<'_, DbState>) -> Result<(), String> {
    let dir = db
        .db_path()
        .parent()
        .ok_or_else(|| "Database directory not found".to_string())?;
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed to open folder: {}", e))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed to open folder: {}", e))?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed to open folder: {}", e))?;
    }
    Ok(())
}

// === TOML 设置文件命令 ===

#[command(async)]
pub fn settings_load() -> Result<AppSettings, String> {
    settings::load()
}

#[command(async)]
pub fn settings_save(settings: AppSettings) -> Result<(), String> {
    settings::save(&settings)
}

#[command(async)]
pub fn settings_get_path() -> String {
    settings::settings_path().to_string_lossy().to_string()
}

/// 打开开发者工具（仅 debug 模式允许）
#[command]
pub fn open_devtools(app: tauri::AppHandle, debug_enabled: bool) -> Result<(), String> {
    if !debug_enabled {
        return Err("DevTools disabled — enable Debug Mode in settings".into());
    }
    if let Some(window) = app.get_webview_window("main") {
        window.open_devtools();
        Ok(())
    } else {
        Err("Main window not found".into())
    }
}
