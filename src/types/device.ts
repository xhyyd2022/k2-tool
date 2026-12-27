/**
 * 设备相关类型定义
 */

/** USB 设备信息 */
export interface DeviceInfo {
  vendor_id: number
  product_id: number
  product_name: string
  manufacturer: string
  serial_number?: string
  path?: string
  connected: boolean
}

/** 实时电气数据（电压/电流/功率/CC/D+/D-） */
export interface ElectricalData {
  voltage: number
  current: number
  power: number
  cc1: number
  cc2: number
  d_plus: number
  d_minus: number
}
