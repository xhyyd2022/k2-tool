use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};

use crate::parser::{
    self, CableInfo, ElectricalData, ParsedPdo, SourceInfo, INPUT_REPORT_SIZE, K2_PRODUCT_ID,
    K2_VENDOR_ID,
};
use crate::storage::DbState;

/// 内存中保留的最大报文数量（防止长时间抓包内存无限增长；完整历史由 SQLite 保存）
const MAX_IN_MEMORY_PACKETS: usize = 20_000;

fn lock_unpoisoned<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub vendor_id: u16,
    pub product_id: u16,
    pub product_name: String,
    pub manufacturer: String,
    pub serial_number: String,
    pub path: String,
    pub connected: bool,
}

struct HidWrapper {
    device: Option<HidDevice>,
    api: Option<HidApi>,
}

unsafe impl Send for HidWrapper {}
unsafe impl Sync for HidWrapper {}

pub struct HidState {
    inner: Mutex<HidWrapper>,
    current_device: Mutex<Option<DeviceInfo>>,
    // 暂存区
    electrical: Mutex<Option<ElectricalData>>,
    packets: Mutex<VecDeque<ProcessedPacket>>,
    next_packet_index: Mutex<u32>,
    // 报文列表版本号：每次变化自增，前端据此避免周期性重复拉取大列表
    packet_version: Mutex<u32>,
    pdos: Mutex<Vec<ParsedPdo>>,
    active_pdo: Mutex<String>,
    active_pdo_index: Mutex<Option<u8>>,
    cable_info: Mutex<CableInfo>,
    source_info: Mutex<SourceInfo>,
    spec_rev: Mutex<String>,
    start_time: Mutex<Option<Instant>>,
    debug_log: Mutex<Option<File>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessedPacket {
    pub index: u32,
    pub time: String,
    pub name: String,
    pub raw: String,
    pub sop: String,
    pub summary: String,
    pub detail: Option<crate::parser::ParsedPdPacket>,
}

impl Default for HidState {
    fn default() -> Self {
        Self::new()
    }
}

impl HidState {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HidWrapper {
                device: None,
                api: None,
            }),
            current_device: Mutex::new(None),
            electrical: Mutex::new(None),
            packets: Mutex::new(VecDeque::new()),
            next_packet_index: Mutex::new(1),
            packet_version: Mutex::new(0),
            pdos: Mutex::new(Vec::new()),
            active_pdo: Mutex::new("--".into()),
            active_pdo_index: Mutex::new(None),
            cable_info: Mutex::new(CableInfo::default()),
            source_info: Mutex::new(SourceInfo::default()),
            spec_rev: Mutex::new("--".into()),
            start_time: Mutex::new(None),
            debug_log: Mutex::new(None),
        }
    }
}

// === 设备操作 ===

pub fn enumerate_devices() -> Result<Vec<DeviceInfo>, String> {
    let api = HidApi::new().map_err(|e| format!("HID init failed: {}", e))?;
    let mut devices = Vec::new();
    for dev in api.device_list() {
        if dev.vendor_id() == K2_VENDOR_ID && dev.product_id() == K2_PRODUCT_ID {
            devices.push(DeviceInfo {
                vendor_id: dev.vendor_id(),
                product_id: dev.product_id(),
                product_name: dev.product_string().unwrap_or("WITRN K2").to_string(),
                manufacturer: dev.manufacturer_string().unwrap_or("WITRN").to_string(),
                serial_number: dev.serial_number().unwrap_or("").to_string(),
                path: dev.path().to_string_lossy().to_string(),
                connected: false,
            });
        }
    }
    Ok(devices)
}

