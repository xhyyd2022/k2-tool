import { defineStore } from 'pinia'
import { invoke, isTauri } from '@tauri-apps/api/core'
import type { AppSettings } from '@/types'

/** 设置默认值 */
const SETTINGS_DEFAULTS: AppSettings = {
  exportFormat: 'csv',
  theme: 'light',
  currentThreshold: 0.08,
  startThreshold: 0.08,
  delayPause: 5,
  exportPath: '',
  debugMode: false,
  recordingMode: 'auto',
  autoSaveDb: true,
}

/**
 * 应用设置存储
 * 所有设置持久化在程序根目录下的 k2-settings.toml
 */
export const useSettingsStore = defineStore('settings', {
  state: (): AppSettings => ({ ...SETTINGS_DEFAULTS }),
  actions: {
    /** 从程序根目录 k2-settings.toml 加载设置 */
    async loadFromFile() {
      if (!isTauri()) return
      try {
        const loaded = await invoke<AppSettings>('settings_load')
        Object.assign(this, { ...SETTINGS_DEFAULTS, ...loaded })
      } catch (e) {
        console.error('Failed to load k2-settings.toml', e)
      }
    },
    /** 写入程序根目录 k2-settings.toml */
    async saveToFile() {
      if (!isTauri()) return
      try {
        await invoke('settings_save', {
          settings: {
            exportFormat: this.exportFormat,
            theme: this.theme,
            currentThreshold: this.currentThreshold,
            startThreshold: this.startThreshold,
            delayPause: this.delayPause,
            exportPath: this.exportPath,
            debugMode: this.debugMode,
            recordingMode: this.recordingMode,
            autoSaveDb: this.autoSaveDb,
          },
        })
      } catch (e) {
        console.error('Failed to save k2-settings.toml', e)
      }
    },
    /** 恢复所有设置为默认值 */
    resetToDefaults() {
      Object.assign(this, { ...SETTINGS_DEFAULTS })
    },
  },
})
