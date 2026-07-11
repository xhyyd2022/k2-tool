/**
 * 应用设置类型定义
 */

export type ThemeMode = 'light' | 'dark'
export type ExportFormat = 'csv'
export type RecordingMode = 'auto' | 'manual'

/** 应用设置 */
export interface AppSettings {
  exportFormat: ExportFormat
  theme: ThemeMode
  currentThreshold: number
  startThreshold: number
  delayPause: number
  exportPath: string
  showDevTools: boolean
  debugMode: boolean
  recordingMode: RecordingMode
}
