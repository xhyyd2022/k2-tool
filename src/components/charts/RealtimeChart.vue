<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from 'vue'
import * as echarts from 'echarts'
import { useDataStore, useSettingsStore } from '@/stores'

const wrapRef = ref<HTMLDivElement>()
const chartRef = ref<HTMLDivElement>()
let chart: echarts.ECharts | null = null
let updateTimer: ReturnType<typeof setInterval> | null = null
let resizeObserver: ResizeObserver | null = null
let stopLegendWatch: (() => void) | null = null
let stopThemeWatch: (() => void) | null = null
const dataStore = useDataStore()
const settingsStore = useSettingsStore()

// 脏检查：同时追踪数据长度与 chartEpoch（避免回放/导入等长数据时漏刷或残留旧选区）
let lastDataLen = -1
let lastEpoch = -1

// dataZoom 状态（绝对索引锁：用户在缩放查看历史区间时，新数据流入不让选区漂移）
const zoomStart = ref(0)
const zoomEnd = ref(100)
const zoomStartIdx = ref<number | null>(null)
const zoomEndIdx = ref<number | null>(null)
const isZoomLocked = computed(() =>
  zoomStart.value > 0.1 || zoomEnd.value < 99.9 || (zoomStartIdx.value !== null && zoomEndIdx.value !== null)
)

// 右键拖动 X 轴范围选区（左键拖动平移 + 滚轮缩放，右键拖动直选起点~终点，零按钮冲突）
const selStartIdx = ref<number | null>(null)
const selEndIdx = ref<number | null>(null)
const isDraggingSel = ref(false)
let dragAnchorX = 0
let dragStartIdx: number | null = null
const hasSelection = computed(() => selStartIdx.value !== null && selEndIdx.value !== null)

// 选区覆盖层像素位置（随 dataZoom / resize / 数据变更实时重算）
const overlayStyle = ref<{ left: number; width: number; top: number; height: number } | null>(null)

function syncOverlay() {
  if (!chart || selStartIdx.value === null || selEndIdx.value === null) {
    overlayStyle.value = null
    return
  }
  const len = dataStore.chartVoltage.length
  if (len === 0) {
    overlayStyle.value = null
    return
  }
  const s = Math.max(0, Math.min(len - 1, Math.min(selStartIdx.value, selEndIdx.value)))
  const e = Math.max(s, Math.min(len - 1, Math.max(selStartIdx.value, selEndIdx.value)))
  const model = (chart as any).getModel?.()
  const gridRect = model?.getComponent('grid', 0)?.coordinateSystem?.getRect?.()
  if (!gridRect) {
    overlayStyle.value = null
    return
  }
  const p1 = chart.convertToPixel({ seriesIndex: 0 }, [s, 0])
  const p2 = chart.convertToPixel({ seriesIndex: 0 }, [e, 0])
  if (!Array.isArray(p1) || !Array.isArray(p2) || !isFinite(p1[0]) || !isFinite(p2[0])) {
    overlayStyle.value = null
    return
  }
  const rawLeft = Math.min(p1[0], p2[0])
  const rawRight = Math.max(p1[0], p2[0])
  const left = Math.max(gridRect.x, rawLeft)
  const right = Math.min(gridRect.x + gridRect.width, rawRight)
  if (right <= left) {
    overlayStyle.value = null
    return
  }
  overlayStyle.value = {
    left,
    width: right - left,
    top: gridRect.y,
    height: gridRect.height,
  }
}

/** 根据鼠标 X 像素位置换算数据索引（夹紧到 [0, len - 1]） */
function pixelToIndex(clientX: number): number | null {
  if (!chart || !chartRef.value) return null
  const len = dataStore.chartVoltage.length
  if (len === 0) return null
  const rect = chartRef.value.getBoundingClientRect()
  const localX = clientX - rect.left
  const model = (chart as any).getModel?.()
  const gridRect = model?.getComponent('grid', 0)?.coordinateSystem?.getRect?.()
  if (!gridRect) return null
  const clampedX = Math.max(gridRect.x, Math.min(gridRect.x + gridRect.width, localX))
  const coord = chart.convertFromPixel({ seriesIndex: 0 }, [clampedX, gridRect.y])
  if (!Array.isArray(coord) || !isFinite(coord[0])) return null
  return Math.max(0, Math.min(len - 1, Math.round(coord[0])))
}

