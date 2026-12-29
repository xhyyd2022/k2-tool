<script setup lang="ts">
import { computed } from 'vue'
import { Icon } from '@iconify/vue'
import { invoke } from '@tauri-apps/api/core'
import { useDataStore, useDeviceStore, useSettingsStore } from '@/stores'
import { useSessionActions } from '@/composables/useSessionActions'

const dataStore = useDataStore()
const deviceStore = useDeviceStore()
const settingsStore = useSettingsStore()
const { endAndArchive } = useSessionActions()

function logEvent(eventType: string, payload: Record<string, unknown> = {}) {
  if (!settingsStore.autoSaveDb || dataStore.activeSessionId === null) return
  void invoke('db_record_event', {
    eventType,
    payloadJson: JSON.stringify(payload),
  }).catch(() => {})
}

type NumericSettingKey = 'currentThreshold' | 'startThreshold' | 'delayPause'

function sanitizeThreshold(raw: string, min: number, max: number, integer = false): number {
  const num = Number(raw)
  if (raw.trim() === '' || !Number.isFinite(num)) return 0
  const clamped = Math.min(max, Math.max(min, num))
  return integer ? Math.round(clamped) : clamped
}

function onThresholdInput(key: NumericSettingKey, e: Event, min: number, max: number, integer = false) {
  const el = e.target as HTMLInputElement
  const raw = el.value.trim()
  if (raw === '') return
  const num = Number(raw)
  if (!Number.isFinite(num)) return
  if (num >= min && num <= max) {
    settingsStore[key] = integer ? Math.round(num) : num
  }
}

function onThresholdCommit(key: NumericSettingKey, e: Event, min: number, max: number, integer = false) {
  const el = e.target as HTMLInputElement
  const next = sanitizeThreshold(el.value, min, max, integer)
  settingsStore[key] = next
  el.value = String(next)
}

function setRecordingMode(mode: 'manual' | 'auto') {
  if (settingsStore.recordingMode === mode) return
  const wasRecording = dataStore.isRecording
  settingsStore.recordingMode = mode
  if (wasRecording) {
    if (mode === 'manual') {
      dataStore.manualRecording = true
    } else {
      dataStore.manualRecording = false
      dataStore.resumeRecording()
      dataStore.ensureChartClock()
    }
  } else if (mode === 'auto' && deviceStore.isConnected && dataStore.recordingStatus === 'idle' && dataStore.userStopped) {
    dataStore.resumeRecording()
  }
  if (settingsStore.autoSaveDb && dataStore.activeSessionId !== null) {
    void invoke('db_set_recording_mode', { recordingMode: mode }).catch(() => {})
    logEvent('mode_changed', { recording_mode: mode })
  }
}

/** 确保当前存在活动记录会话（清除归档后再次开始时自动新建会话） */
async function ensureSession() {
  if (!deviceStore.isConnected || !settingsStore.autoSaveDb || dataStore.activeSessionId !== null) return
  try {
    const [id, uid] = await invoke<[number, string]>('db_start_session', {
      recordingMode: settingsStore.recordingMode,
    })
    dataStore.setActiveSession(id, uid)
  } catch { /* ignore */ }
}

/** 是否处于等待电流触发的待录状态（自动模式已启动但尚未到达阈值） */
const isAutoWaiting = computed(() =>
  deviceStore.isConnected
  && settingsStore.recordingMode === 'auto'
  && dataStore.recordingStatus === 'idle'
  && !dataStore.userStopped
)

/** 状态文案与样式 */
const statusText = computed(() => {
  if (!deviceStore.isConnected) return '未连接'
  if (dataStore.recordingStatus === 'countdown') return `${dataStore.pauseCountdown}s 后暂停`
  if (dataStore.recordingStatus === 'recording') return '录制中'
  if (dataStore.recordingStatus === 'paused') return '已暂停'
  if (isAutoWaiting.value) return '等待负载'
  return '待机'
})

/** 左主控按钮是否处于活跃（录制中 / 倒计时）状态 */
const isActiveLike = computed(() =>
  dataStore.recordingStatus === 'recording'
  || dataStore.recordingStatus === 'countdown'
)

/** 是否存在可结束的会话 */
const canEnd = computed(() =>
  deviceStore.isConnected && (isActiveLike.value || dataStore.recordingStatus === 'paused')
)

