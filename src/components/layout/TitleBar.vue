<script setup lang="ts">
import { Icon } from '@iconify/vue'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'

const win = isTauri() ? getCurrentWindow() : null

function doMinimize() { win?.minimize().catch(() => {}) }
function doMaximize() { win?.toggleMaximize().catch(() => {}) }
function doClose() { win?.close().catch(() => {}) }
</script>

<template>
  <header class="titlebar">
    <!-- 拖动区域：使用 WebView2 原生 app-region: drag（仅 Windows）。
         不要使用 data-tauri-drag-region —— 它通过模拟点击窗口标题栏来拖动，
         会导致每次拖动都发生窗口/WebView 焦点切换与 mouseup 丢失，
         进而引发偶发卡顿（Tauri #10767 / PR #9860）。
         app-region 由 WebView2 原生接管命中测试，无 JS 参与、无焦点抖动。
         双击最大化/还原由系统原生处理。 -->
    <div class="titlebar-drag">
      <Icon icon="mdi:flash-outline" class="brand-icon" />
      <span class="brand-name">WITRN K2</span>
    </div>
    <!-- 按钮区域：必须显式 no-drag，否则会被当作标题栏从而无法点击 -->
    <div class="titlebar-controls">
      <button class="win-btn" @click="doMinimize" title="最小化">
        <svg width="12" height="12" viewBox="0 0 12 12">
          <line x1="2" y1="6" x2="10" y2="6" stroke="currentColor" stroke-width="1.2"/>
        </svg>
      </button>
      <button class="win-btn" @click="doMaximize" title="最大化">
        <svg width="12" height="12" viewBox="0 0 12 12">
          <rect x="2" y="2" width="8" height="8" fill="none" stroke="currentColor" stroke-width="1.2"/>
        </svg>
      </button>
      <button class="win-btn win-btn--x" @click="doClose" title="关闭">
        <svg width="12" height="12" viewBox="0 0 12 12">
          <line x1="2" y1="2" x2="10" y2="10" stroke="currentColor" stroke-width="1.2"/>
          <line x1="10" y1="2" x2="2" y2="10" stroke="currentColor" stroke-width="1.2"/>
        </svg>
      </button>
    </div>
  </header>
</template>

<style scoped>
.titlebar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: var(--titlebar-h);
  background: var(--surface-card);
  border-bottom: 1px solid var(--hairline);
  flex-shrink: 0;
  user-select: none;
}

/* 拖动区域 — WebView2 原生 app-region（无 JS、无焦点抖动） */
.titlebar-drag {
  display: flex;
  align-items: center;
  gap: 6px;
  padding-left: 12px;
  flex: 1;
  height: 100%;
  cursor: default;
  app-region: drag;
  -webkit-app-region: drag;
}

.brand-icon {
  font-size: 15px;
  color: var(--primary);
}

.brand-name {
  font-size: 12px;
  font-weight: 600;
  color: var(--ink);
  letter-spacing: 0.3px;
}

/* 按钮区域 — no-drag，保证按钮可点击 */
.titlebar-controls {
  display: flex;
  height: 100%;
  app-region: no-drag;
  -webkit-app-region: no-drag;
}

.win-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 100%;
  color: var(--muted);
  background: none;
  border: none;
  cursor: pointer;
  transition: background 0.1s, color 0.1s;
  app-region: no-drag;
  -webkit-app-region: no-drag;
}

.win-btn:hover {
  background: var(--surface-hover);
  color: var(--ink);
}

.win-btn--x:hover {
  background: var(--semantic-error);
  color: #fff;
}
[data-theme='dark'] .win-btn--x:hover {
  background: #dc2626;
  color: #fff;
}
</style>
