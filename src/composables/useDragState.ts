import { ref } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'

// 模块级共享状态 — 任意组件调用 useDragState() 都复用同一套检测
const dragging = ref(false)
let stopTimer: ReturnType<typeof setTimeout> | null = null
let initialized = false

const STOP_DELAY = 150
const DRAG_REGION_ATTR = 'data-tauri-drag-region'

/** 判断鼠标事件目标是否位于拖动区域内（含子元素） */
function inDragRegion(target: EventTarget | null): boolean {
  let el = target as HTMLElement | null
  while (el && el !== document.documentElement) {
    if (el instanceof HTMLElement && el.hasAttribute(DRAG_REGION_ATTR)) return true
    el = el.parentElement
  }
  return false
}

/**
 * 窗口拖动检测（共享单例）
 *
 * 检测策略（针对 JS 方式 data-tauri-drag-region 的可靠时序）：
 *  - mousedown 落在拖动区域 → 立即置 true。该事件在渲染器先于
 *    Tauri drag.js 的 start_dragging 触发，故拖动一开始就能感知。
 *  - onMoved → 置 true + 150ms 消抖。模态拖动期间窗口移动事件
 *    可能延迟到拖动结束后统一到达，用于保活与确认拖动结束。
 *  - mouseup → 150ms 后清除（点击/双击场景）。
 *
 * 拖动期间暂停 JS 数据管线（图表重绘 / HID 轮询 / IPC 刷新）。
 * Rust 端始终在采集并缓存所有数据（electrical/packets/pdos...），
 * 拖动结束后一次拉取即可补齐，不会丢数据。
 */
export function useDragState() {
  if (!initialized) {
    initialized = true
    const win = getCurrentWindow()

    // 捕获阶段先于 drag.js（document 冒泡）执行
    document.addEventListener(
      'mousedown',
      (e) => {
        if (e.button === 0 && inDragRegion(e.target)) {
          dragging.value = true
          if (stopTimer) clearTimeout(stopTimer)
        }
      },
      true,
    )

    document.addEventListener(
      'mouseup',
      () => {
        if (stopTimer) clearTimeout(stopTimer)
        stopTimer = setTimeout(() => {
          dragging.value = false
        }, STOP_DELAY)
      },
      true,
    )

    win
      .onMoved(() => {
        dragging.value = true
        if (stopTimer) clearTimeout(stopTimer)
        stopTimer = setTimeout(() => {
          dragging.value = false
        }, STOP_DELAY)
      })
      .catch(() => {})
  }
  return { dragging }
}