/** 主控按钮点击：待机/等待电流→开始，录制中/倒计时→暂停，已暂停→继续 */
async function handlePrimaryAction() {
  if (!deviceStore.isConnected) return

  if (dataStore.recordingStatus === 'idle') {
    // 从待机开启新一轮记录：先清空旧曲线确保时间轴从 00:00 重新开始
    if (dataStore.chartVoltage.length > 0) {
      dataStore.resetChart()
    }
    if (settingsStore.recordingMode === 'manual') {
      await ensureSession()
      dataStore.startRecording()
    } else {
      dataStore.resumeRecording()
    }
    logEvent('recording_start', { mode: settingsStore.recordingMode })
    return
  }

  if (isActiveLike.value) {
    dataStore.pauseRecording()
    logEvent('recording_pause', { mode: settingsStore.recordingMode })
    return
  }

  // 已暂停 → 继续当前记录
  if (settingsStore.recordingMode === 'manual') {
    await ensureSession()
    dataStore.startRecording()
  } else {
    dataStore.resumeRecording()
  }
  logEvent('recording_resume', { mode: settingsStore.recordingMode })
}

/** 结束按钮点击：归档当前记录并回到待机中 */
async function handleEndAction() {
  if (!canEnd.value) return
  logEvent('recording_end', { mode: settingsStore.recordingMode })
  await endAndArchive('manual_end')
}
</script>

<template>
  <div class="info-box record-box">
    <div class="record-row">
      <button
        class="record-btn"
        :class="{
          'record-btn--active': isActiveLike,
          'record-btn--paused': dataStore.recordingStatus === 'paused',
        }"
        :disabled="!deviceStore.isConnected"
        @click="handlePrimaryAction"
      >
        <Icon :icon="isActiveLike ? 'mdi:pause' : 'mdi:play'" class="record-btn-icon" />
        {{ isActiveLike ? '暂停' : (dataStore.recordingStatus === 'paused' ? '继续' : '开始') }}
      </button>
      <button
        class="record-btn record-btn--end"
        :disabled="!canEnd"
        @click="handleEndAction"
      >
        <Icon icon="mdi:stop" class="record-btn-icon" />
        结束
      </button>
    </div>
    <div class="record-mode-row">
      <span class="record-status">
        <span
          class="record-dot"
          :class="{
            'record-dot--on': dataStore.recordingStatus === 'recording',
            'record-dot--paused': dataStore.recordingStatus === 'paused' || dataStore.recordingStatus === 'countdown',
          }"
        ></span>
        {{ statusText }}
      </span>
      <div class="record-mode-group">
        <span class="record-mode-label">模式</span>
        <div class="record-mode-toggle">
          <button class="mode-opt" :class="{ 'mode-opt--active': settingsStore.recordingMode === 'manual' }" @click="setRecordingMode('manual')">手动</button>
          <button class="mode-opt" :class="{ 'mode-opt--active': settingsStore.recordingMode === 'auto' }" @click="setRecordingMode('auto')">自动</button>
        </div>
      </div>
    </div>
    <Transition name="opts-fade">
      <div v-if="settingsStore.recordingMode === 'auto'" class="record-opts-grid">
        <div class="record-opt-row">
          <span class="record-opt-label">暂停阈值</span>
          <div class="record-opt-input">
            <input
              type="number"
              :value="settingsStore.currentThreshold"
              min="0"
              max="5"
              step="0.01"
              class="opt-number"
              @input="onThresholdInput('currentThreshold', $event, 0, 5)"
              @change="onThresholdCommit('currentThreshold', $event, 0, 5)"
              @blur="onThresholdCommit('currentThreshold', $event, 0, 5)"
            />
            <span class="opt-unit">A</span>
          </div>
        </div>
        <div class="record-opt-row">
          <span class="record-opt-label">恢复阈值</span>
          <div class="record-opt-input">
            <input
              type="number"
              :value="settingsStore.startThreshold"
              min="0"
              max="5"
              step="0.01"
              class="opt-number"
              @input="onThresholdInput('startThreshold', $event, 0, 5)"
              @change="onThresholdCommit('startThreshold', $event, 0, 5)"
              @blur="onThresholdCommit('startThreshold', $event, 0, 5)"
            />
            <span class="opt-unit">A</span>
          </div>
        </div>
        <div class="record-opt-row record-opt-row--full">
          <span class="record-opt-label">暂停延迟</span>
          <div class="record-opt-input">
            <input
              type="number"
              :value="settingsStore.delayPause"
              min="0"
              max="60"
              step="1"
              class="opt-number"
              @input="onThresholdInput('delayPause', $event, 0, 60, true)"
              @change="onThresholdCommit('delayPause', $event, 0, 60, true)"
              @blur="onThresholdCommit('delayPause', $event, 0, 60, true)"
            />
            <span class="opt-unit">秒</span>
          </div>
        </div>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.info-box {
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-lg);
  padding: 9px 12px;
  box-shadow: var(--shadow-card);
  transition: border-color 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.info-box:hover {
  border-color: var(--hairline-strong);
  box-shadow: var(--shadow-hover);
}
.record-box { display: flex; flex-direction: column; gap: 7px; }
.record-row { display: flex; align-items: center; gap: var(--sp-2); }
.record-btn {
  flex: 1; display: flex; align-items: center; justify-content: center; gap: 5px;
  height: 28px; border-radius: var(--r-md); border: 1px solid var(--hairline-strong);
  background: var(--canvas-soft); color: var(--body); font-size: 12px; font-weight: 600;
  cursor: pointer;
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              opacity 0.15s ease;
}
.record-btn:hover:not(:disabled) { border-color: var(--primary); color: var(--primary); background: var(--primary-soft); }
.record-btn:active:not(:disabled) { transform: scale(0.975); }
.record-btn:disabled { opacity: 0.45; cursor: default; border-color: var(--hairline); color: var(--muted); background: var(--canvas-soft); }
.record-btn--active { border-color: var(--semantic-warning); color: var(--semantic-warning); background: var(--semantic-warning-soft); }
.record-btn--active:hover:not(:disabled) { border-color: var(--semantic-warning); color: var(--semantic-warning); background: color-mix(in srgb, var(--semantic-warning) 18%, transparent); }
.record-btn--paused { border-color: var(--primary); color: var(--primary); background: var(--primary-soft); }
.record-btn--paused:hover:not(:disabled) { border-color: var(--primary-active); color: var(--primary-active); background: color-mix(in srgb, var(--primary) 12%, transparent); }
.record-btn--end:hover:not(:disabled) { border-color: var(--semantic-error); color: var(--semantic-error); background: var(--semantic-error-soft); }
.record-btn-icon { font-size: 15px; }

