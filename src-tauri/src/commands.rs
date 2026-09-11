use tauri::command;
use tauri::Manager;

use crate::hid::{self, DeviceInfo, HidState, ProcessedPacket};
use crate::parser::{self, CableInfo, ElectricalData, ParsedPdo, ParsedPdPacket, SourceInfo};

#[command(async)]
pub fn hid_list_devices() -> Result<Vec<DeviceInfo>, String> {
    hid::enumerate_devices()
}

#[command(async)]
pub fn hid_connect(state: tauri::State<'_, HidState>) -> Result<DeviceInfo, String> {
    hid::connect(state.inner())
}

#[command(async)]
pub fn hid_disconnect(state: tauri::State<'_, HidState>) -> Result<(), String> {
    hid::disconnect(state.inner());
    parser::clear_chunk_buffer();
    Ok(())
}

/// 读取一帧并解码，返回是否有新数据
#[command(async)]
pub fn hid_read_decode(state: tauri::State<'_, HidState>, current_threshold: f32, debug_enabled: bool) -> Result<bool, String> {
    hid::read_and_decode(state.inner(), current_threshold, debug_enabled)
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

/// 获取报文列表版本号（变化才需要重新拉取 get_packets）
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

/// 获取当前使用的 PDO 索引（直接匹配 ObjPos）
#[command(async)]
pub fn get_active_pdo_index(state: tauri::State<'_, HidState>) -> Option<u8> {
    hid::get_active_pdo_index(state.inner())
}

/// 获取线缆信息 (从 VDM Discover Identity 提取)
#[command(async)]
pub fn get_cable_info(state: tauri::State<'_, HidState>) -> CableInfo {
    hid::get_cable_info(state.inner())
}

/// 获取充电源/充电头信息 (从 VDM Discover Identity 提取)
#[command(async)]
pub fn get_source_info(state: tauri::State<'_, HidState>) -> SourceInfo {
    hid::get_source_info(state.inner())
}

/// 获取 PD 协议版本
#[command(async)]
pub fn get_spec_rev(state: tauri::State<'_, HidState>) -> String {
    hid::get_spec_rev(state.inner())
}

/// 清空报文记录
#[command(async)]
pub fn clear_packets(state: tauri::State<'_, HidState>) {
    hid::clear_packets(state.inner());
    parser::clear_chunk_buffer();
}

/// 解析单个 PD 报文 (仅用于 CSV 导入)
#[command(async)]
pub fn parse_pd_packet(raw_hex: String) -> Result<ParsedPdPacket, String> {
    Ok(crate::parser::parse_full_packet(&raw_hex))
}

#[command(async)]
pub fn export_csv(data: String, path: String) -> Result<(), String> {
    std::fs::write(&path, data).map_err(|e| format!("Failed to write: {}", e))
}

/// 打开开发者工具（仅 debug 模式允许）
/// 保持同步：必须在主线程调用 WebView 的 open_devtools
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
