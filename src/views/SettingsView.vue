<script setup lang="ts">
import { ref, inject, onMounted } from 'vue'
import { useSettingsStore } from '@/stores'
import { useExport } from '@/composables/useExport'
import { useToast } from '@/composables/useToast'
import { THEME_SWITCH_KEY, type ThemeMode } from '@/utils/themeTransition'
import { Icon } from '@iconify/vue'
import { invoke } from '@tauri-apps/api/core'
import { save } from '@tauri-apps/plugin-dialog'
import type { DbInfo } from '@/types'

const settingsStore = useSettingsStore()
const switchTheme = inject(THEME_SWITCH_KEY, (next: ThemeMode) => {
  settingsStore.theme = next
})
const { chooseExportPath } = useExport()
const toast = useToast()
const dbInfo = ref<DbInfo | null>(null)
const settingsPath = ref('')

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`
}

async function loadDbInfo() {
  try {
    dbInfo.value = await invoke<DbInfo>('db_get_info')
  } catch { /* ignore */ }
  try {
    settingsPath.value = await invoke<string>('settings_get_path')
  } catch { /* ignore */ }
}

async function openDbFolder() {
  try {
    await invoke('db_open_folder')
  } catch (e) {
    toast.error(`打开目录失败：${String(e)}`)
  }
}

async function backupDb() {
  const ts = new Date().toISOString().replace(/[:.]/g, '-').slice(0, 19)
  const path = await save({
    defaultPath: `k2-records-backup-${ts}.db`,
    filters: [{ name: '记录备份文件', extensions: ['db'] }],
  })
  if (!path) return
  try {
    await invoke('db_backup', { path })
    toast.success('备份成功')
  } catch (e) {
    toast.error(`备份失败：${String(e)}`)
  }
}

onMounted(() => { void loadDbInfo() })

async function openDevTools() {
  if (!settingsStore.debugMode) return
  try {
    await invoke('open_devtools', { debugEnabled: settingsStore.debugMode })
  } catch (error) {
    console.error('Failed to open DevTools', error)
  }
}

function resetToDefaults() {
  settingsStore.resetToDefaults()
  toast.success('已恢复默认设置')
}

</script>

<template>
  <div class="settings-view">
    <div class="settings-card">
      <div class="box-title">显示</div>

      <div class="setting-row">
        <span class="setting-key">主题</span>
        <div class="btn-group">
          <button class="btn-opt" :class="{ 'btn-opt--active': settingsStore.theme === 'light' }" @click="switchTheme('light', $event)">亮色</button>
          <button class="btn-opt" :class="{ 'btn-opt--active': settingsStore.theme === 'dark' }" @click="switchTheme('dark', $event)">暗色</button>
        </div>
      </div>

      <div class="setting-divider"></div>
      <div class="box-title">数据记录</div>

      <div class="setting-row">
        <span class="setting-key">自动记录</span>
        <button class="toggle" :class="{ 'toggle--on': settingsStore.autoSaveDb }" @click="settingsStore.autoSaveDb = !settingsStore.autoSaveDb">
          <span class="toggle-knob"></span>
        </button>
      </div>
      <div class="setting-hint">
        自动保存电参、PD 报文与设备信息到本地
      </div>

      <div class="setting-row" v-if="dbInfo">
        <span class="setting-key">记录统计</span>
        <span class="db-meta mono">{{ dbInfo.session_count }} 条记录 · {{ formatBytes(dbInfo.size_bytes) }}</span>
      </div>
      <div class="setting-hint mono db-path" v-if="dbInfo" :title="dbInfo.path">{{ dbInfo.path }}</div>

      <div class="setting-row">
        <button class="devtools-btn" @click="openDbFolder">
          <Icon icon="mdi:folder-outline" /> 打开目录
        </button>
        <button class="devtools-btn" @click="backupDb">
          <Icon icon="mdi:database-export-outline" /> 备份记录
        </button>
      </div>

      <div class="setting-divider"></div>
      <div class="box-title">导出</div>

      <div class="setting-row">
        <span class="setting-key">默认路径</span>
        <button class="path-btn" @click="chooseExportPath">
          <Icon icon="mdi:folder-outline" class="path-icon" />
          <span class="path-text">{{ settingsStore.exportPath || '选择目录…' }}</span>
          <Icon icon="mdi:chevron-right" class="path-arrow" />
        </button>
      </div>

      <div class="setting-divider"></div>
      <div class="box-title">调试</div>

      <div class="setting-row">
        <span class="setting-key">调试模式</span>
        <button class="toggle" :class="{ 'toggle--on': settingsStore.debugMode }" @click="settingsStore.debugMode = !settingsStore.debugMode">
          <span class="toggle-knob"></span>
        </button>
      </div>
      <div class="setting-hint">启用开发者调试工具</div>

      <Transition name="setting-reveal">
        <div v-if="settingsStore.debugMode" class="setting-sub">
          <div class="setting-row">
            <span class="setting-key">开发者工具</span>
            <button class="devtools-btn" @click="openDevTools">
              <Icon icon="mdi:tools" />
              打开 DevTools
            </button>
          </div>
          <div class="setting-hint">打开浏览器内核开发者工具</div>
        </div>
      </Transition>

      <div class="setting-divider"></div>

      <div class="setting-row">
        <span class="setting-key">恢复默认设置</span>
        <button class="reset-btn" @click="resetToDefaults">
          <Icon icon="mdi:restart" />
          恢复默认
        </button>
      </div>
      <div class="setting-hint mono db-path" v-if="settingsPath" :title="settingsPath">配置文件：{{ settingsPath }}</div>
    </div>
  </div>
</template>

<style scoped>
.settings-view { max-width: 560px; width: 100%; margin: 0 auto; padding-top: var(--sp-2); }

.settings-card {
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-lg);
  padding: var(--sp-5);
  display: flex;
  flex-direction: column;
  gap: var(--sp-3);
  box-shadow: var(--shadow-card);
  transition: border-color 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.settings-card:hover {
  border-color: var(--hairline-strong);
  box-shadow: var(--shadow-hover);
}

.box-title {
  font-size: 11px; font-weight: 600; color: var(--muted);
  letter-spacing: 0.45px;
}

.setting-row { display: flex; justify-content: space-between; align-items: center; gap: var(--sp-3); }
.setting-sub { display: flex; flex-direction: column; gap: var(--sp-3); }
.setting-reveal-enter-active,
.setting-reveal-leave-active {
  transition: opacity 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.setting-reveal-enter-from,
.setting-reveal-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}
.setting-key { font-size: 13px; color: var(--ink); font-weight: 500; }

.setting-hint { font-size: 11px; color: var(--muted); margin-top: -4px; line-height: 1.5; }
.db-meta { font-size: 11px; color: var(--body); }
.db-path {
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  background: var(--canvas-soft); border: 1px solid var(--hairline-soft);
  border-radius: var(--r-xs); padding: 4px 8px;
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.db-path:hover { border-color: var(--hairline); }
.setting-divider { height: 1px; background: var(--hairline-soft); margin: var(--sp-1) 0; }

.btn-group {
  display: flex;
  background: var(--canvas-soft);
  border: 1px solid var(--hairline);
  border-radius: var(--r-sm);
  padding: 2px;
  gap: 1px;
}
.btn-opt {
  font-size: 12px; font-weight: 500; padding: 3px 13px;
  border: none; border-radius: calc(var(--r-sm) - 2px);
  background: transparent; color: var(--muted); cursor: pointer;
  transition: background 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.btn-opt:hover:not(.btn-opt--active), .btn-opt:focus-visible:not(.btn-opt--active) { color: var(--ink); background: var(--surface-hover); }
.btn-opt:active { transform: scale(0.965); }
.btn-opt--active { background: var(--primary); color: var(--on-primary); font-weight: 600; box-shadow: 0 1px 2px rgba(0, 0, 0, 0.08); }

.path-btn {
  display: flex; align-items: center; gap: 6px;
  padding: 4px 10px; border-radius: var(--r-sm);
  border: 1px solid var(--hairline); background: var(--surface-card);
  color: var(--body); cursor: pointer; max-width: 200px;
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.path-btn:hover, .path-btn:focus-visible { border-color: var(--hairline-strong); background: var(--surface-hover); color: var(--ink); }
.path-btn:active { transform: scale(0.975); }
.path-btn:hover .path-arrow { transform: translateX(2px); color: var(--ink); }
.path-icon { font-size: 14px; flex-shrink: 0; }
.path-text { font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; text-align: left; }
.path-arrow { font-size: 14px; color: var(--muted-soft); flex-shrink: 0; transition: transform 0.15s cubic-bezier(0.22, 1, 0.36, 1), color 0.15s ease; }

.toggle {
  width: 40px; height: 22px; border-radius: var(--r-pill);
  background: var(--hairline-strong); border: none;
  position: relative; cursor: pointer;
  transition: background 0.18s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.toggle:active { transform: scale(0.95); }
.toggle--on { background: var(--primary); }
.toggle-knob {
  position: absolute; top: 2px; left: 2px;
  width: 18px; height: 18px; border-radius: 50%;
  background: var(--on-primary);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.18);
  transition: transform 0.18s cubic-bezier(0.22, 1, 0.36, 1);
}
.toggle--on .toggle-knob { transform: translateX(18px); }

.devtools-btn {
  display: flex; align-items: center; gap: 6px;
  font-size: 12px; font-weight: 500; padding: 4px 12px;
  border: 1px solid var(--hairline); border-radius: var(--r-sm);
  background: var(--surface-card); color: var(--body);
  cursor: pointer;
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.devtools-btn:hover, .devtools-btn:focus-visible { border-color: var(--hairline-strong); background: var(--surface-hover); color: var(--ink); }
.devtools-btn:active { transform: scale(0.975); }

.reset-btn {
  display: flex; align-items: center; gap: 6px;
  font-size: 12px; font-weight: 500; padding: 4px 12px;
  border: 1px solid var(--hairline); border-radius: var(--r-sm);
  background: var(--surface-card); color: var(--body);
  cursor: pointer;
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.reset-btn:hover, .reset-btn:focus-visible {
  border-color: var(--semantic-error); background: var(--semantic-error-soft);
  color: var(--semantic-error);
}
.reset-btn:active { transform: scale(0.975); }
</style>
