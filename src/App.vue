<script setup lang="ts">
import { onMounted, onUnmounted, watch } from 'vue'
import TitleBar from '@/components/layout/TitleBar.vue'
import Sidebar from '@/components/layout/Sidebar.vue'
import StatusBar from '@/components/layout/StatusBar.vue'
import DeviceDialog from '@/components/common/DeviceDialog.vue'
import ToastContainer from '@/components/common/ToastContainer.vue'
import { useSettingsStore, useDataStore } from '@/stores'
import { useHid } from '@/composables/useHid'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { invoke, isTauri } from '@tauri-apps/api/core'

const settingsStore = useSettingsStore()
const dataStore = useDataStore()
const inTauri = isTauri()
const win = inTauri ? getCurrentWindow() : null
const { hydrateFromBackend, startAutoConnect } = useHid()

const SESSION_SNAPSHOT_KEY = 'k2-view-snapshot'

function saveSessionSnapshot() {
  try {
    sessionStorage.setItem(SESSION_SNAPSHOT_KEY, JSON.stringify({
      chartVoltage: dataStore.chartVoltage,
      chartCurrent: dataStore.chartCurrent,
      chartPower: dataStore.chartPower,
      chartLabels: dataStore.chartLabels,
      pdos: dataStore.pdos,
      activePdo: dataStore.activePdo,
      activePdoIndex: dataStore.activePdoIndex,
      handshakeMode: dataStore.handshakeMode,
      specRev: dataStore.specRev,
      cableInfo: dataStore.cableInfo,
      sourceInfo: dataStore.sourceInfo,
      packets: dataStore.packets.length <= 500 ? dataStore.packets : [],
    }))
  } catch { /* ignore quota errors */ }
}

function restoreSessionSnapshot(skipChart: boolean) {
  try {
    const raw = sessionStorage.getItem(SESSION_SNAPSHOT_KEY)
    if (!raw) return
    const snap = JSON.parse(raw)
    if (!skipChart && Array.isArray(snap.chartVoltage) && snap.chartVoltage.length > 0 && dataStore.chartVoltage.length === 0) {
      dataStore.chartVoltage = snap.chartVoltage
      dataStore.chartCurrent = snap.chartCurrent ?? []
      dataStore.chartPower = snap.chartPower ?? []
      dataStore.chartLabels = snap.chartLabels ?? []
    }
    if (Array.isArray(snap.pdos) && snap.pdos.length > 0 && dataStore.pdos.length === 0) {
      dataStore.setPdos(snap.pdos)
    }
    if (snap.activePdo && snap.activePdo !== '--' && dataStore.activePdo === '--') {
      dataStore.setActivePdo(snap.activePdo)
      dataStore.setHandshake(snap.handshakeMode || snap.activePdo)
      dataStore.setActivePdoIndex(snap.activePdoIndex ?? null)
    }
    if (snap.specRev && snap.specRev !== '--' && dataStore.specRev === '--') {
      dataStore.setSpecRev(snap.specRev)
    }
    if (snap.cableInfo && dataStore.cableInfo.vid === '--' && snap.cableInfo.vid !== '--') {
      dataStore.setCableInfo(snap.cableInfo)
    }
    if (snap.sourceInfo && dataStore.sourceInfo.vid === '--' && snap.sourceInfo.vid !== '--') {
      dataStore.setSourceInfo(snap.sourceInfo)
    }
    if (Array.isArray(snap.packets) && snap.packets.length > 0 && dataStore.packets.length === 0) {
      dataStore.setPackets(snap.packets)
    }
  } catch { /* ignore parse errors */ }
}

function applyTheme(theme: 'light' | 'dark') {
  const root = document.documentElement
  const doApply = () => {
    root.setAttribute('data-theme', theme)
    root.style.colorScheme = theme
    win?.setTheme(theme === 'dark' ? 'dark' : 'light').catch(() => {})
  }
  if (document.startViewTransition) {
    document.startViewTransition(() => doApply())
  } else {
    doApply()
  }
}

// DevTools 快捷键：仅 debug 模式下可用
function handleKeyDown(e: KeyboardEvent) {
  if ((e.key === 'F12' || (e.ctrlKey && e.shiftKey && e.key === 'I')) && settingsStore.debugMode) {
    e.preventDefault()
    invoke('open_devtools', { debugEnabled: true })
  }
}

let settingsReady = false
let saveTimer: ReturnType<typeof setTimeout> | null = null

onMounted(async () => {
  await settingsStore.loadFromFile()
  settingsReady = true
  applyTheme(settingsStore.theme)
  window.addEventListener('beforeunload', saveSessionSnapshot)
  document.addEventListener('keydown', handleKeyDown)
  if (inTauri) {
    const restoredChart = await hydrateFromBackend()
    restoreSessionSnapshot(restoredChart)
    startAutoConnect()
  } else {
    restoreSessionSnapshot(false)
  }
})

onUnmounted(() => {
  if (saveTimer) clearTimeout(saveTimer)
  window.removeEventListener('beforeunload', saveSessionSnapshot)
  document.removeEventListener('keydown', handleKeyDown)
})

watch(() => settingsStore.theme, (theme) => {
  applyTheme(theme)
})

// 变更后防抖写入程序根目录 k2-settings.toml
settingsStore.$subscribe(() => {
  if (!settingsReady) return
  if (saveTimer) clearTimeout(saveTimer)
  saveTimer = setTimeout(() => {
    void settingsStore.saveToFile()
  }, 120)
})
</script>

<template>
  <div class="app" :data-theme="settingsStore.theme">
    <TitleBar />
    <div class="app-body">
      <Sidebar />
      <main class="app-main">
        <router-view />
      </main>
    </div>
    <StatusBar />
    <DeviceDialog />
    <ToastContainer />
  </div>
</template>

<style scoped>
.app {
  display: flex;
  flex-direction: column;
  height: 100vh;
  width: 100vw;
  background: var(--canvas);
  color: var(--ink);
}

.app-body {
  display: flex;
  flex: 1;
  overflow: hidden;
}

.app-main {
  flex: 1;
  overflow: auto;
  padding: var(--sp-3);
}

@media (max-width: 768px) {
  .app-body .sidebar { display: none; }
}
</style>
