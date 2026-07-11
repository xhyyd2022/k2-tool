import { defineStore } from 'pinia'
import type { AppSettings } from '@/types'

/** 设置默认值 */
const SETTINGS_DEFAULTS: AppSettings = {
  exportFormat: 'csv',
  theme: 'light',
  currentThreshold: 0.08,
  startThreshold: 0.08,
  delayPause: 5,
  exportPath: '',
  showDevTools: false,
  debugMode: false,
  recordingMode: 'auto',
}

const SETTINGS_KEY = 'k2-settings'

/** 从 localStorage 加载设置，合并默认值 */
function loadSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY)
    if (raw) {
      const saved = JSON.parse(raw)
      return { ...SETTINGS_DEFAULTS, ...saved }
    }
  } catch { /* ignore parse errors */ }
  return { ...SETTINGS_DEFAULTS }
}

/**
 * 应用设置存储
 * 负责：主题、录制模式、导出配置、调试选项
 * 自动持久化到 localStorage
 */
export const useSettingsStore = defineStore('settings', {
  state: (): AppSettings => loadSettings(),
  actions: {
    /** 恢复所有设置为默认值 */
    resetToDefaults() {
      Object.assign(this, { ...SETTINGS_DEFAULTS })
    },
  },
})
