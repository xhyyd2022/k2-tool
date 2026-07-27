<script setup lang="ts">
import { onMounted, onUnmounted, watch } from 'vue'
import TitleBar from '@/components/layout/TitleBar.vue'
import Sidebar from '@/components/layout/Sidebar.vue'
import StatusBar from '@/components/layout/StatusBar.vue'
import DeviceDialog from '@/components/common/DeviceDialog.vue'
import ToastContainer from '@/components/common/ToastContainer.vue'
import { useSettingsStore } from '@/stores'
import { useHid } from '@/composables/useHid'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { invoke } from '@tauri-apps/api/core'

const settingsStore = useSettingsStore()
const win = getCurrentWindow()
const { startAutoConnect } = useHid()

function applyTheme(theme: 'light' | 'dark') {
  const root = document.documentElement
  const doApply = () => {
    root.setAttribute('data-theme', theme)
    root.style.colorScheme = theme
    win.setTheme(theme === 'dark' ? 'dark' : 'light').catch(() => {})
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

onMounted(() => {
  applyTheme(settingsStore.theme)
  // 启动自动连接检测
  startAutoConnect()
  document.addEventListener('keydown', handleKeyDown)
})

onUnmounted(() => {
  document.removeEventListener('keydown', handleKeyDown)
})

watch(() => settingsStore.theme, (theme) => {
  applyTheme(theme)
})

// 持久化设置到 localStorage
settingsStore.$subscribe((_mutation, state) => {
  localStorage.setItem('k2-settings', JSON.stringify(state))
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
