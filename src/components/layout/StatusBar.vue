<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue'
import { useDeviceStore, useDataStore } from '@/stores'
import { Icon } from '@iconify/vue'

/** USB Type-C 完整建立连接判定阈值（基于实测 K2 读数与 PD 规范） */
const VBUS_VALID_V = 3.0 // 过滤单边插入或残压（实测单边悬空 VBUS ≤ 0.64V）
const CC_MIN_V = 0.2     // 过滤 ADC 零点抖动
const CC_MAX_V = 2.3     // 过滤未接负载的 Rp 开路电压（实测 2.8~3.2V）
const CC_DEBOUNCE_MS = 250

const deviceStore = useDeviceStore()
const dataStore = useDataStore()
const connectionTime = ref('00:00:00')
const activeCc = ref<'none' | 'cc1' | 'cc2'>('none')
let timer: ReturnType<typeof setInterval> | null = null
let ccTimer: ReturnType<typeof setTimeout> | null = null
let pendingCc: 'none' | 'cc1' | 'cc2' | null = null

function clearCcTimer() {
  if (ccTimer) {
    clearTimeout(ccTimer)
    ccTimer = null
  }
  pendingCc = null
}

function getCcCandidate(voltage: number, cc1: number, cc2: number): 'none' | 'cc1' | 'cc2' {
  if (voltage < VBUS_VALID_V) return 'none'
  const c1Valid = cc1 >= CC_MIN_V && cc1 <= CC_MAX_V
  const c2Valid = cc2 >= CC_MIN_V && cc2 <= CC_MAX_V
  if (c1Valid && !c2Valid) return 'cc1'
  if (c2Valid && !c1Valid) return 'cc2'
  // 双通道同时处于有效区多为热插拔瞬态：保留当前已稳定通道，避免同时点亮或闪烁
  if (c1Valid && c2Valid) return activeCc.value
  return 'none'
}

watch(
  [
    () => deviceStore.isConnected,
    () => dataStore.electrical.voltage,
    () => dataStore.electrical.cc1,
    () => dataStore.electrical.cc2,
  ],
  ([connected, voltage, cc1, cc2]) => {
    if (!connected) {
      clearCcTimer()
      activeCc.value = 'none'
      return
    }
    const candidate = getCcCandidate(voltage, cc1, cc2)
    if (candidate === activeCc.value) {
      clearCcTimer()
      return
    }
    if (candidate === pendingCc) return
    clearCcTimer()
    pendingCc = candidate
    ccTimer = setTimeout(() => {
      activeCc.value = candidate
      ccTimer = null
      pendingCc = null
    }, CC_DEBOUNCE_MS)
  },
  { immediate: true }
)

function formatDuration(ms: number) {
  const totalSeconds = Math.max(0, Math.floor(ms / 1000))
  const hours = Math.floor(totalSeconds / 3600)
  const minutes = Math.floor((totalSeconds % 3600) / 60)
  const seconds = totalSeconds % 60
  return `${String(hours).padStart(2, '0')}:${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`
}

function updateConnectionTime() {
  if (!deviceStore.isConnected || !deviceStore.connectedAt) {
    connectionTime.value = '00:00:00'
    return
  }
  connectionTime.value = formatDuration(Date.now() - deviceStore.connectedAt)
}

onMounted(() => {
  updateConnectionTime()
  timer = setInterval(updateConnectionTime, 1000)
})

onUnmounted(() => {
  if (timer) clearInterval(timer)
  clearCcTimer()
})
</script>

<template>
  <footer class="statusbar">
    <div
      class="sb-status"
      :class="{
        'sb-status--on': deviceStore.isConnected,
        'sb-status--connecting': deviceStore.isConnecting,
      }"
    >
      <Icon icon="mdi:usb-port" class="sb-status-icon" />
      <span>{{ deviceStore.isConnecting ? '连接中…' : (deviceStore.isConnected ? '已连接' : '未连接') }}</span>
    </div>

    <div class="sb-cc-group">
      <span class="sb-cc" :class="deviceStore.isConnected ? (activeCc === 'cc1' ? 'sb-cc--on' : 'sb-cc--idle') : 'sb-cc--off'">CC1</span>
      <span class="sb-cc" :class="deviceStore.isConnected ? (activeCc === 'cc2' ? 'sb-cc--on' : 'sb-cc--idle') : 'sb-cc--off'">CC2</span>
    </div>

    <span class="sb-sep"></span>
    <span class="sb-time">{{ connectionTime }}</span>

  </footer>
</template>

<style scoped>
.statusbar {
  display: flex;
  align-items: center;
  height: var(--statusbar-h);
  background: var(--surface-card);
  border-top: 1px solid var(--hairline);
  padding: 0 var(--sp-3);
  gap: var(--sp-3);
  flex-shrink: 0;
}

.sb-status {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-width: 88px;
  height: 22px;
  padding: 0 10px;
  border-radius: var(--r-pill);
  border: 1px solid var(--hairline-strong);
  background: var(--canvas-soft);
  color: var(--muted);
  font-size: 11px;
  font-weight: 600;
  white-space: nowrap;
  user-select: none;
}
.sb-status--connecting {
  border-color: var(--semantic-warning);
  color: var(--semantic-warning);
  background: var(--semantic-warning-soft);
}
.sb-status--on {
  border-color: color-mix(in srgb, var(--semantic-success) 45%, transparent);
  color: var(--semantic-success);
  background: var(--semantic-success-soft);
}
.sb-status-icon {
  font-size: 14px;
  flex-shrink: 0;
}

.sb-cc-group {
  display: flex;
  gap: 4px;
}
.sb-cc {
  font-size: 10px;
  font-weight: 700;
  padding: 1px 6px;
  border-radius: var(--r-xs);
  background: var(--canvas-soft);
  color: var(--muted-soft);
  border: 1px solid var(--hairline);
  letter-spacing: 0.3px;
  transition: all 0.2s;
}
.sb-cc--on {
  background: var(--semantic-success-soft);
  color: var(--semantic-success);
  border-color: color-mix(in srgb, var(--semantic-success) 40%, transparent);
}
.sb-cc--idle {
  background: var(--canvas-soft);
  color: var(--body);
  border-color: var(--hairline-strong);
}
.sb-cc--off {
  background: var(--canvas-soft);
  color: var(--muted-soft);
  border-color: var(--hairline);
}

.sb-sep {
  width: 1px;
  height: 14px;
  background: var(--hairline);
  flex-shrink: 0;
}
.sb-time {
  font-size: 12px;
  font-family: var(--font-mono);
  font-variant-numeric: tabular-nums;
  color: var(--muted);
  white-space: nowrap;
}

</style>