.record-status { display: flex; align-items: center; gap: 5px; font-size: 10px; font-weight: 500; color: var(--muted); white-space: nowrap; }
.record-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--muted-soft); flex-shrink: 0; transition: background 0.16s ease, box-shadow 0.16s ease; }
.record-dot--on { background: var(--semantic-error); box-shadow: 0 0 0 2px var(--semantic-error-soft); animation: pulse 1.2s ease-in-out infinite; }
.record-dot--paused { background: var(--semantic-warning); box-shadow: 0 0 0 2px var(--semantic-warning-soft); }
@keyframes pulse { 0%,100% { opacity: 1; } 50% { opacity: 0.35; } }

.record-mode-row { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
.record-mode-group { display: flex; align-items: center; gap: 6px; }
.record-mode-label { font-size: 11px; color: var(--muted); }
.record-mode-toggle {
  display: flex;
  background: var(--canvas-soft);
  border: 1px solid var(--hairline);
  border-radius: var(--r-sm);
  padding: 2px;
  gap: 1px;
}
.mode-opt {
  font-size: 11px; font-weight: 500; padding: 2px 9px;
  border: none; border-radius: calc(var(--r-sm) - 2px);
  background: transparent; color: var(--muted); cursor: pointer;
  transition: background 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.mode-opt:hover:not(.mode-opt--active) { color: var(--ink); background: var(--surface-hover); }
.mode-opt:active { transform: scale(0.96); }
.mode-opt--active { background: var(--primary); color: var(--on-primary); font-weight: 600; box-shadow: 0 1px 2px rgba(0, 0, 0, 0.08); }

.record-opts-grid {
  display: grid; grid-template-columns: 1fr 1fr; gap: 6px;
  padding-top: 7px; border-top: 1px solid var(--hairline-soft);
}
.opts-fade-enter-active,
.opts-fade-leave-active {
  transition: opacity 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.opts-fade-enter-from,
.opts-fade-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}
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
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.opt-number::-webkit-outer-spin-button,
.opt-number::-webkit-inner-spin-button { -webkit-appearance: none; margin: 0; }
.opt-number:hover { border-color: var(--hairline-strong); }
.opt-number:focus { border-color: var(--primary); background: var(--surface-card); }
.opt-unit { font-size: 10px; color: var(--muted); }
</style>
