/**
 * SQLite 数据记录与可追溯历史类型定义
 */

export interface DbInfo {
  path: string
  size_bytes: number
  session_count: number
  sample_count: number
  packet_count: number
  event_count: number
  active_session_id: number | null
  active_session_uid: string | null
  schema_version: string
}

export interface SessionSummary {
  id: number
  session_uid: string
  title: string
  device_name: string
  device_vid: number | null
  device_pid: number | null
  device_serial: string
  started_at: string
  started_at_ms: number
  ended_at: string | null
  ended_at_ms: number | null
  status: string
  recording_mode: string
  app_version: string
  spec_rev: string
  active_pdo: string
  cable_json: string | null
  source_json: string | null
  pdos_json: string | null
  sample_count: number
  packet_count: number
  max_voltage: number
  max_current: number
  max_power: number
  avg_power: number
  energy_wh: number
  notes: string
}

export interface ElectricalSampleInput {
  voltage: number
  current: number
  power: number
  raw_voltage?: number | null
  raw_current?: number | null
  raw_power?: number | null
  cc1: number
  cc2: number
  d_plus: number
  d_minus: number
  active_pdo?: string | null
  recording_state?: string | null
}

export interface ElectricalSampleRow {
  id: number
  session_id: number
  seq: number
  recorded_at_ms: number
  elapsed_ms: number
  voltage: number
  current: number
  power: number
  raw_voltage: number | null
  raw_current: number | null
  raw_power: number | null
  cc1: number
  cc2: number
  d_plus: number
  d_minus: number
  active_pdo: string
  recording_state: string
}

export interface PdPacketRow {
  id: number
  session_id: number
  packet_index: number
  recorded_at_ms: number
  rel_time: string
  name: string
  sop: string
  power_role: string
  data_role: string
  spec_rev: string
  summary: string
  raw_hex: string
  detail_json: string | null
}

export interface SessionEventRow {
  id: number
  session_id: number
  recorded_at_ms: number
  event_type: string
  payload_json: string
}
