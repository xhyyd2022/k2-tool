<script setup lang="ts">
import { Icon } from '@iconify/vue'
import { invoke } from '@tauri-apps/api/core'
import { useDataStore, useDeviceStore, useSettingsStore } from '@/stores'

const dataStore = useDataStore()
const deviceStore = useDeviceStore()
const settingsStore = useSettingsStore()

function logEvent(eventType: string, payload: Record<string, unknown> = {}) {
  if (!settingsStore.autoSaveDb || dataStore.activeSessionId === null) return
  void invoke('db_record_event', {
    eventType,
    payloadJson: JSON.stringify(payload),
  }).catch(() => {})
}

function setRecordingMode(mode: 'manual' | 'auto') {
  if (settingsStore.recordingMode === mode) return
  settingsStore.recordingMode = mode
  if (settingsStore.autoSaveDb && dataStore.activeSessionId !== null) {
    void invoke('db_set_recording_mode', { recordingMode: mode }).catch(() => {})
    logEvent('mode_changed', { recording_mode: mode })
  }
}

/** 切换录制状态（根据模式选择不同逻辑） */
function toggleRecording() {
  if (!deviceStore.isConnected) return
  if (settingsStore.recordingMode === 'auto') {
    if (dataStore.userPaused) {
      dataStore.resumeRecording()
      logEvent('recording_resume', { mode: 'auto' })
    } else {
      dataStore.stopRecording()
      logEvent('recording_pause', { mode: 'auto' })
    }
  } else {
    if (dataStore.isRecording) {
      dataStore.stopRecording()
      logEvent('recording_pause', { mode: 'manual' })
    } else {
      dataStore.startRecording()
      logEvent('recording_resume', { mode: 'manual' })
    }
  }
}
</script>

<template>
  <div class="info-box record-box">
    <div class="record-row">
      <button
        class="record-btn"
        :class="{ 'record-btn--active': dataStore.isRecording, 'record-btn--paused': dataStore.userPaused }"
        :disabled="!deviceStore.isConnected"
        @click="toggleRecording"
      >
        <Icon :icon="dataStore.isRecording ? 'mdi:pause' : 'mdi:play'" class="record-btn-icon" />
        {{ dataStore.isRecording ? '暂停' : '开始' }}
      </button>
      <span class="record-status" v-if="deviceStore.isConnected && (dataStore.isRecording || dataStore.pauseCountdown > 0 || dataStore.userPaused)">
        <span class="record-dot" :class="{ 'record-dot--on': dataStore.isRecording, 'record-dot--countdown': dataStore.pauseCountdown > 0 }"></span>
        {{ dataStore.pauseCountdown > 0 ? `${dataStore.pauseCountdown}s 后暂停` : (dataStore.isRecording ? '录制中' : '已暂停') }}
      </span>
    </div>
    <div class="record-db-row" v-if="settingsStore.autoSaveDb">
      <Icon icon="mdi:database-check-outline" class="db-icon" :class="{ 'db-icon--on': dataStore.activeSessionId !== null }" />
      <span class="db-text">
        {{ dataStore.activeSessionId !== null ? `SQLite 会话 #${dataStore.activeSessionId}` : 'SQLite 自动记录已开启' }}
      </span>
    </div>
    <div class="record-mode-row">
      <span class="record-mode-label">模式</span>
      <div class="record-mode-toggle">
        <button class="mode-opt" :class="{ 'mode-opt--active': settingsStore.recordingMode === 'manual' }" @click="setRecordingMode('manual')">手动</button>
        <button class="mode-opt" :class="{ 'mode-opt--active': settingsStore.recordingMode === 'auto' }" @click="setRecordingMode('auto')">自动</button>
      </div>
    </div>
    <div v-if="settingsStore.recordingMode === 'auto'" class="record-opts-grid">
      <div class="record-opt-row">
        <span class="record-opt-label">暂停</span>
        <div class="record-opt-input">
          <input type="number" v-model.number="settingsStore.currentThreshold" min="0" max="5" step="0.01" class="opt-number" />
          <span class="opt-unit">A</span>
        </div>
      </div>
      <div class="record-opt-row">
        <span class="record-opt-label">恢复</span>
        <div class="record-opt-input">
          <input type="number" v-model.number="settingsStore.startThreshold" min="0" max="5" step="0.01" class="opt-number" />
          <span class="opt-unit">A</span>
        </div>
      </div>
      <div class="record-opt-row record-opt-row--full">
        <span class="record-opt-label">暂停延迟</span>
        <div class="record-opt-input">
          <input type="number" v-model.number="settingsStore.delayPause" min="0" max="60" step="1" class="opt-number" />
          <span class="opt-unit">秒</span>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.info-box { background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg); padding: 9px 12px; box-shadow: var(--shadow-card); }
