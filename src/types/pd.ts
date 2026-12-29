/**
 * USB PD 协议类型定义
 * 包含：PDO、RDO、VDM、报文结构
 */

/** PD 消息头 */
export interface PdHeaderDetail {
  extended: boolean
  num_objects: number
  message_id: number
  power_role: string
  spec_rev: string
  data_role: string
  message_type: number
  message_type_name: string
  header_raw: string
  ext_header: ExtendedHeader | null
}

/** 扩展消息头 */
export interface ExtendedHeader {
  chunked: boolean
  data_size: number
  chunk_number: number
  request_chunk: boolean
}

/** RDO（请求数据对象）完整解码字段 */
export interface RdoDetail {
  obj_pos: number
  rdo_type: string
  op_current: number | null
  max_current: number | null
  op_power: number | null
  max_power: number | null
  output_voltage: number | null
  give_back: boolean
  cap_mismatch: boolean
  usb_comm: boolean
  no_suspend: boolean
  unchunked: boolean
  epr_capable: boolean
  raw: string
}

/** 解析后的 PDO（电源数据对象） */
export interface ParsedPdo {
  index: number
  pdo_type: string
  voltage: string
  current: string
  raw: string
  flags: string[]
  role: string
  min_voltage: number | null
  max_voltage: number | null
  max_current: number | null
  max_power: number | null
  peak_current: string | null
  pdp: number | null
  is_epr: boolean
  description: string
  rdo_detail: RdoDetail | null
}

/** 通用键值解码字段（Enter_USB / Alert / SCEDB / Manufacturer_Info / Status / PPS_Status / DP 等） */
export interface KeyValueField {
  key: string
  value: string
  hint?: string
}

/** DisplayPort Alt Mode 解码详情 */
export interface DpAltModeDetail {
  kind: string
  fields: KeyValueField[]
}

/** VDM（厂商定义消息）详情 */
export interface VdmDetail {
  svid: string
  svdm_version: string
  obj_pos: number | null
  vdm_type: string
  command: string
  command_type: string
  raw: string
  id_header: VdmIdHeader | null
  cert_stat: VdmCertStat | null
  product: VdmProduct | null
  cable_vdo: VdmCableVdo | null
  ama_vdo: VdmAmaVdo | null
  svids: string[]
  modes: string[]
  dp_detail: DpAltModeDetail | null
}

/** VDM ID Header */
export interface VdmIdHeader {
  usb_vid: string
  pid: string
  bcd_device: string
  is_product: boolean
  usb_host: boolean
  usb_device: boolean
  modal_op: string
  product_type: string
  dfp_product_type: string
}

/** VDM 认证状态 */
export interface VdmCertStat {
  xid: string
}

/** VDM 产品信息 */
export interface VdmProduct {
  hw_version: string
  fw_version: string
  cable_type: string
  latency: string
  input_current: string
}

/** Cable VDO（数据线描述对象） */
export interface VdmCableVdo {
  hw_version: string
  fw_version: string
  cable_type: string
  latency: string
  max_voltage: string
  resistance: string
  input_current: string
  length: string
  speed: string
  vdo_version: string
  connector: string
  termination: string
  epr_capable: boolean
}

/** AMA VDO（配件描述对象） */
export interface VdmAmaVdo {
  hw_version: string
  fw_version: string
  cable_type: string
  latency: string
  max_voltage: string
  input_current: string
}

/** 解析后的完整 PD 报文 */
export interface ParsedPdPacket {
  message_name: string
  sop: string
  header: PdHeaderDetail | null
  pdos: ParsedPdo[]
  vdm: VdmDetail | null
  fields: KeyValueField[]
  summary: string
  raw_hex: string
  payload_length: number
}

/** 处理后的报文（带索引和时间） */
export interface ProcessedPacket {
  index: number
  time: string
  name: string
  raw: string
  sop: string
  summary: string
  detail?: ParsedPdPacket
}

/** 报文列表项 */
export interface PacketItem {
  index: number
  time: string
  name: string
  raw: string
  sop: string
  detail?: ParsedPdPacket
}