function onContextMenu(e: MouseEvent) {
  e.preventDefault()
}

/** Ctrl + 滚轮缩放图表范围（阻止 WebView2 默认网页缩放，以鼠标所在时间点为中心缩放） */
function onWheel(e: WheelEvent) {
  if (e.ctrlKey) {
    e.preventDefault()
    e.stopPropagation()
  }
  if (!e.ctrlKey || !chart) return
  const len = dataStore.chartVoltage.length
  if (len <= 1) return

  const curStart = zoomStartIdx.value !== null ? zoomStartIdx.value : 0
  const curEnd = zoomEndIdx.value !== null ? zoomEndIdx.value : len - 1
  const span = Math.max(1, curEnd - curStart)
  const factor = e.deltaY < 0 ? 0.78 : 1.28
  const nextSpan = Math.max(2, Math.min(len - 1, Math.round(span * factor)))

  if (nextSpan >= len - 1) {
    zoomStart.value = 0
    zoomEnd.value = 100
    zoomStartIdx.value = null
    zoomEndIdx.value = null
    chart.dispatchAction({ type: 'dataZoom', start: 0, end: 100 })
    syncOverlay()
    return
  }

  const anchor = pixelToIndex(e.clientX) ?? Math.round((curStart + curEnd) / 2)
  const ratio = span > 0 ? Math.max(0, Math.min(1, (anchor - curStart) / span)) : 0.5
  let nextStart = Math.round(anchor - nextSpan * ratio)
  let nextEnd = nextStart + nextSpan
  if (nextStart < 0) {
    nextStart = 0
    nextEnd = Math.min(len - 1, nextSpan)
  } else if (nextEnd > len - 1) {
    nextEnd = len - 1
    nextStart = Math.max(0, nextEnd - nextSpan)
  }
  zoomStartIdx.value = nextStart
  zoomEndIdx.value = nextEnd
  zoomStart.value = (nextStart / (len - 1)) * 100
  zoomEnd.value = (nextEnd / (len - 1)) * 100
  chart.dispatchAction({ type: 'dataZoom', startValue: nextStart, endValue: nextEnd })
  syncOverlay()
}

function onMouseDown(e: MouseEvent) {
  if (e.button !== 2) return
  if (dataStore.chartVoltage.length === 0) return
  const idx = pixelToIndex(e.clientX)
  if (idx === null) return
  e.preventDefault()
  isDraggingSel.value = true
  dragAnchorX = e.clientX
  dragStartIdx = idx
}

function onWindowMouseMove(e: MouseEvent) {
  if (!isDraggingSel.value || dragStartIdx === null) return
  if (Math.abs(e.clientX - dragAnchorX) < 5) return
  const idx = pixelToIndex(e.clientX)
  if (idx === null) return
  selStartIdx.value = Math.min(dragStartIdx, idx)
  selEndIdx.value = Math.max(dragStartIdx, idx)
  syncOverlay()
}

function onWindowMouseUp(e: MouseEvent) {
  if (!isDraggingSel.value) return
  const moved = Math.abs(e.clientX - dragAnchorX)
  if (moved < 5) {
    // 右键单击（未拖动）→ 清除选区
    clearSelection()
  }
  isDraggingSel.value = false
  dragStartIdx = null
}

/** 当前生效统计窗口 [start, end]（含两端，优先级：右键选区 > 缩放区间 > 全程） */
const activeRange = computed<[number, number] | null>(() => {
  const len = dataStore.chartVoltage.length
  if (len === 0) return null
  if (selStartIdx.value !== null && selEndIdx.value !== null) {
    const s = Math.max(0, Math.min(len - 1, Math.min(selStartIdx.value, selEndIdx.value)))
    const e = Math.max(s, Math.min(len - 1, Math.max(selStartIdx.value, selEndIdx.value)))
    return [s, e]
  }
  if (isZoomLocked.value) {
    if (zoomStartIdx.value !== null && zoomEndIdx.value !== null) {
      const s = Math.max(0, Math.min(len - 1, Math.min(zoomStartIdx.value, zoomEndIdx.value)))
      const e = Math.max(s, Math.min(len - 1, Math.max(zoomStartIdx.value, zoomEndIdx.value)))
      return [s, e]
    }
    const s = Math.max(0, Math.floor(len * zoomStart.value / 100))
    const e = Math.max(s, Math.min(len - 1, Math.ceil(len * zoomEnd.value / 100) - 1))
    return [s, e]
  }
  return [0, len - 1]
})

