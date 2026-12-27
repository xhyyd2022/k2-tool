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
    pub hw_version: String,
    pub fw_version: String,
    pub product_type: String,
    pub speed: String,
    pub power: String,
}

impl Default for SourceInfo {
    fn default() -> Self {
        Self {
            vid: "--".into(), pid: "--".into(),
            hw_version: "--".into(), fw_version: "--".into(),
            product_type: "--".into(), speed: "--".into(), power: "--".into(),
        }
    }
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
pub struct VdmDetail {
    pub svid: String,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VdmIdHeader {
    pub usb_vid: String,
    pub pid: String,
    pub bcd_device: String,
    pub is_product: bool,
    pub modal_op: String,
    pub product_type: String,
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
fn try_reassemble_chunks(
    message_type: u8,
    data_size: u16,
    chunk_number: u8,
    chunk_payload: &[u8],
) -> Option<Vec<u8>> {
    let mut buffers = CHUNK_BUFFER.lock().unwrap();

    // 清理超时条目（5 秒未更新视为废弃）
    buffers.retain(|_, entry| entry.last_update.elapsed().as_secs() < CHUNK_TIMEOUT_SECS);

    let key = message_type;
    let total_chunks = (data_size as usize).div_ceil(MAX_CHUNK_PAYLOAD) as u8;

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
            6 => "Alert",
            7 => "Manufacturer_Info",
            12 => "PPS_Status",
            13 => "Country_Info",
            14 => "Country_Codes",
            15 => "Vendor_Defined",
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
            13 => "Soft_Reset", 16 => "Not_Supported", 18 => "Get_Status",
            20 => "Get_PPS_Status", _ => "Unknown_Control",
        }
    } else {
        match msg_type {
            1 => "Source_Capabilities", 2 => "Request", 3 => "BIST",
            4 => "Sink_Capabilities", 5 => "Battery_Status", 6 => "Alert",
            8 => "Enter_USB", 9 => "EPR_Request", 10 => "EPR_Mode",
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

pub fn parse_pdos_from_data(data: &[u8]) -> Vec<ParsedPdo> {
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
            if let Some(complete_data) = try_reassemble_chunks(
                header.message_type,
                ext.data_size,
                ext.chunk_number,
                chunk_payload,
            ) {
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

fn parse_epr_mode_summary(pd: &[u8], extended: bool) -> String {
    let off = if extended { 4 } else { 2 };
    if pd.len() < off + 4 {
        return "EPR_Mode".into();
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
    if action == 4 {
        let reason = match data {
            0 => "Unknown cause",
            1 => "Cable not EPR capable",
            2 => "Source failed to become VCONN source",
            3 => "EPR Mode Capable bit not set in RDO",
            4 => "Source unable to enter EPR Mode",
            5 => "EPR Mode Capable bit not set in PDO",
            _ => "Reserved",
        };
        format!("EPR_Mode: {} ({})", action_name, reason)
    } else if action == 1 && data > 0 {
        format!("EPR_Mode: {} (PDP {}W)", action_name, data)
    } else {
        format!("EPR_Mode: {}", action_name)
    }
}

fn parse_scedb_summary(pd: &[u8]) -> String {
    // Source_Capabilities_Extended Data Block (PD 3.2 Table 6-52), 24 bytes after 4-byte headers
    let off = 4;
    if pd.len() < off + 24 {
        return "Source_Capabilities_Extended".into();
    }
    let d = &pd[off..];
    let vid = LittleEndian::read_u16(&d[0..2]);
    let pid = LittleEndian::read_u16(&d[2..4]);
    let fw_ver = d[9];
    let hw_ver = d[10];
    let pdp = d[23];
    format!(
        "SCEDB VID:0x{:04X} PID:0x{:04X} HW:{} FW:{} PDP:{}W",
        vid, pid, hw_ver, fw_ver, pdp
    )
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
    let vdm_offset = if extended { 4 } else { 2 };

    if pd.len() < vdm_offset + 4 { return None; }

    // VDM Header = 第一个 Data Object
    let vdm_header = LittleEndian::read_u32(&pd[vdm_offset..vdm_offset + 4]);
    let svid = ((vdm_header >> 16) & 0xFFFF) as u16;
    let structured = (vdm_header >> 15) & 1 != 0;
    let _svdm_version = (vdm_header >> 13) & 0x3;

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
        16 => "DP Status",
        17 => "DP Configure",
        _ => "Unknown",
    };
    let command_type = if structured { "Structured" } else { "Unstructured" };

    let mut vdm = VdmDetail {
        svid: format!("0x{:04X}", svid),
        vdm_type: vdm_type.into(),
        command: command.into(),
        command_type: command_type.into(),
        raw: format!("0x{:08X}", vdm_header),
        id_header: None,
        cert_stat: None,
        product: None,
        cable_vdo: None,
        ama_vdo: None,
    };

    // Discover Identity ACK 响应解析
    // VDM payload 起始 = vdm_offset + 4 (VDM Header 占4字节)
    let vdm_payload = vdm_offset + 4;
    if command == "Discover Identity" && vdm_type == "ACK" && pd.len() >= vdm_payload + 4 {
        // ID Header VDO
        let idh = LittleEndian::read_u32(&pd[vdm_payload..vdm_payload + 4]);
        let product_type_raw = (idh >> 27) & 0x7;
        vdm.id_header = Some(VdmIdHeader {
            usb_vid: format!("0x{:04X}", idh & 0xFFFF),
            pid: "--".into(),
            bcd_device: String::new(),
            is_product: (idh >> 27) & 1 != 0,
            modal_op: match (idh >> 26) & 0x1 { 0 => "None", _ => "Supported" }.into(),
            product_type: match product_type_raw {
                0 => "Not a Cable/VPD",
                1 => "Hub",
                2 => "Peripheral",
                3 => "Passive Cable",
                4 => "Active Cable",
                5 => "AMA",
                6 => "VPD",
                _ => "Reserved",
            }.into(),
        });

        // Cert Stat VDO
        if pd.len() >= vdm_payload + 8 {
            let cs = LittleEndian::read_u32(&pd[vdm_payload + 4..vdm_payload + 8]);
            vdm.cert_stat = Some(VdmCertStat {
                xid: format!("0x{:08X}", cs),
            });
        }

        // 判断 VDO 布局：有 Product VDO 时 Cable VDO 在偏移 12，否则在偏移 8
        // Product VDO 存在条件：至少有 4 个 VDO (ID Header + Cert Stat + Product + Cable/AMA)
        let available_bytes = pd.len().saturating_sub(vdm_payload);
        let has_product_vdo = available_bytes >= 16;

        // Product VDO: [15:0]=PID, [31:16]=bcdDevice
        if has_product_vdo {
            let pv = LittleEndian::read_u32(&pd[vdm_payload + 8..vdm_payload + 12]);
            let pid = pv & 0xFFFF;
            let bcd = (pv >> 16) & 0xFFFF;
            if let Some(ref mut idh) = vdm.id_header {
                idh.pid = format!("0x{:04X}", pid);
                idh.bcd_device = format!("{}.{}", (bcd >> 8) & 0xFF, bcd & 0xFF);
            }
            vdm.product = Some(VdmProduct {
                hw_version: format!("{}.{}", (pv >> 28) & 0xF, (pv >> 24) & 0xF),
                fw_version: format!("{}.{}", (pv >> 20) & 0xF, (pv >> 16) & 0xF),
                cable_type: String::new(),
                latency: String::new(),
                input_current: String::new(),
            });
        }

        // Cable VDO — Passive Cable / Active Cable
        // 位字段 (PD 3.0/3.1 VDO Version 1.0, 参考 ag-scripts.js + Linux kernel pd_vdo.h):
        //   [31:28]=HW [27:24]=FW [23:21]=VDO Version [20]=Reserved
        //   [19:18]=Type-C Plug (2=USB-C, 3=Captive) [17]=EPR Mode Capable
        //   [16:13]=Cable Latency (4-bit) [12:11]=Termination [10:9]=Max VBUS Voltage
        //   [8:7]=Reserved [6:5]=VBUS Current [4:3]=Reserved [2:0]=USB Highest Speed
        let cable_vdo_offset = if has_product_vdo { 12 } else { 8 };
        let is_cable = product_type_raw == 3 || product_type_raw == 4;
        if is_cable && pd.len() >= vdm_payload + cable_vdo_offset + 4 {
            let cv = LittleEndian::read_u32(&pd[vdm_payload + cable_vdo_offset..vdm_payload + cable_vdo_offset + 4]);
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

        // AMA VDO — 仅 AMA
        let ama_vdo_offset = if has_product_vdo { 16 } else { 12 };
        if product_type_raw == 5 && pd.len() >= vdm_payload + ama_vdo_offset + 4 {
            let av = LittleEndian::read_u32(&pd[vdm_payload + ama_vdo_offset..vdm_payload + ama_vdo_offset + 4]);
            vdm.ama_vdo = Some(VdmAmaVdo {
                // HW/FW: 4-bit BCD encoded [31:28]=HW, [27:24]=FW
                hw_version: format!("{}", (av >> 28) & 0xF),
                fw_version: format!("{}", (av >> 24) & 0xF),
                cable_type: "AMA".into(),
                latency: format!("USB {}", match (av >> 6) & 0x7 {
                    0 => "2.0",
                    1 => "3.2 Gen1",
                    2 => "3.2 Gen2",
                    3 => "4 Gen2",
                    _ => "4 Gen3",
                }),
                max_voltage: String::new(),
                input_current: String::new(),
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

// === 从 VDM 提取线缆信息 ===
pub fn extract_source_info(vdm: &VdmDetail) -> SourceInfo {
    let mut info = SourceInfo::default();
    if let Some(ref idh) = vdm.id_header {
        info.vid = idh.usb_vid.clone();
        info.pid = idh.pid.clone();
        info.product_type = idh.product_type.clone();
    }
    if let Some(ref prod) = vdm.product {
        info.hw_version = prod.hw_version.clone();
        info.fw_version = prod.fw_version.clone();
    }
    info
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
            let spr_power = (current_a * voltage_v) as u32;
            // EPR: 根据 Cable VDO bit[17] 实际标识判断，非功率推算
            if cable.epr_capable {
                let epr_power = (current_a * 48.0) as u32;
                if epr_power > spr_power {
                    info.power = format!("{}W/{}W", spr_power, epr_power);
                } else {
                    info.power = format!("{}W", spr_power);
                }
            } else {
                info.power = format!("{}W", spr_power);
            }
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
    let reserved_high = (dword >> 25) & 0x7; // B27:25 (AVS=0)
    let reserved_low = (dword >> 22) & 0x3;  // B23:22 (AVS=0, Fixed B22=1)
    let avs_volt_raw = (dword >> 9) & 0x1FFF; // B21:9 (13-bit, 20mV units)
    let avs_volt = avs_volt_raw as f32 * 0.02;

    let is_avs = match matched_pdo.map(|p| p.pdo_type.as_str()) {
        Some("EPR AVS") => true,
        Some("EPR Fixed") | Some("Fixed") => false,
        _ => reserved_high == 0 && reserved_low == 0 && (3.0..=60.0).contains(&avs_volt),
    };

    if is_avs {
        let op_current = (dword & 0x1FF) as f32 * 0.05; // B8:0 (9-bit, 50mA)
        let no_suspend = (dword >> 24) & 1 != 0;
        let detail = RdoDetail {
            obj_pos,
            rdo_type: "EPR AVS RDO".into(),
            op_current: Some(op_current),
            max_current: Some(op_current),
            op_power: Some(avs_volt * op_current),
            max_power: Some(avs_volt * op_current),
            output_voltage: Some(avs_volt),
            give_back: false,
            cap_mismatch: false,
            usb_comm: false,
            no_suspend,
            unchunked: false,
            epr_capable: true,
            raw: format!("0x{:08X}", dword),
        };
        let mut flags = vec!["Requested".into(), "EPR".into(), "AVS".into()];
        if no_suspend {
            flags.push("NoSuspend".into());
        }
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
        let lines = [
            format!("EPR AVS RDO [ObjPos:{}]", obj_pos),
            format!("  Output Voltage: {:.2}V", avs_volt),
            format!("  Operating Current: {:.2}A", op_current),
            format!("  No USB Suspend: {}", if no_suspend { "Yes" } else { "No" }),
        ];
        (lines.join("\n"), vec![pdo])
    } else {
        parse_fixed_rdo_detail(dword, true, matched_pdo)
    }
}

// === 完整报文解析 ===
pub fn parse_full_packet(raw_hex: &str) -> ParsedPdPacket {
    parse_full_packet_with_caps(raw_hex, &[])
}

/// 批量按原始报文顺序解析（自动携带 Source_Capabilities 上下文用于精确解码 RDO）
pub fn parse_packet_batch(raw_hex_list: &[String]) -> Vec<ParsedPdPacket> {
    clear_chunk_buffer();
    let mut known_caps: Vec<ParsedPdo> = Vec::new();
    let mut out = Vec::with_capacity(raw_hex_list.len());
    for raw_hex in raw_hex_list {
        let pkt = parse_full_packet_with_caps(raw_hex, &known_caps);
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
    clear_chunk_buffer();
    out
}

pub fn parse_full_packet_with_caps(raw_hex: &str, known_caps: &[ParsedPdo]) -> ParsedPdPacket {
    let bytes = hex_to_bytes(raw_hex);
    let (pd, sop) = strip_k2_frame(&bytes);
    let header = parse_header(&pd, &sop);

    // 截断 raw_hex：K2 帧 byte[1] 是 PD 数据长度（含 SOP 字节），总长 = 2 + byte[1]
    let truncated_hex = if bytes.len() >= 2 && bytes[0] == 0xFE {
        let pd_len = bytes[1] as usize;
        let total = 2 + pd_len;
        if total < bytes.len() {
            bytes[..total].iter().map(|b| format!("{:02X}", b)).collect::<String>()
        } else {
            raw_hex.to_string()
        }
    } else {
        raw_hex.to_string()
    };

    // 载荷长度 = PD 数据长度 - 1（减去 SOP 字节）
    let payload_length = if bytes.len() >= 2 && bytes[0] == 0xFE {
        (bytes[1] as usize).saturating_sub(1)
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
        parse_pdos_from_data(&bytes)
    } else {
        vec![]
    };

    // 解析 VDM (Vendor_Defined 或 Vendor_Defined_Extended)
    let vdm = if header.as_ref().is_some_and(|h| {
        h.message_type == 15 || (h.extended && h.message_type == 30)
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
    } else if header.as_ref().is_some_and(|h| !h.extended && h.message_type == 10) {
        (parse_epr_mode_summary(&pd, false), vec![])
    } else if header.as_ref().is_some_and(|h| h.extended && h.message_type == 1) {
        (parse_scedb_summary(&pd), vec![])
    } else if !pdos.is_empty() {
        (pdos.iter().map(|p| format!("[{}] {} {} {}", p.index, p.pdo_type, p.voltage, p.current)).collect::<Vec<_>>().join(", "), vec![])
    } else if let Some(ref vdm) = vdm {
        let svdm_ver = if vdm.command_type == "Structured" {
            let is_ext = header.as_ref().is_some_and(|h| h.extended);
            let vdm_off = if is_ext { 4 } else { 2 };
            let vdm_header = if pd.len() >= vdm_off + 4 { LittleEndian::read_u32(&pd[vdm_off..vdm_off + 4]) } else { 0 };
            format!(" SVDM v{}.{}", (vdm_header >> 13) & 0x3, 0)
        } else {
            String::new()
        };
        (format!("{} {} {} ({}){}", vdm.svid, if vdm.command_type == "Structured" { "STRUCT" } else { "UNSTRUCT" }, vdm.command, vdm.vdm_type, svdm_ver), vec![])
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
        summary,
        raw_hex: truncated_hex,
        payload_length,
    }
}

fn hex_to_bytes(hex: &str) -> Vec<u8> {
    let clean: String = hex.chars().filter(|c| !c.is_whitespace()).collect();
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

        // Non-extended msg type 10 = EPR_Mode Enter Succeeded
        let epr_mode = parse_full_packet(&make_k2_frame(0x108A, &[3u32 << 24], false, None));
        assert!(epr_mode.summary.contains("Enter Succeeded"));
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
