use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

use crate::parser::{self, CableInfo, ElectricalData, K2_PRODUCT_ID, K2_VENDOR_ID, INPUT_REPORT_SIZE, ParsedPdo, SourceInfo};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub vendor_id: u16,
    pub product_id: u16,
    pub product_name: String,
    pub manufacturer: String,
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
    // 暂存区
    electrical: Mutex<Option<ElectricalData>>,
    packets: Mutex<Vec<ProcessedPacket>>,
    // 报文列表版本号：每次变化自增，前端据此避免周期性重复拉取大列表
    packet_version: Mutex<u32>,
    pdos: Mutex<Vec<ParsedPdo>>,
    active_pdo: Mutex<String>,
    active_pdo_index: Mutex<Option<u8>>,
    cable_info: Mutex<CableInfo>,
    source_info: Mutex<SourceInfo>,
    spec_rev: Mutex<String>,
    start_time: Mutex<Option<Instant>>,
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

impl HidState {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HidWrapper { device: None, api: None }),
            electrical: Mutex::new(None),
            packets: Mutex::new(Vec::new()),
            packet_version: Mutex::new(0),
            pdos: Mutex::new(Vec::new()),
            active_pdo: Mutex::new("--".into()),
            active_pdo_index: Mutex::new(None),
            cable_info: Mutex::new(CableInfo::default()),
            source_info: Mutex::new(SourceInfo::default()),
            spec_rev: Mutex::new("--".into()),
            start_time: Mutex::new(None),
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
                connected: false,
            });
        }
    }
    Ok(devices)
}

pub fn connect(state: &HidState) -> Result<DeviceInfo, String> {
    let api = HidApi::new().map_err(|e| format!("HID init failed: {}", e))?;

    // 先收集匹配的设备路径，避免 borrow checker 冲突
    let target_path = {
        let mut path = None;
        for dev_info in api.device_list() {
            if dev_info.vendor_id() == K2_VENDOR_ID && dev_info.product_id() == K2_PRODUCT_ID {
                path = Some(dev_info.path().to_owned());
                break;
            }
        }
        path
    };

    let target_path = target_path.ok_or("WITRN K2 device not found".to_string())?;

    // 用路径重新打开设备
    let device = api
        .open_path(&target_path)
        .map_err(|e| format!("Open device failed: {}", e))?;

    let info = DeviceInfo {
        vendor_id: K2_VENDOR_ID,
        product_id: K2_PRODUCT_ID,
        product_name: device
            .get_product_string()
            .unwrap_or_else(|_| None)
            .unwrap_or("WITRN K2".to_string()),
        manufacturer: device
            .get_manufacturer_string()
            .unwrap_or_else(|_| None)
            .unwrap_or("WITRN".to_string()),
        connected: true,
    };

    let mut guard = state.inner.lock().unwrap();
    guard.device = Some(device);
    guard.api = Some(api);
    // 清空暂存
    *state.electrical.lock().unwrap() = None;
    state.packets.lock().unwrap().clear();
    *state.packet_version.lock().unwrap() += 1;
    state.pdos.lock().unwrap().clear();
    *state.cable_info.lock().unwrap() = CableInfo::default();
    *state.source_info.lock().unwrap() = SourceInfo::default();
    *state.spec_rev.lock().unwrap() = "--".into();
    *state.active_pdo_index.lock().unwrap() = None;
    *state.start_time.lock().unwrap() = None;

    Ok(info)
}

pub fn disconnect(state: &HidState) {
    let mut guard = state.inner.lock().unwrap();
    guard.device = None;
    guard.api = None;
    *state.electrical.lock().unwrap() = None;
    *state.start_time.lock().unwrap() = None;
    *state.active_pdo_index.lock().unwrap() = None;
    // 保留 packets、pdos、cable_info、source_info、spec_rev
}