function calcAvg(data: number[]): string {
  const range = activeRange.value
  if (!range || data.length === 0) return '0.00'
  const [s, e] = range
  const slice = data.slice(s, e + 1)
  return slice.length ? (slice.reduce((a, b) => a + b, 0) / slice.length).toFixed(2) : '0.00'
}

const avgVoltage = computed(() => calcAvg(dataStore.chartVoltage))
const avgCurrent = computed(() => calcAvg(dataStore.chartCurrent))
const avgPower = computed(() => calcAvg(dataStore.chartPower))

const selectionLabel = computed(() => {
  const range = activeRange.value
  if (!range || dataStore.chartLabels.length === 0) return '全程'
  if (hasSelection.value) {
    const [s, e] = range
    return `${dataStore.chartLabels[s] ?? '--'}–${dataStore.chartLabels[e] ?? '--'}`
  }
  if (isZoomLocked.value) {
    const [s, e] = range
    return `缩放 ${dataStore.chartLabels[s] ?? '--'}–${dataStore.chartLabels[e] ?? '--'}`
  }
  return '全程'
})

function clearSelection() {
  selStartIdx.value = null
  selEndIdx.value = null
  overlayStyle.value = null
}

function resetZoom() {
  clearSelection()
  zoomStart.value = 0
  zoomEnd.value = 100
  zoomStartIdx.value = null
  zoomEndIdx.value = null
  chart?.dispatchAction({ type: 'dataZoom', start: 0, end: 100 })
}

defineExpose({
  avgVoltage,
  avgCurrent,
  avgPower,
  hasSelection,
  selectionLabel,
  clearSelection,
  resetZoom,
})

/** 从 CSS 变量读取当前主题的颜色 */
function getThemeColors() {
  const style = getComputedStyle(document.documentElement)
  const isDark = document.documentElement.getAttribute('data-theme') === 'dark'
  return {
    isDark,
    legendText: style.getPropertyValue('--body').trim() || (isDark ? '#d4d4d8' : '#3f3f46'),
    tooltipBg: isDark ? 'rgba(26,26,26,0.96)' : 'rgba(255,255,255,0.97)',
    tooltipBorder: style.getPropertyValue('--hairline-strong').trim() || '#d4d4d8',
    tooltipText: style.getPropertyValue('--ink').trim() || '#09090b',
    axisLine: style.getPropertyValue('--hairline').trim() || '#e4e4e7',
    axisLabel: style.getPropertyValue('--muted').trim() || '#52525b',
    splitLine: isDark ? '#262626' : '#f0f0f2',
    sliderBorder: style.getPropertyValue('--hairline').trim() || '#e4e4e7',
    sliderFiller: isDark ? 'rgba(255,255,255,0.06)' : 'rgba(0,0,0,0.05)',
    sliderHandle: style.getPropertyValue('--body-strong').trim() || '#27272a',
    sliderText: style.getPropertyValue('--muted').trim() || '#52525b',
    dataBgLine: style.getPropertyValue('--hairline-strong').trim() || '#d4d4d8',
    dataBgArea: isDark ? 'rgba(255,255,255,0.05)' : 'rgba(0,0,0,0.04)',
    selBgLine: style.getPropertyValue('--muted').trim() || '#52525b',
    selBgArea: isDark ? 'rgba(255,255,255,0.10)' : 'rgba(0,0,0,0.08)',
    voltageColor: style.getPropertyValue('--color-voltage').trim() || '#2563eb',
    currentColor: style.getPropertyValue('--color-current').trim() || '#dc2626',
    powerColor: style.getPropertyValue('--color-power').trim() || '#b45309',
  }
}

