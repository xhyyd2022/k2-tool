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
pub struct ParsedPdo {
    pub index: u8,
    pub pdo_type: String,
    pub voltage: String,
    pub current: String,
    pub raw: String,
    pub flags: Vec<String>,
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
    let total_chunks = ((data_size as usize + MAX_CHUNK_PAYLOAD - 1) / MAX_CHUNK_PAYLOAD) as u8;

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

    let entry = match buffers.get_mut(&key) {
        Some(e) => e,
        None => return None, // 非首 chunk 但没有对应条目（可能已被清理）
    };

    entry.chunks.insert(chunk_number, chunk_payload.to_vec());
    entry.last_update = Instant::now();

    // 检查是否收集完毕（所有 chunk 都必须存在，缺片 ⇒ 失败）
    if entry.chunks.len() as u8 >= entry.total_chunks {
        let mut result = vec![0u8; entry.data_size as usize];
        let mut offset: usize = 0;
        for i in 0..entry.total_chunks {
            match entry.chunks.get(&i) {
                Some(chunk) => {
                    let copy_len = std::cmp::min(chunk.len(), data_size as usize - offset);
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
        }.into()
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

// === PDO 解析 (PD 3.2) ===
fn parse_fixed_pdo(dword: u32, is_epr: bool) -> ParsedPdo {
    let voltage = ((dword >> 10) & 0x3FF) as f32 * 0.05;
    let current = (dword & 0x3FF) as f32 * 0.01;
    let mut flags = vec![];
    if (dword >> 29) & 1 != 0 { flags.push("DRP".into()); }
    if (dword >> 28) & 1 != 0 { flags.push("USBSusp".into()); }
    if (dword >> 27) & 1 != 0 { flags.push("ExtPwr".into()); }
    if (dword >> 26) & 1 != 0 { flags.push("USBComm".into()); }
    if (dword >> 25) & 1 != 0 { flags.push("DRD".into()); }
    if (dword >> 24) & 1 != 0 { flags.push("Unchunked".into()); }
    let epr_capable = (dword >> 23) & 1 != 0;
    if epr_capable { flags.push("EPR".into()); }
    // Peak Current (bits 21:20): overload capability
    let peak = (dword >> 20) & 0x3;
    if peak > 0 { flags.push(format!("Peak:{}", peak)); }

    // "EPR Fixed" 仅在 EPR_Source_Capabilities 消息中标注
    // SPR Source_Capabilities 中的 epr_capable 位只表示"支持 EPR"，不是 PDO 类型
    let pdo_type = if is_epr {
        "EPR Fixed".into()
    } else {
        "Fixed".into()
    };

    ParsedPdo {
        index: 0,
        pdo_type,
        voltage: format!("{:.2}", voltage),
        current: format!("{:.2}", current),
        raw: format!("0x{:08X}", dword),
        flags,
    }
}

fn parse_apdo(dword: u32) -> ParsedPdo {
    let apdo_type = (dword >> 28) & 0x3;
    match apdo_type {
        0 => {
            // SPR PPS (PD 3.2 Table 10-4)
            // [27]=PwrLimited [24:17]=MaxV(8-bit,100mV) [15:8]=MinV(8-bit,100mV) [6:0]=MaxC(7-bit,50mA)
            // Bit16 and Bit7 are Reserved
            let max_v = ((dword >> 17) & 0xFF) as f32 * 0.1;
            let min_v = ((dword >> 8) & 0xFF) as f32 * 0.1;
            let max_c = (dword & 0x7F) as f32 * 0.05;
            let mut flags = vec!["PPS".into()];
            if (dword >> 27) & 1 != 0 { flags.push("PwrLimited".into()); }
            ParsedPdo {
                index: 0, pdo_type: "SPR PPS".into(),
                voltage: format!("{:.1}-{:.1}", min_v, max_v),
                current: format!("{:.2}", max_c),
                raw: format!("0x{:08X}", dword), flags,
            }
        }
        1 => {
            // EPR AVS (PD 3.2 Table 10-6)
            // [27:26]=PeakCurrent [25:17]=MaxV(9-bit,100mV) [15:8]=MinV(8-bit,100mV) [7:0]=PDP(8-bit,1W)
            // Bit16 is Reserved
            let max_v = ((dword >> 17) & 0x1FF) as f32 * 0.1;
            let min_v = ((dword >> 8) & 0xFF) as f32 * 0.1;
            let pdp = (dword & 0xFF) as u32;
            let mut flags = vec!["EPR".into()];
            let peak = (dword >> 26) & 0x3;
            if peak > 0 { flags.push(format!("Peak:{}", peak)); }
            ParsedPdo {
                index: 0, pdo_type: "EPR AVS".into(),
                voltage: format!("{:.1}-{:.1}", min_v, max_v),
                current: format!("{}W", pdp),
                raw: format!("0x{:08X}", dword), flags,
            }
        }
        2 => {
            // SPR AVS (PD 3.2 Table 10-5)
            // [27:26]=PeakCurrent [23:20]=PDP(4-bit,1W) [19:10]=MaxC@20V(10-bit,10mA) [9:0]=MaxC@15V(10-bit,10mA)
            let current1 = ((dword >> 10) & 0x3FF) as f32 * 0.01;
            let current2 = (dword & 0x3FF) as f32 * 0.01;
            let _pdp = ((dword >> 20) & 0xF) as u32; // PDP (max power), available if needed
            let peak = (dword >> 26) & 0x3;
            let mut flags = vec!["AVS".into()];
            if peak > 0 { flags.push(format!("Peak:{}", peak)); }
            ParsedPdo {
                index: 0, pdo_type: "SPR AVS".into(),
                voltage: "9-20V".into(),
                current: format!("{:.2}/{:.2}", current1, current2),
                raw: format!("0x{:08X}", dword), flags,
            }
        }
        _ => ParsedPdo {
            index: 0, pdo_type: "Reserved".into(),
            voltage: "-".into(), current: "-".into(),
            raw: format!("0x{:08X}", dword), flags: vec![],
        },
    }
}

pub fn parse_pdos_from_data(data: &[u8]) -> Vec<ParsedPdo> {
    let (pd, sop) = strip_k2_frame(data);
    if pd.len() < 4 { return vec![]; }

    let header = match parse_header(&pd, &sop) {
        Some(h) => h,
        None => return vec![],
    };

    // 控制消息（非扩展且无数据对象）→ 无 PDO
    if !header.extended && header.num_objects == 0 { return vec![]; }

    // Extended 消息: 数据对象在 Extended Header 之后 (偏移4)
    // 非 Extended 消息: 数据对象紧接 PD Header 之后 (偏移2)
    let data_offset = if header.extended { 4 } else { 2 };
    if data_offset > pd.len() { return vec![]; }

    // Chunked 消息 → 尝试重组
    if let Some(ref ext) = header.ext_header {
        if ext.chunked {
            // 参考项目: lt = numObjects * 4 - 2 (K2 帧尾部有 padding，需截断)
            let chunk_len = (header.num_objects as usize * 4).saturating_sub(2);
            let chunk_end = std::cmp::min(data_offset + chunk_len, pd.len());
            let chunk_payload = &pd[data_offset..chunk_end];
            // Request Chunk (ReqChunk=True) → 接收方请求发送方重传，不含数据
            if ext.request_chunk {
                return vec![];
            }
            if let Some(complete_data) = try_reassemble_chunks(
                header.message_type,
                ext.data_size,
                ext.chunk_number,
                chunk_payload,
            ) {
                // 重组完成：用完整数据解析 PDO
                return parse_pdo_list(&complete_data, header.message_type, ext.data_size, 0);
            }
            // 重组未完成：仅 chunk 0 有完整 PDO 可解析（其他 chunk 从 PDO 中间开始）
            if ext.chunk_number == 0 {
                return parse_pdo_list(chunk_payload, header.message_type, 0, 0);
            }
            return vec![];
        }
    }

    let payload = &pd[data_offset..];
    parse_pdo_list(payload, header.message_type, 0, header.num_objects)
}

/// 解析 PDO 列表（同时用于普通消息和 chunk 重组后的消息）
///
/// `data_size`: 扩展消息的总数据大小（用于 chunk 重组后计算 PDO 数），普通消息传 0
/// `num_objects`: PD header 中的对象数（普通消息用），扩展/chunk 消息可能为 0
fn parse_pdo_list(payload: &[u8], message_type: u8, data_size: u16, num_objects: u8) -> Vec<ParsedPdo> {
    let is_epr = message_type == 16 || message_type == 17;

    // PDO 数量：
    // - EPR 消息（16/17）：K2 硬件可能将 num_objects 设错，以 payload 实际长度为准
    // - chunk 重组后的 data_size 优先
    // - 普通消息优先用 header 的 num_objects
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
        if off + 4 > payload.len() { break; }
        let dword = LittleEndian::read_u32(&payload[off..off + 4]);

        // 检测无效填充数据（设备重传时用 0xFF 或 0x00 填充未使用的 PDO 槽位）
        // 模式: 全 0xFF、高 3 字节全 0xFF（如 [3F,FF,FF,FF]）、全零
        if dword == 0xFFFFFFFF || dword == 0x00000000 || (dword & 0xFFFFFF00) == 0xFFFFFF00 {
            pdos.push(ParsedPdo {
                index: (i + 1) as u8,
                pdo_type: "Invalid".into(),
                voltage: "-".into(),
                current: "-".into(),
                raw: format!("0x{:08X}", dword),
                flags: vec![],
            });
            continue;
        }

        let supply_type = (dword >> 30) & 0x3;

        let mut pdo = match supply_type {
            0 => parse_fixed_pdo(dword, is_epr),
            1 => {
                let vmax = ((dword >> 20) & 0x3FF) as f32 * 0.05;
                let vmin = ((dword >> 10) & 0x3FF) as f32 * 0.05;
                let p = (dword & 0x3FF) as f32 * 0.25;
                ParsedPdo {
                    index: 0, pdo_type: "Battery".into(),
                    voltage: format!("{:.1}-{:.1}", vmin, vmax),
                    current: format!("{:.2}W", p),
                    raw: format!("0x{:08X}", dword), flags: vec![],
                }
            }
            2 => {
                let vmax = ((dword >> 20) & 0x3FF) as f32 * 0.05;
                let vmin = ((dword >> 10) & 0x3FF) as f32 * 0.05;
                let c = (dword & 0x3FF) as f32 * 0.01;
                ParsedPdo {
                    index: 0, pdo_type: "Variable".into(),
                    voltage: format!("{:.1}-{:.1}", vmin, vmax),
                    current: format!("{:.2}", c),
                    raw: format!("0x{:08X}", dword), flags: vec![],
                }
            }
            3 => parse_apdo(dword),
            _ => ParsedPdo {
                index: 0, pdo_type: "Unknown".into(),
                voltage: "-".into(), current: "-".into(),
                raw: format!("0x{:08X}", dword), flags: vec![],
            },
        };
        pdo.index = (i + 1) as u8;
        pdos.push(pdo);
    }

    pdos
}

// === RDO 解析 ===
fn parse_rdo(dword: u32) -> String {
    let obj_pos = (dword >> 28) & 0xF;
    let give_back = (dword >> 27) & 1 != 0;
    let cap_mismatch = (dword >> 26) & 1 != 0;
    let usb_comm = (dword >> 25) & 1 != 0;
    let no_suspend = (dword >> 24) & 1 != 0;
    let unchunked = (dword >> 23) & 1 != 0;
    let epr_capable = (dword >> 22) & 1 != 0;

    let op_current = ((dword >> 10) & 0x3FF) as f32 * 0.01;
    let max_current = (dword & 0x3FF) as f32 * 0.01;

    let mut lines = vec![format!("RDO [ObjPos:{}]", obj_pos)];
    lines.push(format!("  Capability Mismatch: {}", if cap_mismatch { "Yes" } else { "No" }));
    lines.push(format!("  USB Comms Capable: {}", if usb_comm { "Yes" } else { "No" }));
    lines.push(format!("  No USB Suspend: {}", if no_suspend { "Yes" } else { "No" }));
    lines.push(format!("  Unchunked Ext Msg: {}", if unchunked { "Yes" } else { "No" }));
    lines.push(format!("  EPR Mode Capable: {}", if epr_capable { "Yes" } else { "No" }));
    lines.push(format!("  Give Back: {}", if give_back { "Yes" } else { "No" }));
    lines.push(format!("  Operating Current: {:.2}A", op_current));
    lines.push(format!("  Max Operating Current: {:.2}A", max_current));

    lines.join("\n")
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

// === PPS RDO 解析 ===
fn parse_pps_rdo(dword: u32) -> String {
    let obj_pos = (dword >> 28) & 0xF;
    let cap_mismatch = (dword >> 26) & 1 != 0;
    let usb_comm = (dword >> 25) & 1 != 0;
    let no_suspend = (dword >> 24) & 1 != 0;
    let out_voltage = ((dword >> 9) & 0xFFF) as f32 * 0.02;
    // USB PD 规范: PPS RDO Operating Current = bits[6:0], 50mA 单位
    let op_current = (dword & 0x7F) as f32 * 0.05;

    let mut lines = vec![format!("PPS RDO [ObjPos:{}]", obj_pos)];
    lines.push(format!("  Output Voltage: {:.2}V", out_voltage));
    lines.push(format!("  Operating Current: {:.2}A", op_current));
    lines.push(format!("  Capability Mismatch: {}", if cap_mismatch { "Yes" } else { "No" }));
    lines.push(format!("  USB Comms Capable: {}", if usb_comm { "Yes" } else { "No" }));
    lines.push(format!("  No USB Suspend: {}", if no_suspend { "Yes" } else { "No" }));

    lines.join("\n")
}

// === 电参数据解析 ===
pub fn parse_electrical(data: &[u8]) -> ElectricalData {
    if data.len() < 57 {
        return ElectricalData { voltage: 0.0, current: 0.0, power: 0.0, cc1: 0.0, cc2: 0.0, d_plus: 0.0, d_minus: 0.0 };
    }
    let v = LittleEndian::read_f32(&data[46..50]);
    let c = LittleEndian::read_f32(&data[50..54]).abs();
    ElectricalData {
        voltage: v, current: c, power: (v * c).abs(),
        cc1: data[55] as f32 / 10.0, cc2: data[56] as f32 / 10.0,
        d_plus: LittleEndian::read_f32(&data[30..34]),
        d_minus: LittleEndian::read_f32(&data[34..38]),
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
fn parse_epr_rdo_detail(dword: u32) -> (String, Vec<ParsedPdo>) {
    let obj_pos = ((dword >> 28) & 0xF) as u8;
    let reserved_high = (dword >> 25) & 0x7; // B27:25 (AVS=0)
    let reserved_low = (dword >> 22) & 0x3;  // B23:22 (AVS=0, Fixed B22=1)
    let avs_volt_raw = (dword >> 9) & 0x1FFF; // B21:9 (13-bit)
    let avs_volt = avs_volt_raw as f32 * 0.02;

    let is_avs = reserved_high == 0
        && reserved_low == 0
        && avs_volt >= 3.0
        && avs_volt <= 60.0;

    if is_avs {
        let op_current = (dword & 0x1FF) as f32 * 0.05; // B8:0 (9-bit, 50mA)
        let pdo = ParsedPdo {
            index: obj_pos,
            pdo_type: "EPR AVS".into(),
            voltage: format!("{:.2}", avs_volt),
            current: format!("{:.2}", op_current),
            raw: format!("0x{:08X}", dword),
            flags: vec!["Requested".into()],
        };
        let lines = vec![
            format!("EPR AVS RDO [ObjPos:{}]", obj_pos),
            format!("  Output Voltage: {:.2}V", avs_volt),
            format!("  Operating Current: {:.2}A", op_current),
        ];
        (lines.join("\n"), vec![pdo])
    } else {
        // EPR Fixed RDO — 与 SPR Fixed 布局相同
        let op_current = ((dword >> 10) & 0x3FF) as f32 * 0.01;
        let max_current = (dword & 0x3FF) as f32 * 0.01;
        let cap_mismatch = (dword >> 26) & 1 != 0;
        let usb_comm = (dword >> 25) & 1 != 0;
        let no_suspend = (dword >> 24) & 1 != 0;
        let give_back = (dword >> 27) & 1 != 0;
        let epr_mode = (dword >> 22) & 1 != 0;

        let pdo = ParsedPdo {
            index: obj_pos,
            pdo_type: "EPR Fixed".into(),
            voltage: String::new(), // 来自 Source Cap PDO，稍后补全
            current: format!("{:.2}", op_current),
            raw: format!("0x{:08X}", dword),
            flags: {
                let mut f = vec!["Requested".into()];
                if epr_mode { f.push("EPR".into()); }
                if op_current != max_current { f.push("GiveBack".into()); }
                f
            },
        };
        let mut lines = vec![format!("EPR RDO [ObjPos:{}]", obj_pos)];
        lines.push(format!("  EPR Mode: {}", if epr_mode { "Yes" } else { "No" }));
        lines.push(format!("  Capability Mismatch: {}", if cap_mismatch { "Yes" } else { "No" }));
        lines.push(format!("  USB Comms Capable: {}", if usb_comm { "Yes" } else { "No" }));
        lines.push(format!("  No USB Suspend: {}", if no_suspend { "Yes" } else { "No" }));
        lines.push(format!("  Give Back: {}", if give_back { "Yes" } else { "No" }));
        lines.push(format!("  Operating Current: {:.2}A", op_current));
        lines.push(format!("  Max Operating Current: {:.2}A", max_current));
        (lines.join("\n"), vec![pdo])
    }
}

// === 完整报文解析 ===
pub fn parse_full_packet(raw_hex: &str) -> ParsedPdPacket {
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

    // 解析 PDO (Source/Sink Capabilities/EPR)
    // 排除 Vendor_Defined (15)，其数据对象是 VDM 不是 PDO
    let pdos = if header.as_ref().map_or(false, |h| {
        h.num_objects > 0
            && (h.message_type == 1 || h.message_type == 4 || h.message_type == 16 || h.message_type == 17)
    }) {
        parse_pdos_from_data(&bytes)
    } else {
        vec![]
    };

    // 解析 VDM (Vendor_Defined 或 Vendor_Defined_Extended)
    let vdm = if header.as_ref().map_or(false, |h| h.message_type == 15 || h.message_type == 30) {
        parse_vdm(&pd)
    } else {
        None
    };

    // 解析 RDO (Request / EPR_Request) — 区分 Fixed/PPS/EPR AVS
    let is_request_msg = header.as_ref().map_or(false, |h| {
        h.num_objects > 0 && (h.message_type == 2 || h.message_type == 9)
    });
    let req_data_offset = if header.as_ref().map_or(false, |h| h.extended) { 4 } else { 2 };

    let (summary, request_pdos) = if is_request_msg && pd.len() >= req_data_offset + 4 {
        let rdo_dword = LittleEndian::read_u32(&pd[req_data_offset..req_data_offset + 4]);
        let msg_type = header.as_ref().map(|h| h.message_type).unwrap_or(0);
        if msg_type == 9 {
            // EPR_Request — 区分 EPR Fixed 和 EPR AVS
            parse_epr_rdo_detail(rdo_dword)
        } else {
            // SPR Request — 区分 Fixed 和 PPS
            let obj_pos = ((rdo_dword >> 28) & 0xF) as u8;
            // PPS RDO: bits 8:7 为保留位(必须为0)，电压在 bits 24:9
            // Fixed RDO: bits 8:7 是 Max Operating Current 的一部分
            let pps_volt_raw = (rdo_dword >> 9) & 0x7FFF;
            let pps_volt = pps_volt_raw as f32 * 0.02;
            // PPS 检测需同时满足四项（避免 Fixed RDO 被误判为 PPS）:
            // 1. b31-b30 == 01 (RDO type = PPS)
            // 2. GiveBack=0 (PPS RDO 不支持 GiveBack)
            // 3. 电压范围合理 (3.0V ~ 60.0V)
            // 4. bits[8:7] == 0 (PPS RDO 保留位必须为 0；Fixed RDO 此处是 MaxCurrent 字段)
            let rdo_type_bits = (rdo_dword >> 30) & 0x3;
            let is_pps = rdo_type_bits == 1
                && (rdo_dword >> 27) & 1 == 0
                && pps_volt >= 3.0 && pps_volt <= 60.0
                && (rdo_dword >> 7) & 0x3 == 0;
            let (text, pdo) = if is_pps {
                // PPS Operating Current: USB PD 规范 bits[6:0], 50mA 单位
                let op_current = (rdo_dword & 0x7F) as f32 * 0.05;
                let pdo = ParsedPdo {
                    index: obj_pos,
                    pdo_type: "SPR PPS".into(),
                    voltage: format!("{:.1}", pps_volt),
                    current: format!("{:.2}", op_current),
                    raw: format!("0x{:08X}", rdo_dword),
                    flags: vec!["Requested".into()],
                };
                (parse_pps_rdo(rdo_dword), vec![pdo])
            } else {
                let op_current = ((rdo_dword >> 10) & 0x3FF) as f32 * 0.01;
                let max_current = (rdo_dword & 0x3FF) as f32 * 0.01;
                let pdo = ParsedPdo {
                    index: obj_pos,
                    pdo_type: "Fixed".into(),
                    voltage: String::new(), // 电压来自 Source Cap PDO，此处留空
                    current: format!("{:.2}", op_current),
                    raw: format!("0x{:08X}", rdo_dword),
                    flags: {
                        let mut f = vec!["Requested".into()];
                        if op_current != max_current { f.push("GiveBack".into()); }
                        f
                    },
                };
                (parse_rdo(rdo_dword), vec![pdo])
            };
            (text, pdo)
        }
    } else if !pdos.is_empty() {
        (pdos.iter().map(|p| format!("[{}] {} {} {}", p.index, p.pdo_type, p.voltage, p.current)).collect::<Vec<_>>().join(", "), vec![])
    } else if let Some(ref vdm) = vdm {
        let svdm_ver = if vdm.command_type == "Structured" {
            let is_ext = header.as_ref().map_or(false, |h| h.extended);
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
    if clean.len() % 2 != 0 { return vec![]; }
    (0..clean.len())
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&clean[i..i + 2], 16).ok())
        .collect()
}
