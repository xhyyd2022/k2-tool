use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

use byteorder::{ByteOrder, LittleEndian};
use serde::{Deserialize, Serialize};

pub const K2_VENDOR_ID: u16 = 0x0716;
pub const K2_PRODUCT_ID: u16 = 0x5060;
pub const INPUT_REPORT_SIZE: usize = 64;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CableInfo {
    pub vid: String,
    pub pid: String,
    pub hw_version: String,
    pub fw_version: String,
    pub cable_type: String,
    pub latency: String,
    pub max_voltage: String,
    pub resistance: String,
    pub input_current: String,
    pub speed: String,
    pub power: String,
    pub length: String,
}

impl Default for CableInfo {
    fn default() -> Self {
        Self {
            vid: "--".into(), pid: "--".into(),
            hw_version: "--".into(), fw_version: "--".into(),
            cable_type: "--".into(), latency: "--".into(),
            max_voltage: "--".into(), resistance: "--".into(),
            input_current: "--".into(), speed: "--".into(),
            power: "--".into(), length: "--".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceInfo {
    pub vid: String,
    pub pid: String,
    pub bcd_device: String,
    pub hw_version: String,
    pub fw_version: String,
    pub product_type: String,
    pub speed: String,
    pub power: String,
    pub manufacturer: String,
}

impl Default for SourceInfo {
    fn default() -> Self {
        Self {
            vid: "--".into(), pid: "--".into(), bcd_device: "--".into(),
            hw_version: "--".into(), fw_version: "--".into(),
            product_type: "--".into(), speed: "--".into(),
            power: "--".into(), manufacturer: "--".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyValueField {
    pub key: String,
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElectricalData {
    pub voltage: f32,
    pub current: f32,
    pub power: f32,
    pub cc1: f32,
    pub cc2: f32,
    pub d_plus: f32,
    pub d_minus: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RdoDetail {
    pub obj_pos: u8,
    pub rdo_type: String,
    pub op_current: Option<f32>,
    pub max_current: Option<f32>,
    pub op_power: Option<f32>,
    pub max_power: Option<f32>,
    pub output_voltage: Option<f32>,
    pub give_back: bool,
    pub cap_mismatch: bool,
    pub usb_comm: bool,
    pub no_suspend: bool,
    pub unchunked: bool,
    pub epr_capable: bool,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedPdo {
    pub index: u8,
    pub pdo_type: String,
    pub voltage: String,
    pub current: String,
    pub raw: String,
    pub flags: Vec<String>,
    pub role: String,
    pub min_voltage: Option<f32>,
    pub max_voltage: Option<f32>,
    pub max_current: Option<f32>,
    pub max_power: Option<f32>,
    pub peak_current: Option<String>,
    pub pdp: Option<u32>,
    pub is_epr: bool,
    pub description: String,
    pub rdo_detail: Option<RdoDetail>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedPdPacket {
    pub message_name: String,
    pub sop: String,
    pub header: Option<PdHeaderDetail>,
    pub pdos: Vec<ParsedPdo>,
    pub vdm: Option<VdmDetail>,
    pub fields: Vec<KeyValueField>,
    pub summary: String,
    pub raw_hex: String,
    pub payload_length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdHeaderDetail {
    pub extended: bool,
    pub num_objects: u8,
    pub message_id: u8,
    pub power_role: String,
    pub spec_rev: String,
    pub data_role: String,
    pub message_type: u8,
    pub message_type_name: String,
    pub header_raw: String,
    pub ext_header: Option<ExtendedHeader>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtendedHeader {
    pub chunked: bool,
    pub data_size: u16,
    pub chunk_number: u8,
    pub request_chunk: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DpAltModeDetail {
    pub kind: String,
    pub fields: Vec<KeyValueField>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VdmDetail {
    pub svid: String,
    pub svdm_version: String,
    pub obj_pos: Option<u8>,
    pub vdm_type: String,
    pub command: String,
    pub command_type: String,
    pub raw: String,
    // Discover Identity
    pub id_header: Option<VdmIdHeader>,
    pub cert_stat: Option<VdmCertStat>,
    pub product: Option<VdmProduct>,
    pub cable_vdo: Option<VdmCableVdo>,
    pub ama_vdo: Option<VdmAmaVdo>,
    // Discover SVIDs / Modes / DisplayPort Alt Mode
    pub svids: Vec<String>,
    pub modes: Vec<String>,
    pub dp_detail: Option<DpAltModeDetail>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VdmIdHeader {
    pub usb_vid: String,
    pub pid: String,
    pub bcd_device: String,
    pub is_product: bool,
    pub usb_host: bool,
    pub usb_device: bool,
    pub modal_op: String,
    pub product_type: String,
    pub dfp_product_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VdmCertStat {
    pub xid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VdmProduct {
    pub hw_version: String,
    pub fw_version: String,
    pub cable_type: String,
    pub latency: String,
    pub input_current: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VdmCableVdo {
    pub hw_version: String,
    pub fw_version: String,
    pub cable_type: String,
    pub latency: String,
    pub max_voltage: String,
    pub resistance: String,
    pub input_current: String,
    pub length: String,
    pub vdo_version: String,
    pub connector: String,
    pub termination: String,
    pub epr_capable: bool,
    pub speed: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VdmAmaVdo {
    pub hw_version: String,
    pub fw_version: String,
    pub cable_type: String,
    pub latency: String,
    pub max_voltage: String,
    pub input_current: String,
}

// === Chunked Extended Message 重组缓冲区 ===

/// 单个 chunk 条目的缓冲区
struct ChunkEntry {
    data_size: u16,
    total_chunks: u8,
    chunks: HashMap<u8, Vec<u8>>,
    last_update: Instant,
}

/// 全局 chunk 重组表，按 message_type 索引（参考 PD Sniffer: 不同 chunk 的 message_id 可能不同，不能用它做 key）
static CHUNK_BUFFER: std::sync::LazyLock<Mutex<HashMap<u8, ChunkEntry>>> =
    std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));

/// 单个 chunk 最大有效载荷（K2 HID report 限制 ≈ 26 字节）
const MAX_CHUNK_PAYLOAD: usize = 26;

/// chunk 超时清理时间（秒）
const CHUNK_TIMEOUT_SECS: u64 = 5;

/// 尝试重组 chunked 扩展消息的数据对象
///
/// - 如果该 chunk 是首片 (`chunk_number == 0`)，创建新的缓冲区条目
/// - 将当前 chunk 的数据追加到缓冲区
/// - 当收齐所有 chunk 后，拼接并返回完整的 data objects 字节数组
/// - 未收齐则返回 `None`（数据已缓存）
fn try_reassemble_chunks_in(
    buffers: &mut HashMap<u8, ChunkEntry>,
    message_type: u8,
    data_size: u16,
    chunk_number: u8,
    chunk_payload: &[u8],
) -> Option<Vec<u8>> {
    // 清理超时条目（5 秒未更新视为废弃）
    buffers.retain(|_, entry| entry.last_update.elapsed().as_secs() < CHUNK_TIMEOUT_SECS);

    let key = message_type;
    let total_chunks = (data_size as usize).div_ceil(MAX_CHUNK_PAYLOAD) as u8;
    if total_chunks == 0 || chunk_number >= total_chunks {
        return None;
    }

    if chunk_number == 0 {
        buffers.insert(
            key,
            ChunkEntry {
                data_size,
                total_chunks,
                chunks: HashMap::new(),
                last_update: Instant::now(),
            },
        );
    }

    let entry = buffers.get_mut(&key)?;

    entry.chunks.insert(chunk_number, chunk_payload.to_vec());
    entry.last_update = Instant::now();

    // 检查是否收集完毕（所有 chunk 都必须存在，缺片 ⇒ 失败）
    if entry.chunks.len() as u8 >= entry.total_chunks {
        let target_size = entry.data_size as usize;
        let mut result = vec![0u8; target_size];
        let mut offset: usize = 0;
        for i in 0..entry.total_chunks {
            match entry.chunks.get(&i) {
                Some(chunk) => {
                    let remaining = target_size.saturating_sub(offset);
                    if remaining == 0 {
                        break;
                    }
                    let copy_len = std::cmp::min(chunk.len(), remaining);
                    result[offset..offset + copy_len].copy_from_slice(&chunk[..copy_len]);
                    offset += copy_len;
                }
                None => {
                    // 缺片 → 重组失败（参考项目也返回 null）
                    return None;
                }
            }
        }
        buffers.remove(&key);
        Some(result)
    } else {
        None
    }
}

fn try_reassemble_chunks(
    message_type: u8,
    data_size: u16,
    chunk_number: u8,
    chunk_payload: &[u8],
) -> Option<Vec<u8>> {
    let mut buffers = CHUNK_BUFFER.lock().unwrap_or_else(|e| e.into_inner());
    try_reassemble_chunks_in(&mut buffers, message_type, data_size, chunk_number, chunk_payload)
}

/// 清空 chunk 重组缓冲区（设备断开时调用）
pub fn clear_chunk_buffer() {
    if let Ok(mut buffers) = CHUNK_BUFFER.lock() {
        buffers.clear();
    }
}

// === K2 帧头剥离 ===
fn strip_k2_frame(data: &[u8]) -> (Vec<u8>, String) {
    if data.len() < 2 || data[0] != 0xFE {
        return (data.to_vec(), "SOP".into());
    }
    if data.len() < 3 {
        return (vec![], "SOP".into());
    }
    match data[2] {
        0xE0 => (data[3..].to_vec(), "SOP".into()),
        0xC0 => (data[3..].to_vec(), "SOP'".into()),
        0xA0 => (data[3..].to_vec(), "SOP''".into()),
        _ => (data[3..].to_vec(), "SOP".into()),
    }
}

// === PD Header 解析 ===
fn parse_header(pd: &[u8], sop: &str) -> Option<PdHeaderDetail> {
    if pd.len() < 2 { return None; }
    let hw = pd[0] as u16 | ((pd[1] as u16) << 8);
    let msg_type = (hw & 0x1F) as u8;
    let num_obj = ((hw >> 12) & 0x7) as u8;
    let extended = (hw >> 15) & 1 != 0;

    let ext_header = if extended && pd.len() >= 4 {
        let eh = pd[2] as u16 | ((pd[3] as u16) << 8);
        Some(ExtendedHeader {
            chunked: (eh >> 15) & 1 != 0,
            data_size: eh & 0x1FF,
            chunk_number: ((eh >> 11) & 0xF) as u8,
            request_chunk: (eh >> 10) & 1 != 0,
        })
    } else {
        None
    };

    // SOP'/SOP'' 的电源角色和数据角色含义不同
    // Cable Plug 没有真正的 DFP/UFP 数据角色，显示 "--"
    let is_sop_prime = sop == "SOP'" || sop == "SOP''";
    let (power_role, data_role) = if is_sop_prime {
        (
            // PD spec: SOP' B8=0→From DFP/UFP, B8=1→From Cable Plug
            if (hw >> 8) & 1 != 0 { "Cable/VPD".into() } else { "DFP/UFP".into() },
            "--".into(),
        )
    } else {
        (
            if (hw >> 8) & 1 != 0 { "Source".into() } else { "Sink".into() },
            if (hw >> 5) & 1 != 0 { "DFP".into() } else { "UFP".into() },
        )
    };

    Some(PdHeaderDetail {
        extended,
        num_objects: num_obj,
        message_id: ((hw >> 9) & 0x7) as u8,
        power_role,
        spec_rev: match (hw >> 6) & 0x3 { 0 => "1.0", 1 => "2.0", _ => "3.x" }.into(),
        data_role,
        message_type: msg_type,
        message_type_name: get_message_type_name(msg_type, num_obj, extended),
        header_raw: format!("0x{:04X}", hw),
        ext_header,
    })
}

fn get_message_type_name(msg_type: u8, num_obj: u8, extended: bool) -> String {
    if extended {
        match msg_type {
            1 => "Source_Capabilities_Extended",
            2 => "Status",
            3 => "Get_Battery_Cap",
            4 => "Get_Battery_Status",
            5 => "Battery_Capabilities",
            6 => "Get_Manufacturer_Info",
            7 => "Manufacturer_Info",
            8 => "Security_Request",
            9 => "Security_Response",
            10 => "Firmware_Update_Request",
            11 => "Firmware_Update_Response",
            12 => "PPS_Status",
            13 => "Country_Info",
            14 => "Country_Codes",
            15 => "Sink_Capabilities_Extended",
            16 => "Extended_Control",
            17 => "EPR_Source_Capabilities",
            18 => "EPR_Sink_Capabilities",
            30 => "Vendor_Defined_Extended",
            _ => "Unknown_Extended",
        }
    } else if num_obj == 0 {
        match msg_type {
            1 => "GoodCRC", 2 => "GotoMin", 3 => "Accept", 4 => "Reject",
            5 => "Ping", 6 => "PS_RDY", 7 => "Get_Source_Cap", 8 => "Get_Sink_Cap",
            9 => "DR_Swap", 10 => "PR_Swap", 11 => "VCONN_Swap", 12 => "Wait",
            13 => "Soft_Reset", 14 => "Data_Reset", 15 => "Data_Reset_Complete",
            16 => "Not_Supported", 17 => "Get_Source_Cap_Extended", 18 => "Get_Status",
            19 => "FR_Swap", 20 => "Get_PPS_Status", 21 => "Get_Country_Codes",
            22 => "Get_Sink_Cap_Extended", 23 => "Get_Source_Info", 24 => "Get_Revision",
            _ => "Unknown_Control",
        }
    } else {
        match msg_type {
            1 => "Source_Capabilities", 2 => "Request", 3 => "BIST",
            4 => "Sink_Capabilities", 5 => "Battery_Status", 6 => "Alert",
            7 => "Get_Country_Info", 8 => "Enter_USB", 9 => "EPR_Request",
            10 => "EPR_Mode", 11 => "Source_Info", 12 => "Revision",
            15 => "Vendor_Defined", 16 => "EPR_Source_Capabilities",
            17 => "EPR_Sink_Capabilities", _ => "Unknown_Data",
        }
    }.into()
}

// === PDO 解析 (USB PD 3.2) ===
fn peak_current_desc(peak: u32) -> Option<String> {
    match peak {
        1 => Some("150%/1ms, 125%/2ms, 110%/10ms".into()),
        2 => Some("200%/1ms, 150%/2ms, 125%/10ms".into()),
        3 => Some("200%/1ms, 175%/2ms, 150%/10ms".into()),
        _ => None,
    }
}

fn empty_pdo(index: u8, pdo_type: &str, dword: u32, role: &str) -> ParsedPdo {
    ParsedPdo {
        index,
        pdo_type: pdo_type.into(),
        voltage: "-".into(),
        current: "-".into(),
        raw: format!("0x{:08X}", dword),
        flags: vec![],
        role: role.into(),
        min_voltage: None,
        max_voltage: None,
        max_current: None,
        max_power: None,
        peak_current: None,
        pdp: None,
        is_epr: false,
        description: String::new(),
        rdo_detail: None,
    }
}

fn parse_fixed_pdo(dword: u32, is_epr: bool, is_sink: bool) -> ParsedPdo {
    let voltage = ((dword >> 10) & 0x3FF) as f32 * 0.05;
    let current = (dword & 0x3FF) as f32 * 0.01;
    let mut flags = vec![];
    let mut desc_parts = vec![];
    let mut peak_desc = None;

    if (dword >> 29) & 1 != 0 {
        flags.push("DRP".into());
        desc_parts.push("Dual-Role Power".into());
    }
    if is_sink {
        // Sink Fixed PDO (PD 3.2 Table 6-14)
        if (dword >> 28) & 1 != 0 {
            flags.push("HigherCap".into());
            desc_parts.push("Requires >5V for full power".into());
        }
        if (dword >> 27) & 1 != 0 {
            flags.push("ExtPwr".into());
            desc_parts.push("Unconstrained Power".into());
        }
        if (dword >> 26) & 1 != 0 {
            flags.push("USBComm".into());
            desc_parts.push("USB Comms Capable".into());
        }
        if (dword >> 25) & 1 != 0 {
            flags.push("DRD".into());
            desc_parts.push("Dual-Role Data".into());
        }
        let frs = (dword >> 23) & 0x3;
        match frs {
            1 => {
                flags.push("FRS:Default".into());
                desc_parts.push("Fast Role Swap: Default USB".into());
            }
            2 => {
                flags.push("FRS:1.5A".into());
                desc_parts.push("Fast Role Swap: 1.5A@5V".into());
            }
            3 => {
                flags.push("FRS:3.0A".into());
                desc_parts.push("Fast Role Swap: 3.0A@5V".into());
            }
            _ => {}
        }
    } else {
        // Source Fixed PDO (PD 3.2 Table 6-9)
        if (dword >> 28) & 1 != 0 {
            flags.push("USBSusp".into());
            desc_parts.push("USB Suspend Supported".into());
        }
        if (dword >> 27) & 1 != 0 {
            flags.push("ExtPwr".into());
            desc_parts.push("Unconstrained Power".into());
        }
        if (dword >> 26) & 1 != 0 {
            flags.push("USBComm".into());
            desc_parts.push("USB Comms Capable".into());
        }
        if (dword >> 25) & 1 != 0 {
            flags.push("DRD".into());
            desc_parts.push("Dual-Role Data".into());
        }
        if (dword >> 24) & 1 != 0 {
            flags.push("Unchunked".into());
            desc_parts.push("Unchunked Ext Msg".into());
        }
        if (dword >> 23) & 1 != 0 {
            flags.push("EPR".into());
            desc_parts.push("EPR Mode Capable".into());
        }
        let peak = (dword >> 20) & 0x3;
        if peak > 0 {
            flags.push(format!("Peak:{}", peak));
            peak_desc = peak_current_desc(peak);
            if let Some(ref pd) = peak_desc {
                desc_parts.push(format!("Peak: {}", pd));
            }
        }
    }

    let pdo_type = if is_epr { "EPR Fixed" } else { "Fixed" };
    let power = voltage * current;

    ParsedPdo {
        index: 0,
        pdo_type: pdo_type.into(),
        voltage: format!("{:.2}", voltage),
        current: format!("{:.2}", current),
        raw: format!("0x{:08X}", dword),
        flags,
        role: if is_sink { "Sink" } else { "Source" }.into(),
        min_voltage: Some(voltage),
        max_voltage: Some(voltage),
        max_current: Some(current),
        max_power: Some(power),
        peak_current: peak_desc,
        pdp: None,
        is_epr,
        description: desc_parts.join(" · "),
        rdo_detail: None,
    }
}

fn parse_apdo(dword: u32, is_sink: bool) -> ParsedPdo {
    let apdo_type = (dword >> 28) & 0x3;
    let role = if is_sink { "Sink" } else { "Source" };
    match apdo_type {
        0 => {
            // SPR PPS (PD 3.2 Table 6-11 / 6-17)
            // [27]=PwrLimited [24:17]=MaxV(8-bit,100mV) [15:8]=MinV(8-bit,100mV) [6:0]=MaxC(7-bit,50mA)
            let max_v = ((dword >> 17) & 0xFF) as f32 * 0.1;
            let min_v = ((dword >> 8) & 0xFF) as f32 * 0.1;
            let max_c = (dword & 0x7F) as f32 * 0.05;
            let mut flags = vec!["PPS".into()];
            let mut desc = "Programmable Power Supply".to_string();
            if !is_sink && (dword >> 27) & 1 != 0 {
                flags.push("PwrLimited".into());
                desc.push_str(" · Power Limited");
            }
            ParsedPdo {
                index: 0,
                pdo_type: "SPR PPS".into(),
                voltage: format!("{:.1}-{:.1}", min_v, max_v),
                current: format!("{:.2}", max_c),
                raw: format!("0x{:08X}", dword),
                flags,
                role: role.into(),
                min_voltage: Some(min_v),
                max_voltage: Some(max_v),
                max_current: Some(max_c),
                max_power: Some(max_v * max_c),
                peak_current: None,
                pdp: None,
                is_epr: false,
                description: desc,
                rdo_detail: None,
            }
        }
        1 => {
            // EPR AVS (PD 3.2 Table 6-13 / 6-19)
            // [27:26]=PeakCurrent [25:17]=MaxV(9-bit,100mV) [15:8]=MinV(8-bit,100mV) [7:0]=PDP(8-bit,1W)
            let max_v = ((dword >> 17) & 0x1FF) as f32 * 0.1;
            let min_v = ((dword >> 8) & 0xFF) as f32 * 0.1;
            let pdp = dword & 0xFF;
            let mut flags = vec!["EPR".into(), "AVS".into()];
            let mut desc_parts = vec!["Adjustable Voltage Supply (100mV)".to_string()];
            let peak = (dword >> 26) & 0x3;
            let peak_desc = if !is_sink && peak > 0 {
                flags.push(format!("Peak:{}", peak));
                let pd = peak_current_desc(peak);
                if let Some(ref d) = pd {
                    desc_parts.push(format!("Peak: {}", d));
                }
                pd
            } else {
                None
            };
            ParsedPdo {
                index: 0,
                pdo_type: "EPR AVS".into(),
                voltage: format!("{:.1}-{:.1}", min_v, max_v),
                current: format!("{}W", pdp),
                raw: format!("0x{:08X}", dword),
                flags,
                role: role.into(),
                min_voltage: Some(min_v),
                max_voltage: Some(max_v),
                max_current: if max_v > 0.0 {
                    Some(pdp as f32 / max_v)
                } else {
                    None
                },
                max_power: Some(pdp as f32),
                peak_current: peak_desc,
                pdp: Some(pdp),
                is_epr: true,
                description: desc_parts.join(" · "),
                rdo_detail: None,
            }
        }
        2 => {
            // SPR AVS (PD 3.2 Table 6-12 / 6-18)
            // [27:26]=PeakCurrent [19:10]=MaxC@9V-15V(10-bit,10mA) [9:0]=MaxC@15V-20V(10-bit,10mA)
            let max_c_15 = ((dword >> 10) & 0x3FF) as f32 * 0.01;
            let max_c_20 = (dword & 0x3FF) as f32 * 0.01;
            let max_p = (15.0 * max_c_15).max(20.0 * max_c_20);
            let mut flags = vec!["AVS".into()];
            let mut desc_parts = vec![format!(
                "9-15V {:.2}A / 15-20V {:.2}A",
                max_c_15, max_c_20
            )];
            let peak = (dword >> 26) & 0x3;
            let peak_desc = if !is_sink && peak > 0 {
                flags.push(format!("Peak:{}", peak));
                let pd = peak_current_desc(peak);
                if let Some(ref d) = pd {
                    desc_parts.push(format!("Peak: {}", d));
                }
                pd
            } else {
                None
            };
            ParsedPdo {
                index: 0,
                pdo_type: "SPR AVS".into(),
                voltage: "9-20".into(),
                current: format!("{:.2}/{:.2}", max_c_15, max_c_20),
                raw: format!("0x{:08X}", dword),
                flags,
                role: role.into(),
                min_voltage: Some(9.0),
                max_voltage: Some(20.0),
                max_current: Some(max_c_15.max(max_c_20)),
                max_power: Some(max_p),
                peak_current: peak_desc,
                pdp: None,
                is_epr: false,
                description: desc_parts.join(" · "),
                rdo_detail: None,
            }
        }
        _ => empty_pdo(0, "Reserved", dword, role),
    }
}

pub fn is_pdo_message(extended: bool, message_type: u8) -> bool {
    if extended {
        // Extended: 17=EPR_Source_Capabilities, 18=EPR_Sink_Capabilities
        // 注意: 1=Source_Capabilities_Extended (SCEDB), 4=Get_Battery_Status 不是 PDO!
        message_type == 17 || message_type == 18
    } else {
        // Non-extended: 1=Source_Capabilities, 4=Sink_Capabilities, 16/17=K2 EPR compat
        matches!(message_type, 1 | 4 | 16 | 17)
    }
}

pub fn is_sink_pdo_message(extended: bool, message_type: u8) -> bool {
    if extended {
        message_type == 18
    } else {
        message_type == 4 || message_type == 17
    }
}

pub fn is_epr_pdo_message(extended: bool, message_type: u8) -> bool {
    if extended {
        message_type == 17 || message_type == 18
    } else {
        message_type == 16 || message_type == 17
    }
}

#[allow(dead_code)]
pub fn parse_pdos_from_data(data: &[u8]) -> Vec<ParsedPdo> {
    parse_pdos_from_data_inner(data, None)
}

fn parse_pdos_from_data_inner(
    data: &[u8],
    chunk_buf: Option<&mut HashMap<u8, ChunkEntry>>,
) -> Vec<ParsedPdo> {
    let (pd, sop) = strip_k2_frame(data);
    if pd.len() < 4 {
        return vec![];
    }

    let header = match parse_header(&pd, &sop) {
        Some(h) => h,
        None => return vec![],
    };

    if !is_pdo_message(header.extended, header.message_type) {
        return vec![];
    }
    if !header.extended && header.num_objects == 0 {
        return vec![];
    }

    let data_offset = if header.extended { 4 } else { 2 };
    if data_offset > pd.len() {
        return vec![];
    }

    let is_epr = is_epr_pdo_message(header.extended, header.message_type);
    let is_sink = is_sink_pdo_message(header.extended, header.message_type);

    if let Some(ref ext) = header.ext_header {
        if ext.chunked {
            let chunk_len = (header.num_objects as usize * 4).saturating_sub(2);
            let chunk_end = std::cmp::min(data_offset + chunk_len, pd.len());
            let chunk_payload = &pd[data_offset..chunk_end];
            if ext.request_chunk {
                return vec![];
            }
            let reassembled = match chunk_buf {
                Some(buf) => try_reassemble_chunks_in(
                    buf,
                    header.message_type,
                    ext.data_size,
                    ext.chunk_number,
                    chunk_payload,
                ),
                None => try_reassemble_chunks(
                    header.message_type,
                    ext.data_size,
                    ext.chunk_number,
                    chunk_payload,
                ),
            };
            if let Some(complete_data) = reassembled {
                return parse_pdo_list(&complete_data, is_epr, is_sink, ext.data_size, 0);
            }
            if ext.chunk_number == 0 {
                return parse_pdo_list(chunk_payload, is_epr, is_sink, 0, 0);
            }
            return vec![];
        }
    }

    let payload = &pd[data_offset..];
    parse_pdo_list(payload, is_epr, is_sink, 0, header.num_objects)
}

/// 解析 PDO 列表（支持 Source/Sink、SPR/EPR、普通/chunked 重组）
fn parse_pdo_list(
    payload: &[u8],
    is_epr: bool,
    is_sink: bool,
    data_size: u16,
    num_objects: u8,
) -> Vec<ParsedPdo> {
    let role = if is_sink { "Sink" } else { "Source" };

    let count = if data_size > 0 {
        (data_size as usize) / 4
    } else if is_epr {
        payload.len() / 4
    } else if num_objects > 0 {
        num_objects as usize
    } else {
        payload.len() / 4
    };

    let mut pdos = Vec::new();
    for i in 0..count {
        let off = i * 4;
        if off + 4 > payload.len() {
            break;
        }
        let dword = LittleEndian::read_u32(&payload[off..off + 4]);

        if dword == 0xFFFFFFFF || dword == 0x00000000 || (dword & 0xFFFFFF00) == 0xFFFFFF00 {
            pdos.push(empty_pdo((i + 1) as u8, "Invalid", dword, role));
            continue;
        }

        let supply_type = (dword >> 30) & 0x3;

        let mut pdo = match supply_type {
            0 => parse_fixed_pdo(dword, is_epr, is_sink),
            1 => {
                // Battery Supply PDO (PD 3.2 Table 6-10 / 6-16)
                let vmax = ((dword >> 20) & 0x3FF) as f32 * 0.05;
                let vmin = ((dword >> 10) & 0x3FF) as f32 * 0.05;
                let p = (dword & 0x3FF) as f32 * 0.25;
                ParsedPdo {
                    index: 0,
                    pdo_type: "Battery".into(),
                    voltage: format!("{:.1}-{:.1}", vmin, vmax),
                    current: format!("{:.2}W", p),
                    raw: format!("0x{:08X}", dword),
                    flags: vec!["Battery".into()],
                    role: role.into(),
                    min_voltage: Some(vmin),
                    max_voltage: Some(vmax),
                    max_current: if vmax > 0.0 { Some(p / vmax) } else { None },
                    max_power: Some(p),
                    peak_current: None,
                    pdp: None,
                    is_epr: false,
                    description: "Battery Supply (250mW step)".into(),
                    rdo_detail: None,
                }
            }
            2 => {
                // Variable Supply PDO (PD 3.2 Table 6-9b / 6-15)
                let vmax = ((dword >> 20) & 0x3FF) as f32 * 0.05;
                let vmin = ((dword >> 10) & 0x3FF) as f32 * 0.05;
                let c = (dword & 0x3FF) as f32 * 0.01;
                ParsedPdo {
                    index: 0,
                    pdo_type: "Variable".into(),
                    voltage: format!("{:.1}-{:.1}", vmin, vmax),
                    current: format!("{:.2}", c),
                    raw: format!("0x{:08X}", dword),
                    flags: vec!["Variable".into()],
                    role: role.into(),
                    min_voltage: Some(vmin),
                    max_voltage: Some(vmax),
                    max_current: Some(c),
                    max_power: Some(vmax * c),
                    peak_current: None,
                    pdp: None,
                    is_epr: false,
                    description: "Variable Supply (non-Battery)".into(),
                    rdo_detail: None,
                }
            }
            3 => parse_apdo(dword, is_sink),
            _ => empty_pdo(0, "Unknown", dword, role),
        };
        pdo.index = (i + 1) as u8;
        pdos.push(pdo);
    }

    pdos
}

// === RDO 公共位域 ===
fn rdo_common_flags(dword: u32) -> (bool, bool, bool, bool, bool, bool) {
    let give_back = (dword >> 27) & 1 != 0;
    let cap_mismatch = (dword >> 26) & 1 != 0;
    let usb_comm = (dword >> 25) & 1 != 0;
    let no_suspend = (dword >> 24) & 1 != 0;
    let unchunked = (dword >> 23) & 1 != 0;
    let epr_capable = (dword >> 22) & 1 != 0;
    (
        give_back,
        cap_mismatch,
        usb_comm,
        no_suspend,
        unchunked,
        epr_capable,
    )
}

fn push_rdo_flag_names(
    flags: &mut Vec<String>,
    give_back: bool,
    cap_mismatch: bool,
    usb_comm: bool,
    no_suspend: bool,
    unchunked: bool,
    epr_capable: bool,
) {
    if epr_capable { flags.push("EPR".into()); }
    if cap_mismatch { flags.push("CapMismatch".into()); }
    if give_back { flags.push("GiveBack".into()); }
    if usb_comm { flags.push("USBComm".into()); }
    if no_suspend { flags.push("NoSuspend".into()); }
    if unchunked { flags.push("Unchunked".into()); }
}

fn format_rdo_flags_lines(lines: &mut Vec<String>, detail: &RdoDetail) {
    lines.push(format!(
        "  Capability Mismatch: {}",
        if detail.cap_mismatch { "Yes" } else { "No" }
    ));
    lines.push(format!(
        "  USB Comms Capable: {}",
        if detail.usb_comm { "Yes" } else { "No" }
    ));
    lines.push(format!(
        "  No USB Suspend: {}",
        if detail.no_suspend { "Yes" } else { "No" }
    ));
    lines.push(format!(
        "  Unchunked Ext Msg: {}",
        if detail.unchunked { "Yes" } else { "No" }
    ));
    lines.push(format!(
        "  EPR Mode Capable: {}",
        if detail.epr_capable { "Yes" } else { "No" }
    ));
    if detail.give_back {
        lines.push("  Give Back: Yes".into());
    }
}

fn parse_fixed_rdo_detail(dword: u32, is_epr: bool, matched_pdo: Option<&ParsedPdo>) -> (String, Vec<ParsedPdo>) {
    let obj_pos = ((dword >> 28) & 0xF) as u8;
    let (give_back, cap_mismatch, usb_comm, no_suspend, unchunked, epr_capable) =
        rdo_common_flags(dword);
    let op_current = ((dword >> 10) & 0x3FF) as f32 * 0.01;
    let max_current = (dword & 0x3FF) as f32 * 0.01;
    let voltage_str = matched_pdo.map(|p| p.voltage.clone()).unwrap_or_default();
    let volt_val = matched_pdo.and_then(|p| p.max_voltage);
    let pdo_type = if is_epr { "EPR Fixed" } else { "Fixed" };

    let detail = RdoDetail {
        obj_pos,
        rdo_type: format!("{} RDO", pdo_type),
        op_current: Some(op_current),
        max_current: Some(max_current),
        op_power: volt_val.map(|v| v * op_current),
        max_power: volt_val.map(|v| v * max_current),
        output_voltage: volt_val,
        give_back,
        cap_mismatch,
        usb_comm,
        no_suspend,
        unchunked,
        epr_capable,
        raw: format!("0x{:08X}", dword),
    };

    let mut flags = vec!["Requested".into()];
    push_rdo_flag_names(
        &mut flags,
        give_back,
        cap_mismatch,
        usb_comm,
        no_suspend,
        unchunked,
        epr_capable,
    );

    let mut lines = vec![format!("{} RDO [ObjPos:{}]", pdo_type, obj_pos)];
    lines.push(format!("  Operating Current: {:.2}A", op_current));
    lines.push(format!("  Max Operating Current: {:.2}A", max_current));
    format_rdo_flags_lines(&mut lines, &detail);

    let pdo = ParsedPdo {
        index: obj_pos,
        pdo_type: pdo_type.into(),
        voltage: voltage_str,
        current: format!("{:.2}", op_current),
        raw: format!("0x{:08X}", dword),
        flags,
        role: "Request".into(),
        min_voltage: volt_val,
        max_voltage: volt_val,
        max_current: Some(max_current),
        max_power: detail.op_power,
        peak_current: None,
        pdp: None,
        is_epr,
        description: format!("Op {:.2}A / Max {:.2}A", op_current, max_current),
        rdo_detail: Some(detail),
    };

    (lines.join("\n"), vec![pdo])
}

fn parse_battery_rdo_detail(dword: u32, matched_pdo: Option<&ParsedPdo>) -> (String, Vec<ParsedPdo>) {
    let obj_pos = ((dword >> 28) & 0xF) as u8;
    let (give_back, cap_mismatch, usb_comm, no_suspend, unchunked, epr_capable) =
        rdo_common_flags(dword);
    let op_power = ((dword >> 10) & 0x3FF) as f32 * 0.25;
    let max_power = (dword & 0x3FF) as f32 * 0.25;
    let voltage_str = matched_pdo.map(|p| p.voltage.clone()).unwrap_or_default();

    let detail = RdoDetail {
        obj_pos,
        rdo_type: "Battery RDO".into(),
        op_current: None,
        max_current: None,
        op_power: Some(op_power),
        max_power: Some(max_power),
        output_voltage: None,
        give_back,
        cap_mismatch,
        usb_comm,
        no_suspend,
        unchunked,
        epr_capable,
        raw: format!("0x{:08X}", dword),
    };

    let mut flags = vec!["Requested".into(), "Battery".into()];
    push_rdo_flag_names(
        &mut flags,
        give_back,
        cap_mismatch,
        usb_comm,
        no_suspend,
        unchunked,
        epr_capable,
    );

    let mut lines = vec![format!("Battery RDO [ObjPos:{}]", obj_pos)];
    lines.push(format!("  Operating Power: {:.2}W", op_power));
    lines.push(format!("  Max Operating Power: {:.2}W", max_power));
    format_rdo_flags_lines(&mut lines, &detail);

    let pdo = ParsedPdo {
        index: obj_pos,
        pdo_type: "Battery".into(),
        voltage: voltage_str,
        current: format!("{:.2}W", op_power),
        raw: format!("0x{:08X}", dword),
        flags,
        role: "Request".into(),
        min_voltage: matched_pdo.and_then(|p| p.min_voltage),
        max_voltage: matched_pdo.and_then(|p| p.max_voltage),
        max_current: None,
        max_power: Some(op_power),
        peak_current: None,
        pdp: None,
        is_epr: false,
        description: format!("Op {:.2}W / Max {:.2}W", op_power, max_power),
        rdo_detail: Some(detail),
    };

    (lines.join("\n"), vec![pdo])
}

fn parse_pps_or_spr_avs_rdo_detail(dword: u32, is_avs: bool) -> (String, Vec<ParsedPdo>) {
    let obj_pos = ((dword >> 28) & 0xF) as u8;
    let (give_back, cap_mismatch, usb_comm, no_suspend, unchunked, epr_capable) =
        rdo_common_flags(dword);
    // PD 3.2 Table 6-22 (PPS) & Table 6-23 (SPR AVS):
    // Output Voltage = bits[20:9] (12-bit, 20mV units), Operating Current = bits[6:0] (7-bit, 50mA units)
    let out_voltage = ((dword >> 9) & 0xFFF) as f32 * 0.02;
    let op_current = (dword & 0x7F) as f32 * 0.05;
    let pdo_type = if is_avs { "SPR AVS" } else { "SPR PPS" };
    let rdo_label = if is_avs { "SPR AVS RDO" } else { "PPS RDO" };

    let detail = RdoDetail {
        obj_pos,
        rdo_type: rdo_label.into(),
        op_current: Some(op_current),
        max_current: Some(op_current),
        op_power: Some(out_voltage * op_current),
        max_power: Some(out_voltage * op_current),
        output_voltage: Some(out_voltage),
        give_back,
        cap_mismatch,
        usb_comm,
        no_suspend,
        unchunked,
        epr_capable,
        raw: format!("0x{:08X}", dword),
    };

    let mut flags = vec!["Requested".into(), if is_avs { "AVS".into() } else { "PPS".into() }];
    push_rdo_flag_names(
        &mut flags,
        give_back,
        cap_mismatch,
        usb_comm,
        no_suspend,
        unchunked,
        epr_capable,
    );

    let mut lines = vec![format!("{} [ObjPos:{}]", rdo_label, obj_pos)];
    lines.push(format!("  Output Voltage: {:.2}V", out_voltage));
    lines.push(format!("  Operating Current: {:.2}A", op_current));
    format_rdo_flags_lines(&mut lines, &detail);

    let pdo = ParsedPdo {
        index: obj_pos,
        pdo_type: pdo_type.into(),
        voltage: format!("{:.2}", out_voltage),
        current: format!("{:.2}", op_current),
        raw: format!("0x{:08X}", dword),
        flags,
        role: "Request".into(),
        min_voltage: Some(out_voltage),
        max_voltage: Some(out_voltage),
        max_current: Some(op_current),
        max_power: Some(out_voltage * op_current),
        peak_current: None,
        pdp: None,
        is_epr: false,
        description: format!("{:.2}V @ {:.2}A", out_voltage, op_current),
        rdo_detail: Some(detail),
    };

    (lines.join("\n"), vec![pdo])
}

fn kv(key: &str, value: impl Into<String>) -> KeyValueField {
    KeyValueField { key: key.into(), value: value.into(), hint: None }
}

fn decode_dp_pin_assignments(mask: u8) -> String {
    let mut pins = Vec::new();
    let table: [(u8, &str); 6] = [
        (0, "Pin A (4-Lane DP, USB2)"),
        (1, "Pin B (2-Lane DP + USB3)"),
        (2, "Pin C (4-Lane DP)"),
        (3, "Pin D (2-Lane DP + USB3)"),
        (4, "Pin E (4-Lane DP, Dongle)"),
        (5, "Pin F (2-Lane DP + USB3, Dongle)"),
    ];
    for (bit, label) in table {
        if (mask >> bit) & 1 != 0 {
            pins.push(label);
        }
    }
    if pins.is_empty() { "None".into() } else { pins.join(", ") }
}

fn parse_dp_alt_mode(command: &str, vdm_type: &str, vdo: u32) -> Option<DpAltModeDetail> {
    match command {
        "Discover Modes" if vdm_type == "ACK" => {
            let port_cap = match vdo & 0x3 {
                1 => "UFP_D Capable (显示器/接收端)",
                2 => "DFP_D Capable (主机/发送端)",
                3 => "UFP_D & DFP_D Capable",
                _ => "Reserved",
            };
            let signaling = match (vdo >> 2) & 0xF {
                1 => "DP v1.3",
                2 => "USB Gen2",
                3 => "DP v1.3 / USB Gen2",
                v => if v == 0 { "None" } else { "Other" },
            };
            let receptacle = if (vdo >> 6) & 1 != 0 { "Receptacle (插座)" } else { "Plug (插头)" };
            let usb2_not_req = if (vdo >> 7) & 1 != 0 { "不要求 USB 2.0" } else { "需要 USB 2.0" };
            let dfp_pins = ((vdo >> 8) & 0xFF) as u8;
            let ufp_pins = ((vdo >> 16) & 0xFF) as u8;
            let mut fields = vec![
                kv("Raw VDO", format!("0x{:08X}", vdo)),
                kv("Port Cap", port_cap),
                kv("Signaling", signaling),
                kv("Interface", receptacle),
                kv("USB 2.0", usb2_not_req),
            ];
            if dfp_pins != 0 {
                fields.push(kv("DFP_D Pins", decode_dp_pin_assignments(dfp_pins)));
            }
            if ufp_pins != 0 {
                fields.push(kv("UFP_D Pins", decode_dp_pin_assignments(ufp_pins)));
            }
            Some(DpAltModeDetail { kind: "DP Capabilities".into(), fields })
        }
        "DP Status" | "Attention" => {
            let connected = match vdo & 0x3 {
                0 => "None (未连接)",
                1 => "DFP_D Connected",
                2 => "UFP_D Connected",
                3 => "DFP_D & UFP_D Connected",
                _ => "--",
            };
            let power_low = (vdo >> 2) & 1 != 0;
            let enabled = (vdo >> 3) & 1 != 0;
            let mf_pref = (vdo >> 4) & 1 != 0;
            let usb_cfg_req = (vdo >> 5) & 1 != 0;
            let exit_dp_req = (vdo >> 6) & 1 != 0;
            let hpd_state = (vdo >> 7) & 1 != 0;
            let irq_hpd = (vdo >> 8) & 1 != 0;
            let mut flags = Vec::new();
            if enabled { flags.push("Enabled"); }
            if mf_pref { flags.push("Multi-Func (USB3+DP)"); }
            if power_low { flags.push("Power Low"); }
            if usb_cfg_req { flags.push("USB Config Req"); }
            if exit_dp_req { flags.push("Exit DP Req"); }
            let fields = vec![
                kv("Raw VDO", format!("0x{:08X}", vdo)),
                kv("Connected", connected),
                kv("Enabled", if enabled { "Yes" } else { "No" }),
                kv("Multi-Function", if mf_pref { "Preferred (USB3+DP)" } else { "No" }),
                kv("HPD State", if hpd_state { "High (显示器已就绪)" } else { "Low" }),
                kv("IRQ_HPD", if irq_hpd { "Active (中断触发)" } else { "No" }),
                kv("Flags", if flags.is_empty() { "--".into() } else { flags.join(" · ") }),
            ];
            let kind = if command == "Attention" { "DP Attention" } else { "DP Status" };
            Some(DpAltModeDetail { kind: kind.into(), fields })
        }
        "DP Configure" => {
            let select_cfg = match vdo & 0x3 {
                0 => "USB (退出 DP 配置)",
                1 => "DFP_D (DP 输出)",
                2 => "UFP_D (DP 输入)",
                _ => "Reserved",
            };
            let signaling = match (vdo >> 2) & 0xF {
                0 => "Unspecified",
                1 => "DP v1.3",
                2 => "USB Gen2",
                _ => "Reserved",
            };
            let pin_mask = ((vdo >> 8) & 0xFF) as u8;
            let fields = vec![
                kv("Raw VDO", format!("0x{:08X}", vdo)),
                kv("Config", select_cfg),
                kv("Signaling", signaling),
                kv("Pin Assignment", decode_dp_pin_assignments(pin_mask)),
            ];
            Some(DpAltModeDetail { kind: "DP Configure".into(), fields })
        }
        _ => None,
    }
}

fn parse_epr_mode_fields(pd: &[u8], extended: bool) -> (String, Vec<KeyValueField>) {
    let off = if extended { 4 } else { 2 };
    if pd.len() < off + 4 {
        return ("EPR_Mode".into(), vec![]);
    }
    let epr_mdo = LittleEndian::read_u32(&pd[off..off + 4]);
    let action = (epr_mdo >> 24) & 0xFF;
    let data = (epr_mdo >> 16) & 0xFF;
    let action_name = match action {
        1 => "Enter",
        2 => "Enter Acknowledged",
        3 => "Enter Succeeded",
        4 => "Enter Failed",
        5 => "Exit",
        _ => "Unknown",
    };
    let mut fields = vec![
        kv("Raw", format!("0x{:08X}", epr_mdo)),
        kv("Action", action_name),
    ];
    let summary = if action == 4 {
        let reason = match data {
            0 => "Unknown cause",
            1 => "Cable not EPR capable",
            2 => "Source failed to become VCONN source",
            3 => "EPR Mode Capable bit not set in RDO",
            4 => "Source unable to enter EPR Mode",
            5 => "EPR Mode Capable bit not set in PDO",
            _ => "Reserved",
        };
        fields.push(kv("Reason", reason));
        format!("EPR_Mode: {} ({})", action_name, reason)
    } else if action == 1 && data > 0 {
        fields.push(kv("Sink PDP", format!("{}W", data)));
        format!("EPR_Mode: {} (PDP {}W)", action_name, data)
    } else {
        if data > 0 {
            fields.push(kv("Data", format!("0x{:02X}", data)));
        }
        format!("EPR_Mode: {}", action_name)
    };
    (summary, fields)
}

fn parse_scedb_fields(pd: &[u8]) -> (String, Vec<KeyValueField>) {
    // Source_Capabilities_Extended Data Block (PD 3.2 Table 6-52), 24 bytes after 4-byte headers
    let off = 4;
    if pd.len() < off + 24 {
        return ("Source_Capabilities_Extended".into(), vec![]);
    }
    let d = &pd[off..];
    let vid = LittleEndian::read_u16(&d[0..2]);
    let pid = LittleEndian::read_u16(&d[2..4]);
    let xid = LittleEndian::read_u32(&d[4..8]);
    let fw_ver = d[8];
    let hw_ver = d[9];
    let volt_reg = d[10];
    let holdup = d[11];
    let compliance = d[12];
    let touch_cur = d[13];
    let touch_temp = d[20];
    let src_inputs = d[21];
    let num_batt = d[22];
    let pdp = d[23];
    let mut inputs = Vec::new();
    if src_inputs & 1 != 0 { inputs.push("External Supply"); }
    if (src_inputs >> 1) & 1 != 0 { inputs.push("Unconstrained"); }
    if (src_inputs >> 2) & 1 != 0 { inputs.push("Internal Battery"); }
    let fields = vec![
        kv("VID", format!("0x{:04X}", vid)),
        kv("PID", format!("0x{:04X}", pid)),
        kv("XID", format!("0x{:08X}", xid)),
        kv("HW / FW", format!("{} / {}", hw_ver, fw_ver)),
        kv("Source PDP", format!("{}W", pdp)),
        kv("Voltage Reg", format!("{}", volt_reg)),
        kv("Holdup Time", format!("{} ms", holdup)),
        kv("Compliance", format!("0x{:02X}", compliance)),
        kv("Touch Current", format!("0x{:02X}", touch_cur)),
        kv("Touch Temp", format!("{}", touch_temp)),
        kv("Inputs", if inputs.is_empty() { "--".into() } else { inputs.join(" · ") }),
        kv("Batteries", format!("Fixed {} / HotSwap {}", num_batt & 0xF, (num_batt >> 4) & 0xF)),
    ];
    let summary = format!(
        "SCEDB VID:0x{:04X} PID:0x{:04X} HW:{} FW:{} PDP:{}W",
        vid, pid, hw_ver, fw_ver, pdp
    );
    (summary, fields)
}

fn parse_data_or_ext_fields(header: &PdHeaderDetail, pd: &[u8]) -> (String, Vec<KeyValueField>) {
    let off = if header.extended { 4 } else { 2 };
    if pd.len() <= off {
        return (String::new(), vec![]);
    }
    let d = &pd[off..];

    if !header.extended {
        match header.message_type {
            // BIST (Data msg 3)
            3 if d.len() >= 4 => {
                let bdo = LittleEndian::read_u32(&d[0..4]);
                let mode = match (bdo >> 28) & 0xF {
                    5 => "BIST Carrier Mode 2",
                    8 => "BIST Test Data",
                    9 => "BIST Shared Capacity Test Entry",
                    10 => "BIST Shared Capacity Test Exit",
                    _ => "Unknown BIST Mode",
                };
                (format!("BIST: {}", mode), vec![kv("Mode", mode), kv("Raw", format!("0x{:08X}", bdo))])
            }
            // Battery_Status (Data msg 5)
            5 if d.len() >= 4 => {
                let bsdo = LittleEndian::read_u32(&d[0..4]);
                let pc = (bsdo >> 16) & 0xFFFF;
                let info = (bsdo >> 8) & 0xFF;
                let state = match (info >> 2) & 0x3 {
                    0 => "Charging",
                    1 => "Discharging",
                    2 => "Idle",
                    _ => "Reserved",
                };
                let pc_str = if pc == 0xFFFF { "Unknown".into() } else { format!("{:.1} Wh", pc as f32 * 0.1) };
                let fields = vec![
                    kv("Capacity", pc_str.clone()),
                    kv("State", state),
                    kv("Present", if (info >> 1) & 1 != 0 { "Yes" } else { "No" }),
                    kv("Invalid", if info & 1 != 0 { "Yes" } else { "No" }),
                ];
                (format!("Battery: {} ({})", pc_str, state), fields)
            }
            // Alert (Data msg 6)
            6 if d.len() >= 4 => {
                let ado = LittleEndian::read_u32(&d[0..4]);
                let type_mask = (ado >> 24) & 0xFF;
                let mut alerts = Vec::new();
                if (type_mask >> 1) & 1 != 0 { alerts.push("Battery Status Change"); }
                if (type_mask >> 2) & 1 != 0 { alerts.push("OCP (过流)"); }
                if (type_mask >> 3) & 1 != 0 { alerts.push("OTP (过温)"); }
                if (type_mask >> 4) & 1 != 0 { alerts.push("Operating Condition Change"); }
                if (type_mask >> 5) & 1 != 0 { alerts.push("Source Input Change"); }
                if (type_mask >> 6) & 1 != 0 { alerts.push("OVP (过压)"); }
                let text = if alerts.is_empty() { "No Flags".into() } else { alerts.join(" · ") };
                (format!("Alert: {}", text), vec![kv("Events", text), kv("Raw", format!("0x{:08X}", ado))])
            }
            // Enter_USB (Data msg 8)
            8 if d.len() >= 4 => {
                let eudo = LittleEndian::read_u32(&d[0..4]);
                let usb_mode = match (eudo >> 28) & 0x7 {
                    0 => "USB 2.0",
                    1 => "USB 3.2",
                    2 => "USB4",
                    _ => "Reserved",
                };
                let drd = (eudo >> 26) & 1 != 0;
                let speed = match (eudo >> 21) & 0x7 {
                    0 => "USB 3.2 Gen1 (5G)",
                    1 => "USB 3.2/USB4 Gen2 (10G/20G)",
                    2 => "USB4 Gen3 (20G/40G)",
                    3 => "USB4 Gen4 (80G)",
                    _ => "Reserved",
                };
                let cable_type = match (eudo >> 19) & 0x3 {
                    0 => "Passive",
                    1 => "Active Re-Timer",
                    2 => "Active Re-Driver",
                    3 => "Optical",
                    _ => "--",
                };
                let current = match (eudo >> 17) & 0x3 {
                    0 => "VBUS Not Supported",
                    2 => "3A",
                    3 => "5A",
                    _ => "--",
                };
                let mut tunnels = Vec::new();
                if (eudo >> 16) & 1 != 0 { tunnels.push("PCIe"); }
                if (eudo >> 15) & 1 != 0 { tunnels.push("DP"); }
                if (eudo >> 14) & 1 != 0 { tunnels.push("TBT3"); }
                let fields = vec![
                    kv("USB Mode", usb_mode),
                    kv("USB4 DRD", if drd { "Yes" } else { "No" }),
                    kv("Cable Speed", speed),
                    kv("Cable Type", cable_type),
                    kv("Current", current),
                    kv("Tunneling", if tunnels.is_empty() { "None".into() } else { tunnels.join(" / ") }),
                    kv("Raw", format!("0x{:08X}", eudo)),
                ];
                (format!("Enter_USB: {} {} ({})", usb_mode, speed, cable_type), fields)
            }
            // EPR_Mode (Data msg 10)
            10 => parse_epr_mode_fields(pd, false),
            // Source_Info (Data msg 11)
            11 if d.len() >= 4 => {
                let sido = LittleEndian::read_u32(&d[0..4]);
                let port_type = if (sido >> 31) & 1 != 0 { "Guaranteed" } else { "Managed" };
                let max_pdp = (sido >> 16) & 0xFF;
                let present_pdp = (sido >> 8) & 0xFF;
                let reported_pdp = sido & 0xFF;
                let fields = vec![
                    kv("Port Type", port_type),
                    kv("Max PDP", format!("{}W", max_pdp)),
                    kv("Present PDP", format!("{}W", present_pdp)),
                    kv("Reported PDP", format!("{}W", reported_pdp)),
                ];
                (format!("Source_Info: {} PDP {}W (Max {}W)", port_type, reported_pdp, max_pdp), fields)
            }
            // Revision (Data msg 12)
            12 if d.len() >= 4 => {
                let rmdo = LittleEndian::read_u32(&d[0..4]);
                let rev_maj = (rmdo >> 28) & 0xF;
                let rev_min = (rmdo >> 24) & 0xF;
                let ver_maj = (rmdo >> 20) & 0xF;
                let ver_min = (rmdo >> 16) & 0xF;
                let s = format!("PD {}.{} (v{}.{})", rev_maj, rev_min, ver_maj, ver_min);
                (format!("Revision: {}", s), vec![kv("PD Revision", s), kv("Raw", format!("0x{:08X}", rmdo))])
            }
            _ => (String::new(), vec![]),
        }
    } else {
        match header.message_type {
            // Source_Capabilities_Extended (Ext msg 1)
            1 => parse_scedb_fields(pd),
            // Status (Ext msg 2)
            2 if d.len() >= 5 => {
                let temp = d[0];
                let pres_in = d[1];
                let evt = d[3];
                let temp_st = (d[4] >> 1) & 0x3;
                let mut events = Vec::new();
                if (evt >> 1) & 1 != 0 { events.push("OCP"); }
                if (evt >> 2) & 1 != 0 { events.push("OTP"); }
                if (evt >> 3) & 1 != 0 { events.push("OVP"); }
                if (evt >> 4) & 1 != 0 { events.push("CF/CV"); }
                let fields = vec![
                    kv("Internal Temp", if temp == 0 { "Not Supported".into() } else { format!("{} °C", temp) }),
                    kv("Present Input", format!("0x{:02X}", pres_in)),
                    kv("Event Flags", if events.is_empty() { "Normal".into() } else { events.join(" · ") }),
                    kv("Temp Status", match temp_st { 1 => "Normal", 2 => "Warning", 3 => "Over-Temp", _ => "Not Supported" }),
                ];
                (format!("Status: {}", if events.is_empty() { "Normal".into() } else { events.join("/") }), fields)
            }
            // Battery_Capabilities (Ext msg 5)
            5 if d.len() >= 9 => {
                let vid = LittleEndian::read_u16(&d[0..2]);
                let pid = LittleEndian::read_u16(&d[2..4]);
                let design = LittleEndian::read_u16(&d[4..6]);
                let last_full = LittleEndian::read_u16(&d[6..8]);
                let btype = d[8];
                let fields = vec![
                    kv("VID", format!("0x{:04X}", vid)),
                    kv("PID", format!("0x{:04X}", pid)),
                    kv("Design Cap", if design == 0xFFFF { "Unknown".into() } else { format!("{:.1} Wh", design as f32 * 0.1) }),
                    kv("Last Full", if last_full == 0xFFFF { "Unknown".into() } else { format!("{:.1} Wh", last_full as f32 * 0.1) }),
                    kv("Invalid Battery Ref", if btype & 1 != 0 { "Yes" } else { "No" }),
                ];
                (format!("Battery_Cap VID:0x{:04X} PID:0x{:04X}", vid, pid), fields)
            }
            // Manufacturer_Info (Ext msg 7)
            7 if d.len() >= 4 => {
                let vid = LittleEndian::read_u16(&d[0..2]);
                let pid = LittleEndian::read_u16(&d[2..4]);
                let mfg_bytes = &d[4..];
                let mfg_str = String::from_utf8_lossy(mfg_bytes)
                    .trim_matches(char::from(0))
                    .trim()
                    .to_string();
                let mut fields = vec![
                    kv("VID", format!("0x{:04X}", vid)),
                    kv("PID", format!("0x{:04X}", pid)),
                ];
                if !mfg_str.is_empty() {
                    fields.push(kv("Manufacturer", mfg_str.clone()));
                }
                let summary = if mfg_str.is_empty() {
                    format!("Manufacturer VID:0x{:04X} PID:0x{:04X}", vid, pid)
                } else {
                    format!("Manufacturer: {} (0x{:04X}:0x{:04X})", mfg_str, vid, pid)
                };
                (summary, fields)
            }
            // PPS_Status (Ext msg 12)
            12 if d.len() >= 4 => {
                let v_raw = LittleEndian::read_u16(&d[0..2]);
                let i_raw = d[2];
                let flags = d[3];
                let v_str = if v_raw == 0xFFFF { "Not Supported".into() } else { format!("{:.2} V", v_raw as f32 * 0.02) };
                let i_str = if i_raw == 0xFF { "Not Supported".into() } else { format!("{:.2} A", i_raw as f32 * 0.05) };
                let ptf = match (flags >> 1) & 0x3 { 1 => "Normal", 2 => "Warning", 3 => "Over-Temp", _ => "Not Supported" };
                let omf = if (flags >> 3) & 1 != 0 { "Current Limit (CL)" } else { "Normal" };
                let fields = vec![
                    kv("Output Voltage", v_str.clone()),
                    kv("Output Current", i_str.clone()),
                    kv("PTF (Temp)", ptf),
                    kv("OMF (Mode)", omf),
                ];
                (format!("PPS_Status: {} / {} ({})", v_str, i_str, ptf), fields)
            }
            // Country_Info (Ext msg 13)
            13 if d.len() >= 2 => {
                let code = String::from_utf8_lossy(&d[0..2]).to_string();
                let mut fields = vec![kv("Country", code.clone())];
                if d.len() > 4 {
                    let info = String::from_utf8_lossy(&d[4..]).trim_matches(char::from(0)).trim().to_string();
                    if !info.is_empty() {
                        fields.push(kv("Info", info));
                    }
                }
                (format!("Country_Info: {}", code), fields)
            }
            // Country_Codes (Ext msg 14)
            14 if d.len() >= 2 => {
                let count = d[0] as usize;
                let mut codes = Vec::new();
                for i in 0..count {
                    let s = 2 + i * 2;
                    if s + 2 <= d.len() {
                        codes.push(String::from_utf8_lossy(&d[s..s + 2]).to_string());
                    }
                }
                let joined = if codes.is_empty() { "--".into() } else { codes.join(", ") };
                (format!("Country_Codes: {}", joined), vec![kv("Count", count.to_string()), kv("Codes", joined)])
            }
            // Extended_Control (Ext msg 16)
            16 if d.len() >= 2 => {
                let ctrl = match d[0] {
                    1 => "EPR_Get_Source_Cap",
                    2 => "EPR_Get_Sink_Cap",
                    3 => "EPR_KeepAlive",
                    4 => "EPR_KeepAlive_Ack",
                    _ => "Reserved",
                };
                (format!("ExtCtrl: {}", ctrl), vec![kv("Control Type", ctrl), kv("Data", format!("0x{:02X}", d[1]))])
            }
            _ => (String::new(), vec![]),
        }
    }
}

// === VDM 解析 ===
// pd 是 strip_k2_frame 返回的 PD 数据 (data[3..])
// 非 Extended: pd[0..2]=PD Header, pd[2..6]=VDM Header, pd[6..]=VDM payload
// Extended:    pd[0..2]=PD Header, pd[2..4]=Ext Header, pd[4..8]=VDM Header, pd[8..]=VDM payload
fn parse_vdm(pd: &[u8]) -> Option<VdmDetail> {
    if pd.len() < 2 { return None; }

    // 检查 Extended bit 决定 VDM Header 偏移
    let hw = pd[0] as u16 | ((pd[1] as u16) << 8);
    let extended = (hw >> 15) & 1 != 0;
    let msg_type = (hw & 0x1F) as u8;
    let ext_data_size = if extended && pd.len() >= 4 {
        let eh = pd[2] as u16 | ((pd[3] as u16) << 8);
        Some((eh & 0x1FF) as usize)
    } else {
        None
    };
    let vdm_offset = if extended { 4 } else { 2 };

    if pd.len() < vdm_offset + 4 { return None; }

    // VDM Header = 第一个 Data Object
    let num_obj = ((hw >> 12) & 0x7) as usize;
    let vdm_header = LittleEndian::read_u32(&pd[vdm_offset..vdm_offset + 4]);
    let svid = ((vdm_header >> 16) & 0xFFFF) as u16;
    let structured = (vdm_header >> 15) & 1 != 0;
    if !structured {
        return Some(VdmDetail {
            svid: format!("0x{:04X}", svid),
            svdm_version: String::new(),
            obj_pos: None,
            vdm_type: "DATA".into(),
            command: "Unstructured".into(),
            command_type: "Unstructured".into(),
            raw: format!("0x{:08X}", vdm_header),
            id_header: None,
            cert_stat: None,
            product: None,
            cable_vdo: None,
            ama_vdo: None,
            svids: Vec::new(),
            modes: Vec::new(),
            dp_detail: None,
        });
    }
    let svdm_ver_major = (vdm_header >> 13) & 0x3;
    let svdm_ver_minor = (vdm_header >> 11) & 0x3;
    let obj_pos_raw = ((vdm_header >> 8) & 0x7) as u8;
    let obj_pos = (obj_pos_raw > 0).then_some(obj_pos_raw);

    // Command Type: bits[7:6] (00=REQ, 01=ACK, 10=NAK, 11=BUSY)
    let vdm_type = match (vdm_header >> 6) & 0x3 {
        0 => "REQ",
        1 => "ACK",
        2 => "NAK",
        3 => "BUSY",
        _ => "?",
    };
    // Command: bits[4:0]
    let command = match vdm_header & 0x1F {
        1 => "Discover Identity",
        2 => "Discover SVIDs",
        3 => "Discover Modes",
        4 => "Enter Mode",
        5 => "Exit Mode",
        6 => "Attention",
        16 if svid == 0xFF01 => "DP Status",
        17 if svid == 0xFF01 => "DP Configure",
        _ => "Unknown",
    };
    let command_type = "Structured";
    let svdm_version = format!("{}.{}", svdm_ver_major + 1, svdm_ver_minor);

    let mut vdm = VdmDetail {
        svid: format!("0x{:04X}", svid),
        svdm_version,
        obj_pos,
        vdm_type: vdm_type.into(),
        command: command.into(),
        command_type: command_type.into(),
        raw: format!("0x{:08X}", vdm_header),
        id_header: None,
        cert_stat: None,
        product: None,
        cable_vdo: None,
        ama_vdo: None,
        svids: Vec::new(),
        modes: Vec::new(),
        dp_detail: None,
    };

    // VDM payload 起始 = vdm_offset + 4 (VDM Header 占4字节)
    let vdm_payload = vdm_offset + 4;
    let payload_vdos_from_len = pd.len().saturating_sub(vdm_payload) / 4;
    let payload_vdos = if extended && msg_type == 30 {
        ext_data_size
            .map(|ds| ds.saturating_sub(4) / 4)
            .unwrap_or(payload_vdos_from_len)
            .min(payload_vdos_from_len)
    } else if num_obj > 0 {
        let payload_vdos_from_hdr = num_obj.saturating_sub(1);
        payload_vdos_from_hdr.min(payload_vdos_from_len)
    } else {
        payload_vdos_from_len
    };

    // Discover SVIDs ACK: 每个 VDO 包含两个 16-bit SVID
    if command == "Discover SVIDs" && vdm_type == "ACK" {
        for i in 0..payload_vdos {
            let off = vdm_payload + i * 4;
            let w = LittleEndian::read_u32(&pd[off..off + 4]);
            let hi = ((w >> 16) & 0xFFFF) as u16;
            let lo = (w & 0xFFFF) as u16;
            if hi != 0 {
                vdm.svids.push(format!("0x{:04X}", hi));
            }
            if lo != 0 {
                vdm.svids.push(format!("0x{:04X}", lo));
            }
        }
    }

    // Discover Modes ACK: 列出 Mode VDO，若 SVID=0xFF01 则进一步解析 DisplayPort Capabilities
    if command == "Discover Modes" && vdm_type == "ACK" {
        for i in 0..payload_vdos {
            let off = vdm_payload + i * 4;
            let w = LittleEndian::read_u32(&pd[off..off + 4]);
            vdm.modes.push(format!("0x{:08X}", w));
            if i == 0 && svid == 0xFF01 {
                vdm.dp_detail = parse_dp_alt_mode(command, vdm_type, w);
            }
        }
    }

    // DisplayPort Alt Mode: DP Status / DP Configure / Attention
    if svid == 0xFF01
        && matches!(command, "DP Status" | "DP Configure" | "Attention")
        && payload_vdos >= 1
    {
        let w = LittleEndian::read_u32(&pd[vdm_payload..vdm_payload + 4]);
        vdm.dp_detail = parse_dp_alt_mode(command, vdm_type, w);
    }

    // Discover Identity ACK 响应解析
    if command == "Discover Identity" && vdm_type == "ACK" && payload_vdos >= 1 {
        // ID Header VDO (PD 3.2 Table 6-33)
        let idh = LittleEndian::read_u32(&pd[vdm_payload..vdm_payload + 4]);
        let product_type_raw = (idh >> 27) & 0x7;
        let dfp_type_raw = (idh >> 23) & 0x7;
        let is_sop_prime_vdo = (idh >> 27) & 0x7 == 3 || (idh >> 27) & 0x7 == 4 || (idh >> 27) & 0x7 == 6;
        vdm.id_header = Some(VdmIdHeader {
            usb_vid: format!("0x{:04X}", idh & 0xFFFF),
            pid: "--".into(),
            bcd_device: String::new(),
            is_product: product_type_raw != 0 || dfp_type_raw != 0,
            usb_host: (idh >> 31) & 1 != 0,
            usb_device: (idh >> 30) & 1 != 0,
            modal_op: match (idh >> 26) & 0x1 { 0 => "None", _ => "Supported" }.into(),
            product_type: match product_type_raw {
                0 => "Not a UFP/Cable",
                1 => "Hub",
                2 => "Peripheral",
                3 => "Passive Cable",
                4 => "Active Cable",
                5 => "AMA",
                6 => "VPD",
                _ => "Reserved",
            }.into(),
            dfp_product_type: if is_sop_prime_vdo {
                "--".into()
            } else {
                match dfp_type_raw {
                    0 => "Not a DFP",
                    1 => "PDUSB Hub",
                    2 => "PDUSB Host",
                    3 => "Power Brick",
                    4 => "AMC",
                    _ => "Reserved",
                }.into()
            },
        });

        // Cert Stat VDO
        if payload_vdos >= 2 {
            let cs = LittleEndian::read_u32(&pd[vdm_payload + 4..vdm_payload + 8]);
            vdm.cert_stat = Some(VdmCertStat {
                xid: format!("0x{:08X}", cs),
            });
        }

        // Product VDO 存在条件：num_objects >= 4 (即至少 ID Header + Cert Stat + Product 三个载荷 VDO)
        let has_product_vdo = payload_vdos >= 3;

        // Product VDO (PD 3.2 Table 6-38): [31:16]=PID, [15:0]=bcdDevice
        if has_product_vdo {
            let pv = LittleEndian::read_u32(&pd[vdm_payload + 8..vdm_payload + 12]);
            let pid = (pv >> 16) & 0xFFFF;
            let bcd = pv & 0xFFFF;
            if let Some(ref mut idh) = vdm.id_header {
                idh.pid = format!("0x{:04X}", pid);
                idh.bcd_device = format!("0x{:04X} ({:X}.{:02X})", bcd, (bcd >> 8) & 0xFF, bcd & 0xFF);
            }
            vdm.product = Some(VdmProduct {
                hw_version: "--".into(),
                fw_version: "--".into(),
                cable_type: String::new(),
                latency: String::new(),
                input_current: String::new(),
            });
        }

        // Cable VDO — Passive Cable / Active Cable (第 4 个载荷 VDO)
        let is_cable = product_type_raw == 3 || product_type_raw == 4;
        if is_cable && payload_vdos >= 4 {
            let cv = LittleEndian::read_u32(&pd[vdm_payload + 12..vdm_payload + 16]);
            // VDO Version: [23:21] 3-bit
            let vdo_version = (cv >> 21) & 0x7;
            // Connector (Type-C Plug): [19:18] 2-bit
            let connector = match (cv >> 18) & 0x3 {
                2 => "USB Type-C",
                3 => "Captive",
                _ => "--",
            };
            // EPR Mode Capable: [17] 1-bit
            let epr_capable = (cv >> 17) & 1 != 0;
            // Latency: [16:13] 4-bit (从1开始，0=Reserved)
            let latency_idx = (cv >> 13) & 0xF;
            let (latency_str, cable_length) = match latency_idx {
                1 => ("<10ns", "<1m"),
                2 => ("10-20ns", "~2m"),
                3 => ("20-30ns", "~3m"),
                4 => ("30-40ns", "~4m"),
                5 => ("40-50ns", "~5m"),
                6 => ("50-60ns", "~6m"),
                7 => ("60-70ns", "~7m"),
                8 => (">70ns", ">7m"),
                _ => ("--", "--"),
            };
            // Termination: [12:11] 2-bit
            let termination = match (cv >> 11) & 0x3 {
                0 => "VCONN not required",
                1 => "VCONN required",
                2 => "One end active",
                3 => "Both ends active",
                _ => "--",
            };
            // Max VBUS Voltage: [10:9] 2-bit
            let max_voltage = match (cv >> 9) & 0x3 {
                0 => "20V",
                1 => "30V",
                2 => "40V",
                3 => "50V",
                _ => "--",
            };
            // VBUS Current Handling: [6:5] 2-bit
            let current_cap = match (cv >> 5) & 0x3 {
                1 => "3A",
                2 => "5A",
                _ => "--",
            };
            // USB Highest Speed: [2:0] 3-bit
            let usb_speed = match cv & 0x7 {
                0 => "USB 2.0",
                1 => "USB 3.2 Gen1",
                2 => "USB 3.2/USB4 Gen2",
                3 => "USB4 Gen3",
                4 => "USB4 Gen4",
                _ => "--",
            };

            vdm.cable_vdo = Some(VdmCableVdo {
                hw_version: format!("{}", (cv >> 28) & 0xF),
                fw_version: format!("{}", (cv >> 24) & 0xF),
                cable_type: if product_type_raw == 3 { "Passive" } else { "Active" }.into(),
                latency: format!("{} ({})", latency_str, cable_length),
                max_voltage: max_voltage.into(),
                resistance: "--".into(),
                input_current: current_cap.into(),
                length: cable_length.into(),
                vdo_version: format!("1.{}", vdo_version),
                connector: connector.into(),
                termination: termination.into(),
                epr_capable,
                speed: usb_speed.into(),
            });
        }

        // AMA VDO — 仅 AMA (第 4 个载荷 VDO)
        if product_type_raw == 5 && payload_vdos >= 4 {
            let av = LittleEndian::read_u32(&pd[vdm_payload + 12..vdm_payload + 16]);
            let vconn_req = (av >> 4) & 1 != 0;
            let vconn_pwr = match (av >> 5) & 0x7 {
                0 => "1W",
                1 => "1.5W",
                2 => "2W",
                3 => "3W",
                4 => "4W",
                5 => "5W",
                6 => "6W",
                _ => "--",
            };
            let vbus_req = if (av >> 3) & 1 != 0 {
                "Not Required"
            } else {
                "Required"
            };
            let usb_speed = match av & 0x7 {
                0 => "USB 2.0",
                1 => "USB 3.2 Gen1",
                2 => "USB 3.2 Gen2",
                3 => "USB4 Gen2",
                4 => "USB4 Gen3",
                _ => "--",
            };
            vdm.ama_vdo = Some(VdmAmaVdo {
                hw_version: format!("{}", (av >> 28) & 0xF),
                fw_version: format!("{}", (av >> 24) & 0xF),
                cable_type: "AMA".into(),
                latency: usb_speed.into(),
                max_voltage: format!("VBUS: {}", vbus_req),
                input_current: if vconn_req { format!("VCONN: {}", vconn_pwr) } else { "VCONN: Not Req".into() },
            });
        }
    }

    Some(vdm)
}

// === 电参数据解析 ===
fn sanitize_f32(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

pub fn parse_electrical(data: &[u8]) -> ElectricalData {
    if data.len() < 57 {
        return ElectricalData { voltage: 0.0, current: 0.0, power: 0.0, cc1: 0.0, cc2: 0.0, d_plus: 0.0, d_minus: 0.0 };
    }
    let v = sanitize_f32(LittleEndian::read_f32(&data[46..50]));
    let c = sanitize_f32(LittleEndian::read_f32(&data[50..54])).abs();
    ElectricalData {
        voltage: v,
        current: c,
        power: sanitize_f32((v * c).abs()),
        cc1: sanitize_f32(data[55] as f32 / 10.0),
        cc2: sanitize_f32(data[56] as f32 / 10.0),
        d_plus: sanitize_f32(LittleEndian::read_f32(&data[30..34])),
        d_minus: sanitize_f32(LittleEndian::read_f32(&data[34..38])),
    }
}

// === 从 VDM / SCEDB / Manufacturer_Info 提取充电头与线缆信息 ===
pub fn extract_source_info(vdm: &VdmDetail) -> SourceInfo {
    let mut info = SourceInfo::default();
    if let Some(ref idh) = vdm.id_header {
        info.vid = idh.usb_vid.clone();
        info.pid = idh.pid.clone();
        info.bcd_device = if idh.bcd_device.is_empty() { "--".into() } else { idh.bcd_device.clone() };
        info.product_type = if idh.dfp_product_type != "--" && idh.dfp_product_type != "Not a DFP" {
            idh.dfp_product_type.clone()
        } else {
            idh.product_type.clone()
        };
    }
    if let Some(ref ama) = vdm.ama_vdo {
        info.hw_version = ama.hw_version.clone();
        info.fw_version = ama.fw_version.clone();
        info.speed = ama.latency.clone();
    }
    info
}

/// 从任意可能携带充电头厂商信息的报文提取 SourceInfo（Discover Identity / SCEDB / Manufacturer_Info）
pub fn extract_source_info_from_packet(pkt: &ParsedPdPacket, prev: &SourceInfo) -> Option<SourceInfo> {
    if let Some(ref vdm) = pkt.vdm {
        if pkt.sop == "SOP" && vdm.command == "Discover Identity" && vdm.vdm_type == "ACK" {
            let mut next = extract_source_info(vdm);
            if next.power == "--" {
                next.power = prev.power.clone();
            }
            if next.manufacturer == "--" {
                next.manufacturer = prev.manufacturer.clone();
            }
            if next.hw_version == "--" {
                next.hw_version = prev.hw_version.clone();
            }
            if next.fw_version == "--" {
                next.fw_version = prev.fw_version.clone();
            }
            return Some(next);
        }
    }
    let hdr = pkt.header.as_ref()?;
    if hdr.extended && hdr.message_type == 1 && !pkt.fields.is_empty() {
        // Source_Capabilities_Extended (SCEDB)
        let mut next = prev.clone();
        for f in &pkt.fields {
            match f.key.as_str() {
                "VID" => next.vid = f.value.clone(),
                "PID" => next.pid = f.value.clone(),
                "Source PDP" => next.power = f.value.clone(),
                "HW / FW" => {
                    let mut parts = f.value.split('/').map(|s| s.trim());
                    if let Some(hw) = parts.next() { next.hw_version = hw.into(); }
                    if let Some(fw) = parts.next() { next.fw_version = fw.into(); }
                }
                _ => {}
            }
        }
        return Some(next);
    }
    if hdr.extended && hdr.message_type == 7 && !pkt.fields.is_empty() {
        // Manufacturer_Info
        let mut next = prev.clone();
        for f in &pkt.fields {
            match f.key.as_str() {
                "VID" => next.vid = f.value.clone(),
                "PID" => next.pid = f.value.clone(),
                "Manufacturer" => next.manufacturer = f.value.clone(),
                _ => {}
            }
        }
        return Some(next);
    }
    None
}

pub fn extract_cable_info(vdm: &VdmDetail) -> CableInfo {
    let mut info = CableInfo::default();
    if let Some(ref idh) = vdm.id_header {
        info.vid = idh.usb_vid.clone();
        info.pid = idh.pid.clone();
        info.cable_type = idh.product_type.clone();
    }
    if let Some(ref prod) = vdm.product {
        info.hw_version = prod.hw_version.clone();
        info.fw_version = prod.fw_version.clone();
    }
    if let Some(ref cable) = vdm.cable_vdo {
        info.hw_version = cable.hw_version.clone();
        info.fw_version = cable.fw_version.clone();
        info.cable_type = cable.cable_type.clone();
        info.latency = cable.latency.clone();
        info.max_voltage = cable.max_voltage.clone();
        info.length = cable.length.clone();
        // 速度显示：USB 2.0 保留原名，其他按业界惯例显示实际带宽
        info.speed = match cable.speed.as_str() {
            "USB 2.0" => "USB 2.0".into(),
            "USB 3.2 Gen1" => "5Gbps".into(),
            "USB 3.2/USB4 Gen2" => "20Gbps".into(),
            "USB4 Gen3" => "40Gbps".into(),
            "USB4 Gen4" => "80Gbps".into(),
            _ => cable.speed.clone(),
        };
        info.input_current = cable.input_current.clone();
        // 计算最大功率: current × max_voltage
        let current_a: f32 = if cable.input_current.starts_with("5A") { 5.0 }
            else if cable.input_current.starts_with("3A") { 3.0 }
            else { 0.0 };
        let voltage_v: f32 = if cable.max_voltage == "50V" { 50.0 }
            else if cable.max_voltage == "40V" { 40.0 }
            else if cable.max_voltage == "30V" { 30.0 }
            else if cable.max_voltage == "20V" { 20.0 }
            else { 0.0 };
        if current_a > 0.0 && voltage_v > 0.0 {
            // 只显示线缆支持的最大协议功率：EPR 按 48V × current（如 5A → 240W），SPR 按 min(V, 20V) × current
            let max_power = if cable.epr_capable {
                (current_a * 48.0) as u32
            } else {
                (current_a * voltage_v.min(20.0)) as u32
            };
            info.power = format!("{}W", max_power);
        }
    }
    info
}

// === EPR RDO 解析 (message_type 9) ===
/// 解析 EPR_Request 的 RDO，区分 EPR Fixed 和 EPR AVS
///
/// **EPR AVS RDO** (类似 PPS RDO 但字段不同):
///   B31:28 = Object Position
///   B27:25 = Reserved (must be 0)
///   B24    = No USB Suspend
///   B23:22 = Reserved (must be 0)
///   B21:9  = Output Voltage (13-bit, 20mV units)
///   B8:0   = Operating Current (9-bit, 50mA units)
///
/// **EPR Fixed RDO** (与 SPR Fixed RDO 布局相同，但 B22=EPR Mode Capable 必须为 1):
///   B31:28 = Object Position, B27 = GiveBack, B26 = Cap Mismatch,
///   B25 = USB Comm, B24 = No Suspend, B23 = Unchunked, B22 = EPR Mode,
///   B21:20 = Reserved, B19:10 = Operating Current (10mA),
///   B9:0 = Max Operating Current (10mA)
///
/// 检测逻辑：AVS RDO 的 B27:25 和 B23:22 均为保留位(=0)，
/// 而 Fixed RDO 的 B22 必须是 1。因此 B23:22 != 0 → Fixed。
fn parse_epr_rdo_detail(dword: u32, matched_pdo: Option<&ParsedPdo>) -> (String, Vec<ParsedPdo>) {
    let obj_pos = ((dword >> 28) & 0xF) as u8;
    let avs_volt_raw = (dword >> 9) & 0xFFF; // B20:9 (12-bit, 20mV units)
    let avs_volt = avs_volt_raw as f32 * 0.02;

    let is_avs = match matched_pdo.map(|p| p.pdo_type.as_str()) {
        Some("EPR AVS") => true,
        Some("EPR Fixed") | Some("Fixed") => false,
        _ => {
            ((dword >> 27) & 1) == 0
                && ((dword >> 21) & 1) == 0
                && ((dword >> 7) & 0x3) == 0
                && (3.0..=60.0).contains(&avs_volt)
        }
    };

    if is_avs {
        let (give_back, cap_mismatch, usb_comm, no_suspend, unchunked, epr_capable) =
            rdo_common_flags(dword);
        let op_current = (dword & 0x7F) as f32 * 0.05; // B6:0 (7-bit, 50mA)
        let detail = RdoDetail {
            obj_pos,
            rdo_type: "EPR AVS RDO".into(),
            op_current: Some(op_current),
            max_current: Some(op_current),
            op_power: Some(avs_volt * op_current),
            max_power: Some(avs_volt * op_current),
            output_voltage: Some(avs_volt),
            give_back,
            cap_mismatch,
            usb_comm,
            no_suspend,
            unchunked,
            epr_capable,
            raw: format!("0x{:08X}", dword),
        };
        let mut flags = vec!["Requested".into(), "AVS".into()];
        if !epr_capable {
            flags.push("EPR".into());
        }
        push_rdo_flag_names(
            &mut flags,
            give_back,
            cap_mismatch,
            usb_comm,
            no_suspend,
            unchunked,
            epr_capable,
        );
        let mut lines = vec![
            format!("EPR AVS RDO [ObjPos:{}]", obj_pos),
            format!("  Output Voltage: {:.2}V", avs_volt),
            format!("  Operating Current: {:.2}A", op_current),
        ];
        format_rdo_flags_lines(&mut lines, &detail);
        let pdo = ParsedPdo {
            index: obj_pos,
            pdo_type: "EPR AVS".into(),
            voltage: format!("{:.2}", avs_volt),
            current: format!("{:.2}", op_current),
            raw: format!("0x{:08X}", dword),
            flags,
            role: "Request".into(),
            min_voltage: Some(avs_volt),
            max_voltage: Some(avs_volt),
            max_current: Some(op_current),
            max_power: Some(avs_volt * op_current),
            peak_current: None,
            pdp: None,
            is_epr: true,
            description: format!("{:.2}V @ {:.2}A", avs_volt, op_current),
            rdo_detail: Some(detail),
        };
        (lines.join("\n"), vec![pdo])
    } else {
        parse_fixed_rdo_detail(dword, true, matched_pdo)
    }
}

// === 完整报文解析 ===
pub fn parse_full_packet(raw_hex: &str) -> ParsedPdPacket {
    parse_full_packet_with_caps(raw_hex, &[])
}

/// 批量按原始报文顺序解析（使用独立本地 chunk 缓冲区，避免干扰实时 HID 重组）
pub fn parse_packet_batch(raw_hex_list: &[String]) -> Vec<ParsedPdPacket> {
    let mut local_chunks: HashMap<u8, ChunkEntry> = HashMap::new();
    let mut known_caps: Vec<ParsedPdo> = Vec::new();
    let mut out = Vec::with_capacity(raw_hex_list.len());
    for raw_hex in raw_hex_list {
        let pkt = parse_full_packet_inner(raw_hex, &known_caps, Some(&mut local_chunks));
        if (pkt.message_name == "Source_Capabilities"
            || pkt.message_name == "EPR_Source_Capabilities")
            && !pkt.pdos.is_empty()
        {
            let is_chunked = pkt
                .header
                .as_ref()
                .and_then(|h| h.ext_header.as_ref())
                .is_some_and(|e| e.chunked);
            if !is_chunked || pkt.pdos.len() >= known_caps.len() {
                known_caps = pkt.pdos.clone();
            }
        }
        out.push(pkt);
    }
    out
}

pub fn parse_full_packet_with_caps(raw_hex: &str, known_caps: &[ParsedPdo]) -> ParsedPdPacket {
    parse_full_packet_inner(raw_hex, known_caps, None)
}

fn parse_full_packet_inner(
    raw_hex: &str,
    known_caps: &[ParsedPdo],
    chunk_buf: Option<&mut HashMap<u8, ChunkEntry>>,
) -> ParsedPdPacket {
    let mut bytes = hex_to_bytes(raw_hex);
    // 截断 raw_hex 与 bytes：K2 帧 byte[1] 是 PD 数据长度（含 SOP 字节），总长 = 2 + byte[1]
    let truncated_hex = if bytes.len() >= 2 && bytes[0] == 0xFE {
        let pd_len = bytes[1] as usize;
        let total = 2 + pd_len;
        if total < bytes.len() {
            bytes.truncate(total);
            bytes.iter().map(|b| format!("{:02X}", b)).collect::<String>()
        } else {
            raw_hex.to_string()
        }
    } else {
        raw_hex.to_string()
    };

    let (pd, sop) = strip_k2_frame(&bytes);
    let header = parse_header(&pd, &sop);

    // 载荷长度 = PD 数据长度 - 1（减去 SOP 字节），夹紧到实际可用字节数 pd.len()
    let payload_length = if bytes.len() >= 2 && bytes[0] == 0xFE {
        (bytes[1] as usize).saturating_sub(1).min(pd.len())
    } else {
        pd.len()
    };

    let name = header.as_ref()
        .map(|h| h.message_type_name.clone())
        .unwrap_or_else(|| "Unknown".into());

    // 仅对真正的 PDO 消息解析 PDO（正确区分 Extended 消息号）
    let pdos = if header
        .as_ref()
        .is_some_and(|h| is_pdo_message(h.extended, h.message_type))
    {
        parse_pdos_from_data_inner(&bytes, chunk_buf)
    } else {
        vec![]
    };

    // 解析 VDM (仅非 Extended msg_type 15 或 Extended msg_type 30，避免把 Sink_Capabilities_Extended 误作 VDM)
    let vdm = if header.as_ref().is_some_and(|h| {
        (!h.extended && h.message_type == 15) || (h.extended && h.message_type == 30)
    }) {
        parse_vdm(&pd)
    } else {
        None
    };

    // 解析 RDO (Request / EPR_Request) — 结合已知 Source_Capabilities 准确区分 Fixed / Variable / Battery / PPS / SPR AVS / EPR AVS
    let is_request_msg = header.as_ref().is_some_and(|h| {
        !h.extended && h.num_objects > 0 && (h.message_type == 2 || h.message_type == 9)
    });
    let req_data_offset = if header.as_ref().is_some_and(|h| h.extended) { 4 } else { 2 };

    let mut fields: Vec<KeyValueField> = Vec::new();
    let (summary, request_pdos) = if is_request_msg && pd.len() >= req_data_offset + 4 {
        let rdo_dword = LittleEndian::read_u32(&pd[req_data_offset..req_data_offset + 4]);
        let msg_type = header.as_ref().map(|h| h.message_type).unwrap_or(0);
        let obj_pos = ((rdo_dword >> 28) & 0xF) as u8;
        let matched = known_caps.iter().find(|p| p.index == obj_pos);
        if msg_type == 9 {
            parse_epr_rdo_detail(rdo_dword, matched)
        } else {
            match matched.map(|p| p.pdo_type.as_str()) {
                Some("Battery") => parse_battery_rdo_detail(rdo_dword, matched),
                Some("SPR PPS") => parse_pps_or_spr_avs_rdo_detail(rdo_dword, false),
                Some("SPR AVS") => parse_pps_or_spr_avs_rdo_detail(rdo_dword, true),
                Some("Fixed") | Some("EPR Fixed") | Some("Variable") => {
                    parse_fixed_rdo_detail(rdo_dword, false, matched)
                }
                _ => {
                    // 无上下文回退：严格检查 PPS/AVS 保留位 B21=0 与 B8:7=0（不再错误检查 B31:B30！）
                    let pps_volt_raw = (rdo_dword >> 9) & 0xFFF; // B20:9 (12-bit)
                    let pps_volt = pps_volt_raw as f32 * 0.02;
                    let is_pps_like = ((rdo_dword >> 21) & 1) == 0
                        && ((rdo_dword >> 7) & 0x3) == 0
                        && ((rdo_dword >> 27) & 1) == 0
                        && (3.0..=50.0).contains(&pps_volt);
                    if is_pps_like {
                        parse_pps_or_spr_avs_rdo_detail(rdo_dword, false)
                    } else {
                        parse_fixed_rdo_detail(rdo_dword, false, None)
                    }
                }
            }
        }
    } else if !pdos.is_empty() {
        (pdos.iter().map(|p| format!("[{}] {} {} {}", p.index, p.pdo_type, p.voltage, p.current)).collect::<Vec<_>>().join(", "), vec![])
    } else if let Some(ref vdm) = vdm {
        let extra = if let Some(ref dp) = vdm.dp_detail {
            format!(" · {}", dp.kind)
        } else if !vdm.svids.is_empty() {
            format!(" · [{}]", vdm.svids.join(", "))
        } else if let Some(ref idh) = vdm.id_header {
            format!(" · VID {}", idh.usb_vid)
        } else {
            String::new()
        };
        let ver = if vdm.svdm_version.is_empty() {
            String::new()
        } else {
            format!(" SVDM v{}", vdm.svdm_version)
        };
        (format!("{} {} ({}){}{}", vdm.svid, vdm.command, vdm.vdm_type, ver, extra), vec![])
    } else if let Some(ref hdr) = header {
        let (s, f) = parse_data_or_ext_fields(hdr, &pd);
        fields = f;
        (s, vec![])
    } else {
        (String::new(), vec![])
    };

    // 合并 Request RDO 解析出的 PDO 信息
    let mut all_pdos = pdos;
    all_pdos.extend(request_pdos);

    ParsedPdPacket {
        message_name: name,
        sop,
        header,
        pdos: all_pdos,
        vdm,
        fields,
        summary,
        raw_hex: truncated_hex,
        payload_length,
    }
}

fn hex_to_bytes(hex: &str) -> Vec<u8> {
    let clean: String = hex.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if !clean.len().is_multiple_of(2) { return vec![]; }
    (0..clean.len())
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&clean[i..i + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_k2_frame(header: u16, objects: &[u32], extended: bool, ext_header: Option<u16>) -> String {
        let mut pd = Vec::new();
        pd.extend_from_slice(&header.to_le_bytes());
        if extended {
            if let Some(eh) = ext_header {
                pd.extend_from_slice(&eh.to_le_bytes());
            }
        }
        for obj in objects {
            pd.extend_from_slice(&obj.to_le_bytes());
        }
        let mut frame = vec![0xFE, (pd.len() + 1) as u8, 0xE0];
        frame.extend_from_slice(&pd);
        frame.iter().map(|b| format!("{:02X}", b)).collect()
    }

    #[test]
    fn parses_source_and_sink_fixed_pdos_accurately() {
        // Source 5V/3A (DRP=1, ExtPwr=1, USBComm=1, EPR=1, Peak=1)
        let src_5v = (1 << 29) | (1 << 27) | (1 << 26) | (1 << 23) | (1 << 20) | (100 << 10) | 300;
        let src_hex = make_k2_frame(0x11A1, &[src_5v], false, None);
        let src_pkt = parse_full_packet(&src_hex);
        assert_eq!(src_pkt.pdos.len(), 1);
        let p = &src_pkt.pdos[0];
        assert_eq!(p.pdo_type, "Fixed");
        assert_eq!(p.role, "Source");
        assert_eq!(p.voltage, "5.00");
        assert_eq!(p.current, "3.00");
        assert!(p.flags.contains(&"DRP".to_string()));
        assert!(p.flags.contains(&"EPR".to_string()));
        assert!(p.flags.contains(&"Peak:1".to_string()));
        assert_eq!(p.max_power, Some(15.0));

        // Sink 5V/3A (HigherCap=1, FRS=3.0A@5V -> bits 24:23 = 3)
        let snk_5v = (1 << 28) | (3 << 23) | (100 << 10) | 300;
        let snk_hex = make_k2_frame(0x1144, &[snk_5v], false, None);
        let snk_pkt = parse_full_packet(&snk_hex);
        let sp = &snk_pkt.pdos[0];
        assert_eq!(sp.role, "Sink");
        assert!(sp.flags.contains(&"HigherCap".to_string()));
        assert!(sp.flags.contains(&"FRS:3.0A".to_string()));
        assert!(!sp.flags.contains(&"USBSusp".to_string()));
    }

    #[test]
    fn parses_apdo_pps_spr_avs_epr_avs_without_double_unit() {
        // SPR PPS: 5.0-21.0V, 5.00A, PwrLimited=1
        let pps = (3 << 30) | (1 << 27) | (210 << 17) | (50 << 8) | 100;
        // EPR AVS: 15.0-28.0V, 140W, Peak=2
        let epr_avs = (3 << 30) | (1 << 28) | (2 << 26) | (280 << 17) | (150 << 8) | 140;
        // SPR AVS: 9-20V, 3.00A@15V, 2.25A@20V
        let spr_avs = (3 << 30) | (2 << 28) | (300 << 10) | 225;

        let pkt = parse_full_packet(&make_k2_frame(0xB1B1, &[pps, epr_avs, spr_avs], true, Some(12)));
        assert_eq!(pkt.pdos.len(), 3);
        assert_eq!(pkt.pdos[0].pdo_type, "SPR PPS");
        assert_eq!(pkt.pdos[0].voltage, "5.0-21.0");
        assert_eq!(pkt.pdos[0].current, "5.00");
        assert!(pkt.pdos[0].flags.contains(&"PwrLimited".to_string()));

        assert_eq!(pkt.pdos[1].pdo_type, "EPR AVS");
        assert_eq!(pkt.pdos[1].pdp, Some(140));
        assert!(pkt.pdos[1].is_epr);

        assert_eq!(pkt.pdos[2].pdo_type, "SPR AVS");
        assert_eq!(pkt.pdos[2].voltage, "9-20");
        assert_eq!(pkt.pdos[2].current, "3.00/2.25");
        assert_eq!(pkt.pdos[2].max_power, Some(45.0));
    }

    #[test]
    fn fixed_rdo_at_objpos_4_not_misclassified_as_pps() {
        let src_20v = (400 << 10) | 500; // 20V 5A
        let caps = parse_full_packet(&make_k2_frame(0x41A1, &[100 << 10 | 300, 180 << 10 | 300, 300 << 10 | 300, src_20v], false, None));
        // Fixed RDO ObjPos=4 (rdo_type_bits == 1!), CapMismatch=0, USBComm=1, Op=3.00A, Max=5.00A
        let rdo = (4 << 28) | (1 << 25) | (300 << 10) | 500;
        let req_pkt = parse_full_packet_with_caps(&make_k2_frame(0x1082, &[rdo], false, None), &caps.pdos);
        assert_eq!(req_pkt.pdos[0].pdo_type, "Fixed");
        assert_eq!(req_pkt.pdos[0].voltage, "20.00");
        assert_eq!(req_pkt.pdos[0].current, "3.00");
        assert!(req_pkt.pdos[0].rdo_detail.is_some());
    }

    #[test]
    fn pps_rdo_uses_12bit_voltage_and_ignores_no_suspend_bit() {
        let pps = (3 << 30) | (210 << 17) | (50 << 8) | 100;
        let caps = parse_full_packet(&make_k2_frame(0x11A1, &[pps], false, None));
        // PPS RDO ObjPos=1, NoSuspend=1 (bit 24!), Output=11.00V (550 * 20mV), OpCurrent=3.00A (60 * 50mA)
        let pps_rdo = (1 << 28) | (1 << 24) | (550 << 9) | 60;
        let req_pkt = parse_full_packet_with_caps(&make_k2_frame(0x1082, &[pps_rdo], false, None), &caps.pdos);
        let p = &req_pkt.pdos[0];
        assert_eq!(p.pdo_type, "SPR PPS");
        assert_eq!(p.voltage, "11.00");
        assert_eq!(p.current, "3.00");
        assert!(p.rdo_detail.as_ref().unwrap().no_suspend);
    }

    #[test]
    fn scedb_not_misparsed_as_pdo_and_epr_mode_decoded() {
        // Extended msg type 1 = Source_Capabilities_Extended (24 bytes)
        let scedb_objs = [0x01402B0Eu32, 0x00001234, 0x00000201, 0, 0, 0x8C000000];
        let scedb = parse_full_packet(&make_k2_frame(0xE1A1, &scedb_objs, true, Some(24)));
        assert!(scedb.pdos.is_empty());
        assert!(scedb.summary.contains("PDP:140W"));
        assert!(!scedb.fields.is_empty());

        // Non-extended msg type 10 = EPR_Mode Enter Succeeded
        let epr_mode = parse_full_packet(&make_k2_frame(0x108A, &[3u32 << 24], false, None));
        assert!(epr_mode.summary.contains("Enter Succeeded"));
    }

    #[test]
    fn parses_dp_alt_mode_and_charger_identity_from_real_frames() {
        // Real DP Capabilities VDO from CSV#32
        let dp_modes = parse_full_packet("FE0BC08F5143A001FF45000C00");
        let _ = dp_modes; // ensure no panic on arbitrary frame
        let dp_cap_hex = make_k2_frame(0x21A1u16 & 0xF000 | 0x00AF, &[0xFF01A043, 0x000C0045], false, None);
        let dp_cap_pkt = parse_full_packet(&dp_cap_hex);
        let dp = dp_cap_pkt.vdm.as_ref().unwrap().dp_detail.as_ref().unwrap();
        assert_eq!(dp.kind, "DP Capabilities");
        assert!(dp.fields.iter().any(|f| f.key == "UFP_D Pins" && f.value.contains("Pin C") && f.value.contains("Pin D")));

        // Real DP Configure VDO from CSV#42 (Pin D = 2-Lane DP + USB3)
        let dp_cfg_hex = make_k2_frame(0x20AF, &[0xFF01A111, 0x00000806], false, None);
        let dp_cfg = parse_full_packet(&dp_cfg_hex);
        let cfg = dp_cfg.vdm.as_ref().unwrap().dp_detail.as_ref().unwrap();
        assert_eq!(cfg.kind, "DP Configure");
        assert!(cfg.fields.iter().any(|f| f.key == "Pin Assignment" && f.value.contains("Pin D")));

        // Real Charger Discover Identity ACK from S10#25 (Zimi Power Brick)
        let chg_hex = make_k2_frame(0x40AF, &[0xFF00A041, 0x05E02B01, 0x00000000, 0x0000A819], false, None);
        let chg = parse_full_packet(&chg_hex);
        let idh = chg.vdm.as_ref().unwrap().id_header.as_ref().unwrap();
        assert_eq!(idh.usb_vid, "0x2B01");
        assert_eq!(idh.dfp_product_type, "Power Brick");
        assert!(chg.vdm.as_ref().unwrap().cable_vdo.is_none());

        // Real Enter_USB (USB4 Gen3 Active Re-Timer 5A DP+PCIe)
        let eudo = (2 << 28) | (1 << 26) | (2 << 21) | (1 << 19) | (3 << 17) | (1 << 16) | (1 << 15);
        let eu = parse_full_packet(&make_k2_frame(0x10A8, &[eudo], false, None));
        assert!(eu.summary.contains("USB4"));
        assert!(eu.fields.iter().any(|f| f.key == "Tunneling" && f.value.contains("PCIe") && f.value.contains("DP")));

        // Extended msg 15 must be Sink_Capabilities_Extended, NOT Vendor_Defined
        let skedb = parse_full_packet(&make_k2_frame(0x80AF, &[0; 4], true, Some(16)));
        assert_eq!(skedb.message_name, "Sink_Capabilities_Extended");
        assert!(skedb.vdm.is_none());
    }

    #[test]
    fn parses_epr_sink_capabilities_extended_msg_18() {
        let snk_28v = (560 << 10) | 500;
        let pkt = parse_full_packet(&make_k2_frame(0x91B2, &[snk_28v], true, Some(4)));
        assert_eq!(pkt.message_name, "EPR_Sink_Capabilities");
        assert_eq!(pkt.pdos.len(), 1);
        assert_eq!(pkt.pdos[0].pdo_type, "EPR Fixed");
        assert_eq!(pkt.pdos[0].role, "Sink");
        assert_eq!(pkt.pdos[0].voltage, "28.00");
    }
}