function buildChartOption() {
  const c = getThemeColors()
  return {
    animation: false,
    grid: { top: 32, right: 48, bottom: 56, left: 44 },
    legend: {
      data: ['电压 (V)', '电流 (A)', '功率 (W)'],
      top: 4,
      textStyle: { color: c.legendText, fontSize: 11 },
      itemWidth: 12, itemHeight: 2,
    },
    tooltip: {
      trigger: 'axis',
      backgroundColor: c.tooltipBg,
      borderColor: c.tooltipBorder,
      textStyle: { color: c.tooltipText, fontSize: 12 },
      valueFormatter: (value: any) => {
        if (typeof value === 'number') return value.toFixed(2)
        if (typeof value === 'string') {
          const n = parseFloat(value)
          return isNaN(n) ? value : n.toFixed(2)
        }
        return String(value ?? '--')
      },
      axisPointer: {
        type: 'line',
        lineStyle: { color: c.axisLabel, type: 'dashed', width: 1 },
        label: { show: false },
      },
    },
    xAxis: {
      type: 'category', data: [],
      boundaryGap: false,
      axisLine: { lineStyle: { color: c.axisLine } },
      axisLabel: { color: c.axisLabel, fontSize: 10, hideOverlap: true, margin: 8 },
      splitLine: { show: false },
    },
    yAxis: [
      { type: 'value', name: 'V / W', position: 'left', nameTextStyle: { color: c.axisLabel, fontSize: 10 }, axisLine: { show: false }, axisLabel: { color: c.axisLabel, fontSize: 10 }, splitLine: { lineStyle: { color: c.splitLine } } },
      { type: 'value', name: 'A', position: 'right', nameTextStyle: { color: c.axisLabel, fontSize: 10 }, axisLine: { show: false }, axisLabel: { color: c.axisLabel, fontSize: 10 }, splitLine: { show: false } },
    ],
    dataZoom: [
      {
        type: 'slider', xAxisIndex: 0, bottom: 8, height: 24,
        borderColor: c.sliderBorder, fillerColor: c.sliderFiller,
        handleStyle: { color: c.sliderHandle, borderColor: c.sliderHandle },
        textStyle: { color: c.sliderText, fontSize: 10 },
        dataBackground: { lineStyle: { color: c.dataBgLine }, areaStyle: { color: c.dataBgArea } },
        selectedDataBackground: { lineStyle: { color: c.selBgLine }, areaStyle: { color: c.selBgArea } },
      },
      { type: 'inside', xAxisIndex: 0, zoomOnMouseWheel: true, moveOnMouseMove: true },
    ],
    series: [
      {
        name: '电压 (V)', type: 'line', yAxisIndex: 0, data: [], smooth: true,
        showSymbol: false, symbol: 'circle',
        lineStyle: { color: c.voltageColor, width: 1.5 },
        areaStyle: { color: new echarts.graphic.LinearGradient(0,0,0,1,[{offset:0,color:c.voltageColor+'1a'},{offset:1,color:c.voltageColor+'00'}]) },
        emphasis: {
          showSymbol: true, symbolSize: 9,
          itemStyle: { color: c.voltageColor, borderColor: c.isDark ? '#1a1a1a' : '#fff', borderWidth: 2 },
          focus: 'series',
        },
      },
      {
        name: '电流 (A)', type: 'line', yAxisIndex: 1, data: [], smooth: true,
        showSymbol: false, symbol: 'circle',
        lineStyle: { color: c.currentColor, width: 1.5 },
        areaStyle: { color: new echarts.graphic.LinearGradient(0,0,0,1,[{offset:0,color:c.currentColor+'1a'},{offset:1,color:c.currentColor+'00'}]) },
        emphasis: {
          showSymbol: true, symbolSize: 9,
          itemStyle: { color: c.currentColor, borderColor: c.isDark ? '#1a1a1a' : '#fff', borderWidth: 2 },
          focus: 'series',
        },
      },
      {
        name: '功率 (W)', type: 'line', yAxisIndex: 0, data: [], smooth: true,
        showSymbol: false, symbol: 'circle',
        lineStyle: { color: c.powerColor, width: 1.5 },
        emphasis: {
          showSymbol: true, symbolSize: 9,
          itemStyle: { color: c.powerColor, borderColor: c.isDark ? '#1a1a1a' : '#fff', borderWidth: 2 },
          focus: 'series',
        },
      },
    ],
  }
}