.record-box { display: flex; flex-direction: column; gap: 7px; }
.record-row { display: flex; align-items: center; gap: var(--sp-2); }
.record-btn {
  flex: 1; display: flex; align-items: center; justify-content: center; gap: 5px;
  height: 28px; border-radius: var(--r-md); border: 1px solid var(--hairline-strong);
  background: var(--canvas-soft); color: var(--body); font-size: 12px; font-weight: 600;
  cursor: pointer; transition: all 0.15s;
}
.record-btn:hover { border-color: var(--primary); color: var(--primary); background: var(--primary-soft); }
.record-btn:disabled { opacity: 0.45; cursor: default; border-color: var(--hairline); color: var(--muted); background: var(--canvas-soft); }
.record-btn--active { border-color: var(--semantic-error); color: var(--semantic-error); background: var(--semantic-error-soft); }
.record-btn--paused { border-color: var(--semantic-warning); color: var(--semantic-warning); background: var(--semantic-warning-soft); }
.record-btn-icon { font-size: 15px; }

.record-status { display: flex; align-items: center; gap: 5px; font-size: 10px; color: var(--muted); white-space: nowrap; }
.record-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--muted-soft); }
.record-dot--on { background: var(--semantic-error); animation: pulse 1s infinite; }
.record-dot--countdown { background: var(--semantic-warning); animation: pulse 0.5s infinite; }
@keyframes pulse { 0%,100% { opacity: 1; } 50% { opacity: 0.3; } }

.record-db-row { display: flex; align-items: center; gap: 5px; font-size: 10px; color: var(--muted); }
.db-icon { font-size: 13px; color: var(--muted-soft); flex-shrink: 0; }
.db-icon--on { color: var(--semantic-success); }
.db-text { font-family: var(--font-mono); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.record-mode-row { display: flex; align-items: center; justify-content: space-between; }
.record-mode-label { font-size: 11px; color: var(--muted); }
.record-mode-toggle { display: flex; }
.mode-opt {
  font-size: 11px; padding: 2px 10px; border: 1px solid var(--hairline);
  background: var(--surface-card); color: var(--muted); cursor: pointer; transition: all 0.1s;
}
.mode-opt:first-child { border-radius: var(--r-xs) 0 0 var(--r-xs); }
.mode-opt:last-child { border-radius: 0 var(--r-xs) var(--r-xs) 0; }
.mode-opt + .mode-opt { border-left: none; }
.mode-opt--active { background: var(--primary); border-color: var(--primary); color: var(--on-primary); }

.record-opts-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
.record-opt-row { display: flex; align-items: center; justify-content: space-between; gap: 4px; }
.record-opt-row--full { grid-column: 1 / -1; }
.record-opt-label { font-size: 10px; color: var(--muted); white-space: nowrap; }
.record-opt-input { display: flex; align-items: center; gap: 3px; }
.opt-number {
  width: 50px; height: 22px; font-size: 11px; font-family: var(--font-mono);
  text-align: right; padding: 0 5px;
  background: var(--canvas-soft); border: 1px solid var(--hairline);
  border-radius: var(--r-xs); color: var(--ink); outline: none;
  -moz-appearance: textfield;
}
.opt-number::-webkit-outer-spin-button,
.opt-number::-webkit-inner-spin-button { -webkit-appearance: none; margin: 0; }
.opt-number:focus { border-color: var(--primary); }
.opt-unit { font-size: 10px; color: var(--muted); }
</style>
