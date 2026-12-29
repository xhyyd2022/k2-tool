/**
 * 数据线和充电头信息类型定义
 */

/** 数据线信息（从 Cable VDO 解析） */
export interface CableInfo {
  vid: string
  pid: string
  hw_version: string
  fw_version: string
  cable_type: string
  latency: string
  max_voltage: string
  resistance: string
  input_current: string
  speed: string
  power: string
  length: string
}

/** 充电头信息（从 SOP Discover Identity / SCEDB / Manufacturer_Info 解析） */
export interface SourceInfo {
  vid: string
  pid: string
  bcd_device?: string
  hw_version: string
  fw_version: string
  product_type: string
  speed: string
  power: string
  manufacturer?: string
}