pub fn connect(state: &HidState, requested_path: Option<String>) -> Result<DeviceInfo, String> {
    let api = HidApi::new().map_err(|e| format!("HID init failed: {}", e))?;

    // 优先匹配指定 path，否则选择第一个 WITRN K2 设备
    let mut selected = None;
    for dev_info in api.device_list() {
        if dev_info.vendor_id() != K2_VENDOR_ID || dev_info.product_id() != K2_PRODUCT_ID {
            continue;
        }
        let dev_path_str = dev_info.path().to_string_lossy().to_string();
        if let Some(ref target) = requested_path {
            if !target.is_empty() && &dev_path_str == target {
                selected = Some((
                    dev_info.path().to_owned(),
                    dev_path_str,
                    dev_info.serial_number().unwrap_or("").to_string(),
                ));
                break;
            }
        } else {
            selected = Some((
                dev_info.path().to_owned(),
                dev_path_str,
                dev_info.serial_number().unwrap_or("").to_string(),
            ));
            break;
        }
    }

    let (target_path, path_str, serial_number) =
        selected.ok_or_else(|| "WITRN K2 device not found".to_string())?;

    let device = api
        .open_path(&target_path)
        .map_err(|e| format!("Open device failed: {}", e))?;

    let info = DeviceInfo {
        vendor_id: K2_VENDOR_ID,
        product_id: K2_PRODUCT_ID,
        product_name: device
            .get_product_string()
            .unwrap_or(None)
            .unwrap_or_else(|| "WITRN K2".to_string()),
        manufacturer: device
            .get_manufacturer_string()
            .unwrap_or(None)
            .unwrap_or_else(|| "WITRN".to_string()),
        serial_number,
        path: path_str,
        connected: true,
    };

    let mut guard = lock_unpoisoned(&state.inner);
    guard.device = Some(device);
    guard.api = Some(api);
    drop(guard);
    *lock_unpoisoned(&state.current_device) = Some(info.clone());

    // 清空暂存（含 active_pdo 与 chunk 重组缓冲，避免重连残留旧协商信息）
    parser::clear_chunk_buffer();
    *lock_unpoisoned(&state.electrical) = None;
    lock_unpoisoned(&state.packets).clear();
    *lock_unpoisoned(&state.next_packet_index) = 1;
    {
        let mut ver = lock_unpoisoned(&state.packet_version);
        *ver = ver.wrapping_add(1);
    }
    lock_unpoisoned(&state.pdos).clear();
    *lock_unpoisoned(&state.active_pdo) = "--".into();
    *lock_unpoisoned(&state.active_pdo_index) = None;
    *lock_unpoisoned(&state.cable_info) = CableInfo::default();
    *lock_unpoisoned(&state.source_info) = SourceInfo::default();
    *lock_unpoisoned(&state.spec_rev) = "--".into();
    *lock_unpoisoned(&state.start_time) = None;

    Ok(info)
}

pub fn disconnect(state: &HidState) {
    let mut guard = lock_unpoisoned(&state.inner);
    guard.device = None;
    guard.api = None;
    drop(guard);
    *lock_unpoisoned(&state.current_device) = None;

    *lock_unpoisoned(&state.electrical) = None;
    *lock_unpoisoned(&state.start_time) = None;
    *lock_unpoisoned(&state.active_pdo_index) = None;
    *lock_unpoisoned(&state.debug_log) = None;
    // 保留 packets、pdos、cable_info、source_info、spec_rev 供界面回看
}