function initChart() {
  if (!chartRef.value) return
  chart = echarts.init(chartRef.value)
  chart.setOption(buildChartOption())

  // dataZoom 同步：记录百分比与绝对索引，避免流式更新时选区漂移
  chart.on('datazoom', (params: any) => {
    const p = Array.isArray(params.batch) && params.batch.length > 0 ? params.batch[0] : params
    if (!p) return
    const len = dataStore.chartVoltage.length
    let startPct = typeof p.start === 'number' ? p.start : zoomStart.value
    let endPct = typeof p.end === 'number' ? p.end : zoomEnd.value
    if (typeof p.startValue === 'number' && typeof p.endValue === 'number' && len > 1) {
      startPct = (p.startValue / (len - 1)) * 100
      endPct = (p.endValue / (len - 1)) * 100
    }
    zoomStart.value = startPct
    zoomEnd.value = endPct
    if (len > 0 && (startPct > 0.1 || endPct < 99.9)) {
      if (typeof p.startValue === 'number' && typeof p.endValue === 'number') {
        zoomStartIdx.value = Math.max(0, Math.min(len - 1, Math.round(p.startValue)))
        zoomEndIdx.value = Math.max(zoomStartIdx.value, Math.min(len - 1, Math.round(p.endValue)))
      } else {
        zoomStartIdx.value = Math.floor(len * startPct / 100)
        zoomEndIdx.value = Math.max(zoomStartIdx.value, Math.ceil(len * endPct / 100) - 1)
      }
    } else {
      zoomStartIdx.value = null
      zoomEndIdx.value = null
    }
    syncOverlay()
  })

  // 自适应容器大小
  resizeObserver = new ResizeObserver(() => {
    chart?.resize()
    syncOverlay()
  })
  resizeObserver.observe(chartRef.value)

  // 定时从 store 刷新图表（追踪 len 与 chartEpoch；若用户正缩放查看历史区间则锁定绝对索引）
  updateTimer = setInterval(() => {
    if (!chart) return
    const len = dataStore.chartVoltage.length
    const epoch = dataStore.chartEpoch
    const epochChanged = epoch !== lastEpoch
    if (!epochChanged && len === lastDataLen) return
    if (epochChanged || len === 0) {
      resetZoom()
    }
    lastEpoch = epoch
    lastDataLen = len
    const update: Record<string, any> = {
      xAxis: { data: dataStore.chartLabels },
      series: [
        { data: dataStore.chartVoltage },
        { data: dataStore.chartCurrent },
        { data: dataStore.chartPower },
      ],
    }
    if (!epochChanged && len > 0 && zoomStartIdx.value !== null && zoomEndIdx.value !== null) {
      const s = Math.max(0, Math.min(len - 1, zoomStartIdx.value))
      const e = Math.max(s, Math.min(len - 1, zoomEndIdx.value))
      update.dataZoom = [
        { startValue: s, endValue: e },
        { startValue: s, endValue: e },
      ]
    }
    chart.setOption(update, { notMerge: false, lazyUpdate: true })
    requestAnimationFrame(() => syncOverlay())
  }, 200)

  // 防重入：程序化操作 legend 时跳过 legendselectchanged 回写
  let syncingLegend = false

  // 监听 store 显隐状态 → 同步 ECharts legend
  stopLegendWatch = watch(
    () => [dataStore.showVoltage, dataStore.showCurrent, dataStore.showPower] as const,
    ([sv, sc, sp]) => {
      if (!chart) return
      syncingLegend = true
      const map: Record<string, boolean> = { '电压 (V)': sv, '电流 (A)': sc, '功率 (W)': sp }
      for (const [name, show] of Object.entries(map)) {
        if (show) chart.dispatchAction({ type: 'legendSelect', name })
        else chart.dispatchAction({ type: 'legendUnSelect', name })
      }
      syncingLegend = false
    }
  )

  // 监听用户直接点击 legend → 回写 store
  chart.on('legendselectchanged', (params: any) => {
    if (syncingLegend) return
    const selected = params.selected as Record<string, boolean>
    const shown = Object.values(selected).filter(Boolean).length
    if (shown === 0) {
      syncingLegend = true
      const target = params.name as string
      chart!.dispatchAction({ type: 'legendSelect', name: target })
      syncingLegend = false
      return
    }
    if ('电压 (V)' in selected) dataStore.showVoltage = selected['电压 (V)']
    if ('电流 (A)' in selected) dataStore.showCurrent = selected['电流 (A)']
    if ('功率 (W)' in selected) dataStore.showPower = selected['功率 (W)']
  })

  // 监听主题切换 → 重建图表颜色并保留已有数据、缩放窗口与右键选区
  stopThemeWatch = watch(() => settingsStore.theme, () => {
    if (!chart) return
    const nextOption = buildChartOption() as any
    const len = dataStore.chartVoltage.length
    nextOption.xAxis.data = dataStore.chartLabels
    nextOption.series[0].data = dataStore.chartVoltage
    nextOption.series[1].data = dataStore.chartCurrent
    nextOption.series[2].data = dataStore.chartPower
    nextOption.legend.selected = {
      '电压 (V)': dataStore.showVoltage,
      '电流 (A)': dataStore.showCurrent,
      '功率 (W)': dataStore.showPower,
    }
    if (len > 0 && zoomStartIdx.value !== null && zoomEndIdx.value !== null) {
      const s = Math.max(0, Math.min(len - 1, zoomStartIdx.value))
      const e = Math.max(s, Math.min(len - 1, zoomEndIdx.value))
      nextOption.dataZoom[0].startValue = s
      nextOption.dataZoom[0].endValue = e
      nextOption.dataZoom[1].startValue = s
      nextOption.dataZoom[1].endValue = e
    } else {
      nextOption.dataZoom[0].start = zoomStart.value
      nextOption.dataZoom[0].end = zoomEnd.value
      nextOption.dataZoom[1].start = zoomStart.value
      nextOption.dataZoom[1].end = zoomEnd.value
    }
    lastDataLen = len
    lastEpoch = dataStore.chartEpoch
    chart.setOption(nextOption, { replaceMerge: ['series', 'xAxis', 'yAxis', 'dataZoom', 'legend', 'tooltip'] })
    requestAnimationFrame(() => syncOverlay())
  })
}