fn process_frame_bytes(bytes: &[u8], state: &HidState, debug_enabled: bool) {
    let hex: String = bytes.iter().map(|b| format!("{:02X}", b)).collect();
    if debug_enabled {
        append_debug_log(&format!("[{}] HID len={} raw={}", format_wall_clock(), bytes.len(), hex));
    }

    // 电参数据：持续更新实时显示值
    if bytes.len() >= 57 {
        let elec = parser::parse_electrical(bytes);
        *state.electrical.lock().unwrap() = Some(elec);
    }

    // PD 报文：后台持续记录，实时分发到 PDO/包列表
    if bytes.first() == Some(&0xFE) {
        let mut packet = parser::parse_full_packet(&hex);
        if debug_enabled {
            append_debug_log(&format!("[{}] PD name={} raw={}", format_wall_clock(), packet.message_name, hex));
        }

        // 首次收到 PD 数据时记录起始时间
        {
            let mut st = state.start_time.lock().unwrap();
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

        // 在 Source_Capabilities move packet.pdos 之前，提取 RDO ObjPos 并补全电压
        let request_obj_pos: Option<u8> = if packet.message_name == "Request" || packet.message_name == "EPR_Request" {
            packet.pdos.first().map(|p| p.index)
        } else {
            None
        };

        if packet.message_name == "Source_Capabilities" || packet.message_name == "EPR_Source_Capabilities" {
            // 只在解析出有效 PDO 时更新，避免 chunk 重组失败导致空列表覆盖已有完整数据
            if !packet.pdos.is_empty() {
                let current_len = state.pdos.lock().unwrap().len();
                let new_len = packet.pdos.len();
                // 新数据 PDO 数量 ≥ 当前已存，则覆盖（更完整的数据优先）
                if new_len >= current_len {
                    *state.pdos.lock().unwrap() = packet.pdos.clone();
                }
            }
        } else if let Some(obj_pos) = request_obj_pos {
            // 用 RDO ObjPos 匹配已存 PDO：补全电压 + 格式化 handshake
            let pdos_guard = state.pdos.lock().unwrap();
            if let Some(matched) = pdos_guard.iter().find(|p| p.index == obj_pos) {
                // 补全 Fixed RDO 缺失的电压（来自 Source Cap PDO）
                // PPS/AVS 的 RDO 自带实际协商电压，不覆盖
                if let Some(rdo_pdo) = packet.pdos.first_mut() {
                    if rdo_pdo.voltage.is_empty() {
                        rdo_pdo.voltage = matched.voltage.clone();
                    }
                }
                // 格式化协议卡片：类型来自 PDO，电压电流来自 RDO（实际协商值）
                let rdo = packet.pdos.first().unwrap();
                // 去掉 SPR/EPR 前缀，统一为短类型名（颜色区分由前端 PDO type class 处理）
                let short_type = matched.pdo_type
                    .replace("SPR ", "")
                    .replace("EPR ", "");
                let volt = rdo.voltage
                    .replace("-", "~");
                let curr = rdo.current.clone();
                *state.active_pdo.lock().unwrap() = format!("{} {}V {}A", short_type, volt, curr);
                *state.active_pdo_index.lock().unwrap() = Some(obj_pos);
            } else {
                // Fallback: no matching PDO in stored caps (e.g. chunk reassembly failed)
                // → format a clean display from the RDO PDO directly
                if let Some(rdo) = packet.pdos.first() {
                    let short_type = rdo.pdo_type
                        .replace("SPR ", "").replace("EPR ", "").trim().to_string();
                    let volt_clean = if rdo.voltage.is_empty() {
                        "--".to_string()
                    } else {
                        rdo.voltage.replace("-", "~")
                    };
                    let curr_clean = rdo.current.clone();
                    *state.active_pdo.lock().unwrap() =
                        format!("{} {}V {}A", short_type, volt_clean, curr_clean);
                    *state.active_pdo_index.lock().unwrap() = request_obj_pos;
                } else {
                    *state.active_pdo.lock().unwrap() = selected;
                    *state.active_pdo_index.lock().unwrap() = None;
                }
            }
        }

        let mut packets = state.packets.lock().unwrap();
        let idx = packets.len() as u32 + 1;
        let packet_sop = packet.sop.clone();
        let detail = packet.clone();
        packets.push(ProcessedPacket {
            index: idx,
            time: now,
            name: packet.message_name.clone(),
            raw: packet.raw_hex.clone(),
            sop: packet.sop,
            summary: packet.summary,
            detail: Some(detail),
        });
        drop(packets);
        *state.packet_version.lock().unwrap() += 1;

        if let Some(ref hdr) = packet.header {
            if hdr.spec_rev != "1.0" {
                *state.spec_rev.lock().unwrap() = format!("PD {}", hdr.spec_rev);
            }
        }

        if let Some(ref vdm) = packet.vdm {
            if vdm.command == "Discover Identity" && vdm.vdm_type == "ACK" {
                // SOP' / SOP'' → 线缆信息；SOP → 充电头信息，避免互相覆盖
                if packet_sop == "SOP'" || packet_sop == "SOP''" {
                    *state.cable_info.lock().unwrap() = parser::extract_cable_info(vdm);
                } else {
                    *state.source_info.lock().unwrap() = parser::extract_source_info(vdm);
                }
            }
        }
    }
}

// === 读取 + 解码 ===
// 一次调用内循环读取 HID 缓冲区所有可用帧，避免 PD 协商时的密集报文丢失
// 全部使用 0 超时非阻塞排空：命令在主线程执行，任何阻塞都会抢占
// 窗口拖动/渲染的消息循环（此前 200ms 阻塞读取正是拖动偶发卡顿的根因）

pub fn read_and_decode(state: &HidState, _current_threshold: f32, debug_enabled: bool) -> Result<bool, String> {
    let guard = state.inner.lock().unwrap();
    if guard.device.is_none() {
        return Err("Device not connected".to_string());
    }

    let device = guard.device.as_ref().unwrap();
    let mut buf = [0u8; INPUT_REPORT_SIZE + 1];
    let mut got_any = false;

    loop {
        // 非阻塞：仅排空当前缓冲区中已到达的帧，由前端定时器再次调用
        let timeout = 0;
        match device.read_timeout(&mut buf, timeout) {
            Ok(len) if len > 0 => {
                got_any = true;

                // 根据读取长度判断是否有 Report ID:
                // len == 65 (64+1) → 有 Report ID，跳过 buf[0]
                // len == 64        → 无 Report ID，从 buf[0] 开始
                let bytes = if len == INPUT_REPORT_SIZE + 1 {
                    &buf[1..len]
                } else {
                    &buf[..len]
                };

                process_frame_bytes(bytes, state, debug_enabled);
            }
            // 没有更多数据，退出循环
            Ok(_) => break,
            // 读取错误（设备可能已断开），返回 Err 让前端计数处理
            Err(e) => {
                if debug_enabled {
                    append_debug_log(&format!("[{}] HID read error: {}", format_wall_clock(), e));
                }
                return Err(format!("HID read error: {}", e));
            }
        }
    }

    Ok(got_any)
}

// === 查询暂存数据 ===

pub fn get_electrical(state: &HidState) -> Option<ElectricalData> {
    state.electrical.lock().unwrap().clone()
}

pub fn get_packets(state: &HidState) -> Vec<ProcessedPacket> {
    state.packets.lock().unwrap().clone()
}

pub fn get_packet_version(state: &HidState) -> u32 {
    *state.packet_version.lock().unwrap()
}

pub fn get_pdos(state: &HidState) -> Vec<ParsedPdo> {
    state.pdos.lock().unwrap().clone()
}

pub fn get_active_pdo(state: &HidState) -> String {
    state.active_pdo.lock().unwrap().clone()
}

pub fn get_active_pdo_index(state: &HidState) -> Option<u8> {
    *state.active_pdo_index.lock().unwrap()
}

pub fn get_cable_info(state: &HidState) -> CableInfo {
    state.cable_info.lock().unwrap().clone()
}

pub fn get_source_info(state: &HidState) -> SourceInfo {
    state.source_info.lock().unwrap().clone()
}

pub fn get_spec_rev(state: &HidState) -> String {
    state.spec_rev.lock().unwrap().clone()
}

pub fn clear_packets(state: &HidState) {
    state.packets.lock().unwrap().clear();
    *state.packet_version.lock().unwrap() += 1;
}

fn format_relative_time(state: &HidState) -> String {
    let st = state.start_time.lock().unwrap();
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
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let secs = now.as_secs();
    let ms = now.subsec_millis();
    let h = (secs / 3600) % 24;
    let m = (secs / 60) % 60;
    let s = secs % 60;
    format!("{:02}:{:02}:{:02}.{:03}", h, m, s, ms)
}

fn append_debug_log(line: &str) {
    let log_path = debug_log_path();
    if let Some(path) = log_path {
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(file, "{}", line);
        }
    }
}

fn debug_log_path() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|dir| dir.join("k2-device.log")))
        .or_else(|| std::env::current_dir().ok().map(|dir| dir.join("k2-device.log")))
}
