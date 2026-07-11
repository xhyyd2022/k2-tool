<script setup lang="ts">
import { Icon } from '@iconify/vue'
import { useDataStore, useDeviceStore, useSettingsStore } from '@/stores'

const dataStore = useDataStore()
const deviceStore = useDeviceStore()
const settingsStore = useSettingsStore()

/** 切换录制状态（根据模式选择不同逻辑） */
function toggleRecording() {
  if (!deviceStore.isConnected) return
  if (settingsStore.recordingMode === 'auto') {
    if (dataStore.userPaused) { dataStore.resumeRecording() }
    else { dataStore.stopRecording() }
  } else {
    if (dataStore.isRecording) { dataStore.stopRecording() }
    else { dataStore.startRecording() }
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
    <div class="record-mode-row">
      <span class="record-mode-label">模式</span>
      <div class="record-mode-toggle">
        <button class="mode-opt" :class="{ 'mode-opt--active': settingsStore.recordingMode === 'manual' }" @click="settingsStore.recordingMode = 'manual'">手动</button>
        <button class="mode-opt" :class="{ 'mode-opt--active': settingsStore.recordingMode === 'auto' }" @click="settingsStore.recordingMode = 'auto'">自动</button>
      </div>
    </div>
    <template v-if="settingsStore.recordingMode === 'auto'">
      <div class="record-opt-row">
        <span class="record-opt-label">低于暂停</span>
        <div class="record-opt-input">
          <input type="number" v-model.number="settingsStore.currentThreshold" min="0" max="5" step="0.01" class="opt-number" />
          <span class="opt-unit">A</span>
        </div>
      </div>
      <div class="record-opt-row">
        <span class="record-opt-label">高于恢复</span>
        <div class="record-opt-input">
          <input type="number" v-model.number="settingsStore.startThreshold" min="0" max="5" step="0.01" class="opt-number" />
          <span class="opt-unit">A</span>
        </div>
      </div>
      <div class="record-opt-row">
        <span class="record-opt-label">暂停延迟</span>
        <div class="record-opt-input">
          <input type="number" v-model.number="settingsStore.delayPause" min="0" max="60" step="1" class="opt-number" />
          <span class="opt-unit">秒</span>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
.info-box { background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg); padding: var(--sp-3); }
.record-box { display: flex; flex-direction: column; gap: var(--sp-2); }
.record-row { display: flex; align-items: center; gap: var(--sp-2); }
.record-btn {
  flex: 1; display: flex; align-items: center; justify-content: center; gap: 6px;
  height: 30px; border-radius: var(--r-md); border: 1px solid var(--hairline);
  background: var(--surface-card); color: var(--muted); font-size: 12px; font-weight: 600;
  cursor: pointer; transition: all 0.15s;
}
.record-btn:hover { border-color: var(--primary); color: var(--primary); }
.record-btn:disabled { opacity: 0.4; cursor: default; border-color: var(--hairline); color: var(--muted); }
.record-btn--active { border-color: var(--semantic-error); color: var(--semantic-error); background: color-mix(in srgb, var(--semantic-error) 6%, transparent); }
.record-btn--active:hover { background: color-mix(in srgb, var(--semantic-error) 12%, transparent); }
.record-btn--paused { border-color: var(--semantic-warning); color: var(--semantic-warning); }
.record-btn-icon { font-size: 16px; }

.record-status { display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--muted-soft); white-space: nowrap; }
.record-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--muted-soft); }
.record-dot--on { background: var(--semantic-error); animation: pulse 1s infinite; }
.record-dot--countdown { background: var(--semantic-warning); animation: pulse 0.5s infinite; }
@keyframes pulse { 0%,100% { opacity: 1; } 50% { opacity: 0.3; } }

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

.record-opt-row { display: flex; align-items: center; justify-content: space-between; }
.record-opt-label { font-size: 11px; color: var(--muted); }
.record-opt-input { display: flex; align-items: center; gap: 3px; }
.opt-number {
  width: 56px; height: 24px; font-size: 11px; font-family: var(--font-mono);
  text-align: right; padding: 0 6px;
  background: var(--surface-card); border: 1px solid var(--hairline);
  border-radius: var(--r-xs); color: var(--ink); outline: none;
  -moz-appearance: textfield;
}
.opt-number::-webkit-outer-spin-button,
.opt-number::-webkit-inner-spin-button { -webkit-appearance: none; margin: 0; }
.opt-number:focus { border-color: var(--primary); }
.opt-unit { font-size: 10px; color: var(--muted-soft); }
</style>