onMounted(() => {
  initChart()
  wrapRef.value?.addEventListener('wheel', onWheel, { passive: false, capture: true })
  window.addEventListener('mousemove', onWindowMouseMove)
  window.addEventListener('mouseup', onWindowMouseUp)
})

onUnmounted(() => {
  wrapRef.value?.removeEventListener('wheel', onWheel, { capture: true })
  window.removeEventListener('mousemove', onWindowMouseMove)
  window.removeEventListener('mouseup', onWindowMouseUp)
  stopLegendWatch?.()
  stopLegendWatch = null
  stopThemeWatch?.()
  stopThemeWatch = null
  if (updateTimer) { clearInterval(updateTimer); updateTimer = null }
  if (resizeObserver) { resizeObserver.disconnect(); resizeObserver = null }
  chart?.dispose()
  chart = null
})
</script>

<template>
  <div ref="wrapRef" class="chart-wrap" @contextmenu="onContextMenu" @mousedown="onMouseDown">
    <div ref="chartRef" class="chart-canvas"></div>
    <div
      v-if="overlayStyle"
      class="sel-overlay"
      :style="{
        left: `${overlayStyle.left}px`,
        width: `${overlayStyle.width}px`,
        top: `${overlayStyle.top}px`,
        height: `${overlayStyle.height}px`,
      }"
    ></div>
  </div>
</template>

<style scoped>
.chart-wrap { position: relative; width: 100%; height: 100%; }
.chart-canvas { width: 100%; height: 100%; }
.sel-overlay {
  position: absolute;
  pointer-events: none;
  background: color-mix(in srgb, var(--primary) 10%, transparent);
  border-left: 1px solid color-mix(in srgb, var(--primary) 50%, transparent);
  border-right: 1px solid color-mix(in srgb, var(--primary) 50%, transparent);
  z-index: 4;
}
</style>