fn process_frame_bytes(
    bytes: &[u8],
    state: &HidState,
    db: Option<&DbState>,
    debug_enabled: bool,
) {
    let hex: String = bytes.iter().map(|b| format!("{:02X}", b)).collect();
    if debug_enabled {
        append_debug_log(
            state,
            &format!("[{}] HID len={} raw={}", format_wall_clock(), bytes.len(), hex),
        );
    }

    // 电参数据：持续更新实时显示值
    if bytes.len() >= 57 {
        let elec = parser::parse_electrical(bytes);
        *lock_unpoisoned(&state.electrical) = Some(elec);
    }

    // PD 报文：后台持续记录，实时分发到 PDO/包列表（携带已知 Source Caps 上下文以精确解码 RDO）
    if bytes.first() == Some(&0xFE) {
        let known_caps = lock_unpoisoned(&state.pdos).clone();
        let mut packet = parser::parse_full_packet_with_caps(&hex, &known_caps);
        if debug_enabled {
            append_debug_log(
                state,
                &format!(
                    "[{}] PD name={} raw={}",
                    format_wall_clock(),
                    packet.message_name,
                    hex
                ),
            );
        }

        // 首次收到 PD 数据时记录起始时间
        {
            let mut st = lock_unpoisoned(&state.start_time);
            if st.is_none() {
                *st = Some(Instant::now());
            }
        }
        let now = format_relative_time(state);
        let selected = if packet.summary.trim().is_empty() {
            packet.message_name.clone()
        } else {
            packet.summary.clone()
        };

        let request_obj_pos: Option<u8> =
            if packet.message_name == "Request" || packet.message_name == "EPR_Request" {
                packet.pdos.first().and_then(|p| {
                    // 过滤硬件噪声/无效填充 RDO（如 0xFFFFFFFF / ObjPos 0 或 15）
                    if p.raw == "0xFFFFFFFF" || p.raw == "0x00000000" || p.index == 0 || p.index == 15 {
                        None
                    } else {
                        Some(p.index)
                    }
                })
            } else {
                None
            };

        let mut active_pdo_changed: Option<String> = None;
        let mut pdos_changed: Option<Vec<ParsedPdo>> = None;

        if packet.message_name == "Source_Capabilities"
            || packet.message_name == "EPR_Source_Capabilities"
        {
            if !packet.pdos.is_empty() {
                let is_chunked = packet
                    .header
                    .as_ref()
                    .and_then(|h| h.ext_header.as_ref())
                    .is_some_and(|e| e.chunked);
                let mut pdos_guard = lock_unpoisoned(&state.pdos);
                // SPR Source_Capabilities（非 chunked）是完整帧，直接替换以适配更换充电头；
                // chunked EPR 消息保留 >= 策略避免单分片覆盖完整列表
                if !is_chunked || packet.pdos.len() >= pdos_guard.len() {
                    *pdos_guard = packet.pdos.clone();
                    pdos_changed = Some(packet.pdos.clone());
                }
            }
        } else if let Some(obj_pos) = request_obj_pos {
            let pdos_guard = lock_unpoisoned(&state.pdos);
            let next_active = if let Some(matched) = pdos_guard.iter().find(|p| p.index == obj_pos) {
                if let Some(rdo) = packet.pdos.first_mut() {
                    if rdo.voltage.is_empty() {
                        rdo.voltage = matched.voltage.clone();
                    }
                    let short_type = matched.pdo_type.replace("SPR ", "").trim().to_string();
                    let volt = rdo.voltage.replace('-', "~");
                    let curr = rdo.current.clone();
                    *lock_unpoisoned(&state.active_pdo_index) = Some(obj_pos);
                    format!("{} {}V {}A", short_type, volt, curr)
                } else {
                    *lock_unpoisoned(&state.active_pdo_index) = None;
                    selected
                }
            } else if let Some(rdo) = packet.pdos.first() {
                let short_type = rdo
                    .pdo_type
                    .replace("SPR ", "")
                    .trim()
                    .to_string();
                let volt_clean = if rdo.voltage.is_empty() {
                    "--".to_string()
                } else {
                    rdo.voltage.replace('-', "~")
                };
                let curr_clean = rdo.current.clone();
                *lock_unpoisoned(&state.active_pdo_index) = request_obj_pos;
                format!("{} {}V {}A", short_type, volt_clean, curr_clean)
            } else {
                *lock_unpoisoned(&state.active_pdo_index) = None;
                selected
            };
            drop(pdos_guard);
            let mut active_guard = lock_unpoisoned(&state.active_pdo);
            if *active_guard != next_active {
                *active_guard = next_active.clone();
                active_pdo_changed = Some(next_active);
            }
        }

        let idx = {
            let mut next_idx = lock_unpoisoned(&state.next_packet_index);
            let current = *next_idx;
            *next_idx = next_idx.saturating_add(1);
            current
        };
        let packet_sop = packet.sop.clone();
        let detail = packet.clone();
        let processed = ProcessedPacket {
            index: idx,
            time: now,
            name: packet.message_name.clone(),
            raw: packet.raw_hex.clone(),
            sop: packet.sop,
            summary: packet.summary,
            detail: Some(detail),
        };
        {
            let mut packets = lock_unpoisoned(&state.packets);
            if packets.len() >= MAX_IN_MEMORY_PACKETS {
                packets.pop_front();
            }
            packets.push_back(processed.clone());
        }
        let mut ver = lock_unpoisoned(&state.packet_version);
        *ver = ver.wrapping_add(1);
        drop(ver);

        let mut spec_rev_changed: Option<String> = None;
        if let Some(ref hdr) = packet.header {
            if hdr.spec_rev != "1.0" {
                let next_rev = format!("PD {}", hdr.spec_rev);
                let mut rev_guard = lock_unpoisoned(&state.spec_rev);
                if *rev_guard != next_rev {
                    *rev_guard = next_rev.clone();
                    spec_rev_changed = Some(next_rev);
                }
            }
        }

        let mut cable_changed: Option<CableInfo> = None;
        let mut source_changed: Option<SourceInfo> = None;
        if let Some(ref detail_pkt) = processed.detail {
            if let Some(ref vdm) = detail_pkt.vdm {
                if vdm.command == "Discover Identity" && vdm.vdm_type == "ACK"
                    && (packet_sop == "SOP'" || packet_sop == "SOP''")
                {
                    let info = parser::extract_cable_info(vdm);
                    *lock_unpoisoned(&state.cable_info) = info.clone();
                    cable_changed = Some(info);
                }
            }
            let prev_src = lock_unpoisoned(&state.source_info).clone();
            if let Some(info) = parser::extract_source_info_from_packet(detail_pkt, &prev_src) {
                *lock_unpoisoned(&state.source_info) = info.clone();
                source_changed = Some(info);
            }
        }

        // 默认写入 SQLite（后台线程异步批量提交，不阻塞 HID 排空）
        if let Some(db) = db {
            db.record_packet(processed);
            if spec_rev_changed.is_some()
                || active_pdo_changed.is_some()
                || cable_changed.is_some()
                || source_changed.is_some()
                || pdos_changed.is_some()
            {
                db.update_snapshot(
                    spec_rev_changed.clone(),
                    active_pdo_changed.clone(),
                    cable_changed.clone(),
                    source_changed.clone(),
                    pdos_changed,
                );
            }
            if let Some(ref pdo) = active_pdo_changed {
                db.record_event(
                    "pdo_change",
                    serde_json::json!({ "active_pdo": pdo }).to_string(),
                );
            }
            if let Some(ref cable) = cable_changed {
                if let Ok(json) = serde_json::to_string(cable) {
                    db.record_event("cable_detected", json);
                }
            }
            if let Some(ref source) = source_changed {
                if let Ok(json) = serde_json::to_string(source) {
                    db.record_event("source_detected", json);
                }
            }
        }
    }
}

