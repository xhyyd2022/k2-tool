<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import { useDeviceStore, useDataStore } from '@/stores'
import { Icon } from '@iconify/vue'

const deviceStore = useDeviceStore()
const dataStore = useDataStore()
const connectionTime = ref('00:00:00')
let timer: ReturnType<typeof setInterval> | null = null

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
      <span class="sb-cc" :class="deviceStore.isConnected ? (dataStore.electrical.cc1 > 0 ? 'sb-cc--on' : 'sb-cc--idle') : 'sb-cc--off'">CC1</span>
      <span class="sb-cc" :class="deviceStore.isConnected ? (dataStore.electrical.cc2 > 0 ? 'sb-cc--on' : 'sb-cc--idle') : 'sb-cc--off'">CC2</span>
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
