<script setup lang="ts">
import { useSettingsStore } from '@/stores'
import { useExport } from '@/composables/useExport'
import { useToast } from '@/composables/useToast'
import { Icon } from '@iconify/vue'
import { invoke } from '@tauri-apps/api/core'

const settingsStore = useSettingsStore()
const { chooseExportPath } = useExport()
const toast = useToast()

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
          <button class="btn-opt" :class="{ 'btn-opt--active': settingsStore.theme === 'light' }" @click="settingsStore.theme = 'light'">亮色</button>
          <button class="btn-opt" :class="{ 'btn-opt--active': settingsStore.theme === 'dark' }" @click="settingsStore.theme = 'dark'">暗色</button>
        </div>
      </div>

      <div class="setting-divider"></div>
      <div class="box-title">导出</div>

      <div class="setting-row">
        <span class="setting-key">默认路径</span>
        <button class="path-btn" @click="chooseExportPath">
          <Icon icon="mdi:folder-outline" class="path-icon" />
          <span class="path-text">{{ settingsStore.exportPath || '选择目录...' }}</span>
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
      <div class="setting-hint">显示调试工具</div>

      <template v-if="settingsStore.debugMode">
        <div class="setting-row">
          <span class="setting-key">开发者工具</span>
          <button class="devtools-btn" @click="openDevTools">
            <Icon icon="mdi:tools" />
            打开 DevTools
          </button>
        </div>
        <div class="setting-hint">打开 Chromium DevTools</div>
      </template>

      <div class="setting-divider"></div>

      <div class="setting-row">
        <span class="setting-key">恢复默认设置</span>
        <button class="reset-btn" @click="resetToDefaults">
          <Icon icon="mdi:restart" />
          恢复默认
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.settings-view { max-width: 420px; width: 100%; }

.settings-card {
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-lg);
  padding: var(--sp-5);
  display: flex;
  flex-direction: column;
  gap: var(--sp-4);
}

.box-title {
  font-size: 11px; font-weight: 600; color: var(--muted);
  letter-spacing: 0.5px; text-transform: uppercase;
}

.setting-row { display: flex; justify-content: space-between; align-items: center; }
.setting-key { font-size: 13px; color: var(--body); }

.setting-hint { font-size: 11px; color: var(--muted-soft); margin-top: -4px; }
.setting-divider { height: 1px; background: var(--hairline-soft); margin: var(--sp-1) 0; }

.btn-group { display: flex; }
.btn-opt {
  font-size: 12px; padding: 4px 14px;
  border: 1px solid var(--hairline); background: var(--surface-card);
  color: var(--muted); cursor: pointer; transition: all 0.1s;
}
.btn-opt:first-child { border-radius: var(--r-xs) 0 0 var(--r-xs); }
.btn-opt:last-child { border-radius: 0 var(--r-xs) var(--r-xs) 0; }
.btn-opt + .btn-opt { border-left: none; }
.btn-opt:hover, .btn-opt:focus-visible { color: var(--ink); background: var(--surface-strong); border-color: var(--hairline-strong); }
.btn-opt--active { background: var(--primary); border-color: var(--primary); color: var(--on-primary); }

.path-btn {
  display: flex; align-items: center; gap: 6px;
  padding: 4px 10px; border-radius: var(--r-sm);
  border: 1px solid var(--hairline); background: var(--surface-card);
  color: var(--body); cursor: pointer; transition: all 0.1s; max-width: 200px;
}
.path-btn:hover, .path-btn:focus-visible { border-color: var(--hairline-strong); background: var(--surface-strong); color: var(--ink); }
.path-icon { font-size: 14px; flex-shrink: 0; }
.path-text { font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; text-align: left; }
.path-arrow { font-size: 14px; color: var(--muted-soft); flex-shrink: 0; }

.toggle {
  width: 40px; height: 22px; border-radius: var(--r-pill);
  background: var(--hairline-strong); border: none;
  position: relative; cursor: pointer; transition: background 0.2s;
}
.toggle--on { background: var(--primary); }
.toggle-knob {
  position: absolute; top: 2px; left: 2px;
  width: 18px; height: 18px; border-radius: 50%;
  background: var(--on-primary); transition: transform 0.2s;
}
.toggle--on .toggle-knob { transform: translateX(18px); }

.devtools-btn {
  display: flex; align-items: center; gap: 6px;
  font-size: 12px; padding: 4px 12px;
  border: 1px solid var(--hairline); border-radius: var(--r-sm);
  background: var(--surface-card); color: var(--body);
  cursor: pointer; transition: all 0.1s;
}
.devtools-btn:hover, .devtools-btn:focus-visible { border-color: var(--hairline-strong); background: var(--surface-strong); color: var(--ink); }

.reset-btn {
  display: flex; align-items: center; gap: 6px;
  font-size: 12px; padding: 4px 12px;
  border: 1px solid var(--hairline); border-radius: var(--r-sm);
  background: var(--surface-card); color: var(--body);
  cursor: pointer; transition: all 0.1s;
}
.reset-btn:hover, .reset-btn:focus-visible {
  border-color: var(--semantic-error); background: var(--semantic-error);
  color: #fff;
}
</style>
