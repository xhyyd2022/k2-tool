<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from 'vue'
import * as echarts from 'echarts'
import { useDataStore, useSettingsStore } from '@/stores'

const chartRef = ref<HTMLDivElement>()
let chart: echarts.ECharts | null = null
let updateTimer: ReturnType<typeof setInterval> | null = null
let resizeObserver: ResizeObserver | null = null
const dataStore = useDataStore()
const settingsStore = useSettingsStore()

// 脏检查：数据未变化时不触发重绘
let lastDataLen = -1

// dataZoom 范围
const zoomStart = ref(0)
const zoomEnd = ref(100)

// 选中范围的平均值
function calcAvg(data: number[]): string {
  if (data.length === 0) return '0.00'
  const s = Math.floor(data.length * zoomStart.value / 100)
  const e = Math.ceil(data.length * zoomEnd.value / 100)
  const slice = data.slice(s, e)
  return slice.length ? (slice.reduce((a, b) => a + b, 0) / slice.length).toFixed(2) : '0.00'
}

const avgVoltage = computed(() => calcAvg(dataStore.chartVoltage))
const avgCurrent = computed(() => calcAvg(dataStore.chartCurrent))
const avgPower = computed(() => calcAvg(dataStore.chartPower))

defineExpose({ avgVoltage, avgCurrent, avgPower, resetZoom })

function resetZoom() {
  if (chart) {
    chart.dispatchAction({ type: 'dataZoom', start: 0, end: 100 })
    zoomStart.value = 0
    zoomEnd.value = 100
  }
}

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
      axisLine: { lineStyle: { color: c.axisLine } },
      axisLabel: { color: c.axisLabel, fontSize: 10 },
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
      { type: 'inside', xAxisIndex: 0 },
    ],
    series: [
      {
        name: '电压 (V)', type: 'line', yAxisIndex: 0, data: [], smooth: true,
        showSymbol: false, symbol: 'circle',
        lineStyle: { color: c.voltageColor, width: 1.5 },
        areaStyle: { color: new echarts.graphic.LinearGradient(0,0,0,1,[{offset:0,color:c.voltageColor+'1a'},{offset:1,color:c.voltageColor+'00'}]) },
        emphasis: {
          showSymbol: true, symbolSize: 10,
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
          showSymbol: true, symbolSize: 10,
          itemStyle: { color: c.currentColor, borderColor: c.isDark ? '#1a1a1a' : '#fff', borderWidth: 2 },
          focus: 'series',
        },
      },
      {
        name: '功率 (W)', type: 'line', yAxisIndex: 0, data: [], smooth: true,
        showSymbol: false, symbol: 'circle',
        lineStyle: { color: c.powerColor, width: 1.5 },
        emphasis: {
          showSymbol: true, symbolSize: 10,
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

  chart.on('datazoom', (params: any) => {
    if (params.batch) {
      zoomStart.value = params.batch[0].start ?? 0
      zoomEnd.value = params.batch[0].end ?? 100
    } else {
      zoomStart.value = params.start ?? 0
      zoomEnd.value = params.end ?? 100
    }
  })

  // 自适应容器大小
  resizeObserver = new ResizeObserver(() => {
    chart?.resize()
  })
  resizeObserver.observe(chartRef.value)

  // 定时从 store 刷新图表（数据未变化时不重绘）
  updateTimer = setInterval(() => {
    if (!chart) return
    const len = dataStore.chartVoltage.length
    if (len === lastDataLen) return
    lastDataLen = len
    chart.setOption({
      xAxis: { data: dataStore.chartLabels },
      series: [
        { data: dataStore.chartVoltage },
        { data: dataStore.chartCurrent },
        { data: dataStore.chartPower },
      ],
    })
  }, 200)

  // 防重入：程序化操作 legend 时跳过 legendselectchanged 回写
  let syncingLegend = false

  // 监听 store 显隐状态 → 同步 ECharts legend
  watch(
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
    // 至少保留一个系列可见
    const shown = Object.values(selected).filter(Boolean).length
    if (shown === 0) {
      // 拒绝全部隐藏：恢复当前系列为选中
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

  // 监听主题切换 → 重建图表颜色并保留已有数据与系列显隐状态
  watch(() => settingsStore.theme, () => {
    if (!chart) return
    const nextOption = buildChartOption() as any
    nextOption.xAxis.data = dataStore.chartLabels
    nextOption.series[0].data = dataStore.chartVoltage
    nextOption.series[1].data = dataStore.chartCurrent
    nextOption.series[2].data = dataStore.chartPower
    nextOption.legend.selected = {
      '电压 (V)': dataStore.showVoltage,
      '电流 (A)': dataStore.showCurrent,
      '功率 (W)': dataStore.showPower,
    }
    nextOption.dataZoom[0].start = zoomStart.value
    nextOption.dataZoom[0].end = zoomEnd.value
    nextOption.dataZoom[1].start = zoomStart.value
    nextOption.dataZoom[1].end = zoomEnd.value
    lastDataLen = dataStore.chartVoltage.length
    chart.setOption(nextOption, { replaceMerge: ['series', 'xAxis', 'yAxis', 'dataZoom', 'legend', 'tooltip'] })
  })
}

onMounted(() => { initChart() })
onUnmounted(() => {
  if (updateTimer) { clearInterval(updateTimer); updateTimer = null }
  if (resizeObserver) { resizeObserver.disconnect(); resizeObserver = null }
  chart?.dispose()
})
</script>

<template>
  <div class="chart-wrap">
    <div ref="chartRef" class="chart-canvas"></div>
  </div>
</template>

<style scoped>
.chart-wrap { position: relative; width: 100%; height: 100%; }
.chart-canvas { width: 100%; height: 100%; }
</style>