// === 读取 + 解码 ===

pub fn read_and_decode(
    state: &HidState,
    db: Option<&DbState>,
    _current_threshold: f32,
    debug_enabled: bool,
) -> Result<bool, String> {
    if !debug_enabled {
        let mut log_guard = lock_unpoisoned(&state.debug_log);
        if log_guard.is_some() {
            *log_guard = None;
        }
    }

    let guard = lock_unpoisoned(&state.inner);
    let device = match guard.device.as_ref() {
        Some(d) => d,
        None => return Err("Device not connected".to_string()),
    };

    let mut buf = [0u8; INPUT_REPORT_SIZE + 1];
    let mut got_any = false;

    const MAX_DRAIN_FRAMES: usize = 64;
    let mut drained = 0usize;
    loop {
        if drained >= MAX_DRAIN_FRAMES {
            break;
        }
        let timeout = 0;
        match device.read_timeout(&mut buf, timeout) {
            Ok(len) if len > 0 => {
                got_any = true;
                drained += 1;
                let bytes = if len == INPUT_REPORT_SIZE + 1 {
                    &buf[1..len]
                } else {
                    &buf[..len]
                };
                process_frame_bytes(bytes, state, db, debug_enabled);
            }
            Ok(_) => break,
            Err(e) => {
                if debug_enabled {
                    append_debug_log(
                        state,
                        &format!("[{}] HID read error: {}", format_wall_clock(), e),
                    );
                }
                return Err(format!("HID read error: {}", e));
            }
        }
    }

    Ok(got_any)
}

