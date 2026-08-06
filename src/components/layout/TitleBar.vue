<script setup lang="ts">
import { Icon } from '@iconify/vue'
import { getCurrentWindow } from '@tauri-apps/api/window'

const win = getCurrentWindow()

function doMinimize() { win.minimize().catch(() => {}) }
function doMaximize() { win.toggleMaximize().catch(() => {}) }
function doClose() { win.close().catch(() => {}) }
</script>

<template>
  <header class="titlebar">
    <!-- 拖动区域：Tauri 文档标准 data-tauri-drag-region="deep"
         mousedown → start_dragging → tao 发送 WM_NCLBUTTONDOWN(HTCAPTION)
         → 与原生标题栏完全相同的系统模态拖动（最平滑）
         双击最大化/还原由 Tauri 处理。
         不使用 app-region CSS，避免与 WebView2 原生机制双触发 -->
    <div class="titlebar-drag" data-tauri-drag-region="deep">
      <Icon icon="mdi:flash-outline" class="brand-icon" />
      <span class="brand-name">WITRN K2</span>
    </div>
    <!-- 按钮区域：BUTTON 是可交互元素，Tauri drag.js 自动拦截拖动，可正常点击 -->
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

/* 拖动区域 — 纯 JS 方式（data-tauri-drag-region），
   不用 app-region CSS，避免与 WebView2 原生拖动双触发 */
.titlebar-drag {
  display: flex;
  align-items: center;
  gap: 6px;
  padding-left: 12px;
  flex: 1;
  height: 100%;
  cursor: default;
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

/* 按钮区域 */
.titlebar-controls {
  display: flex;
  height: 100%;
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
  color: #fff;
}
</style>