// === 查询暂存数据 ===

pub fn get_device_info(state: &HidState) -> Option<DeviceInfo> {
    lock_unpoisoned(&state.current_device).clone()
}

pub fn get_electrical(state: &HidState) -> Option<ElectricalData> {
    lock_unpoisoned(&state.electrical).clone()
}

pub fn get_packets(state: &HidState) -> Vec<ProcessedPacket> {
    lock_unpoisoned(&state.packets).iter().cloned().collect()
}

pub fn get_packets_since(state: &HidState, since_index: u32) -> Vec<ProcessedPacket> {
    lock_unpoisoned(&state.packets)
        .iter()
        .filter(|p| p.index > since_index)
        .cloned()
        .collect()
}

pub fn get_packet_version(state: &HidState) -> u32 {
    *lock_unpoisoned(&state.packet_version)
}

pub fn get_pdos(state: &HidState) -> Vec<ParsedPdo> {
    lock_unpoisoned(&state.pdos).clone()
}

pub fn get_active_pdo(state: &HidState) -> String {
    lock_unpoisoned(&state.active_pdo).clone()
}

pub fn get_active_pdo_index(state: &HidState) -> Option<u8> {
    *lock_unpoisoned(&state.active_pdo_index)
}

pub fn get_cable_info(state: &HidState) -> CableInfo {
    lock_unpoisoned(&state.cable_info).clone()
}

pub fn get_source_info(state: &HidState) -> SourceInfo {
    lock_unpoisoned(&state.source_info).clone()
}

pub fn get_spec_rev(state: &HidState) -> String {
    lock_unpoisoned(&state.spec_rev).clone()
}

pub fn clear_packets(state: &HidState) {
    lock_unpoisoned(&state.packets).clear();
    *lock_unpoisoned(&state.next_packet_index) = 1;
    let mut ver = lock_unpoisoned(&state.packet_version);
    *ver = ver.wrapping_add(1);
    drop(ver);
    lock_unpoisoned(&state.pdos).clear();
    *lock_unpoisoned(&state.active_pdo) = "--".into();
    *lock_unpoisoned(&state.active_pdo_index) = None;
    *lock_unpoisoned(&state.cable_info) = CableInfo::default();
    *lock_unpoisoned(&state.source_info) = SourceInfo::default();
    *lock_unpoisoned(&state.spec_rev) = "--".into();
    *lock_unpoisoned(&state.start_time) = None;
}

fn format_relative_time(state: &HidState) -> String {
    let st = lock_unpoisoned(&state.start_time);
    if let Some(start) = *st {
        let elapsed = start.elapsed();
        let total_ms = elapsed.as_millis();
        let s = total_ms / 1000;
        let ms = total_ms % 1000;
        let m = s / 60;
        let s = s % 60;
        format!("{:02}:{:02}.{:03}", m, s, ms)
    } else {
        "00:00.000".into()
    }
}

fn format_wall_clock() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs();
    let ms = now.subsec_millis();
    let h = (secs / 3600) % 24;
    let m = (secs / 60) % 60;
    let s = secs % 60;
    format!("{:02}:{:02}:{:02}.{:03}", h, m, s, ms)
}

fn append_debug_log(state: &HidState, line: &str) {
    let mut file_guard = lock_unpoisoned(&state.debug_log);
    if file_guard.is_none() {
        if let Some(path) = debug_log_path() {
            *file_guard = OpenOptions::new().create(true).append(true).open(path).ok();
        }
    }
    if let Some(ref mut file) = *file_guard {
        let _ = writeln!(file, "{}", line);
    }
}

fn debug_log_path() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|dir| dir.join("k2-device.log")))
        .or_else(|| std::env::current_dir().ok().map(|dir| dir.join("k2-device.log")))
}
