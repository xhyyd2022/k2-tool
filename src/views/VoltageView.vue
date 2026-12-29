<script setup lang="ts">
import { ref, computed } from 'vue'
import { useDataStore, useDeviceStore, useSettingsStore } from '@/stores'
import { useExport } from '@/composables/useExport'
import { useElectricalImport } from '@/composables/useElectricalImport'
import { useSessionActions } from '@/composables/useSessionActions'
import MetricCard from '@/components/common/MetricCard.vue'
import RealtimeChart from '@/components/charts/RealtimeChart.vue'
import CableInfoPanel from '@/components/sections/CableInfoPanel.vue'
import RecordingControls from '@/components/sections/RecordingControls.vue'
import PdoModal from '@/components/sections/PdoModal.vue'

const dataStore = useDataStore()
const deviceStore = useDeviceStore()
const settingsStore = useSettingsStore()
const { exportElectrical } = useExport()
const { importElectrical } = useElectricalImport()
const { clearAndArchive } = useSessionActions()

const chartRef = ref<InstanceType<typeof RealtimeChart>>()
const showPdoModal = ref(false)

// 选区均值（从图表组件获取）
const avgVoltage = computed(() => chartRef.value?.avgVoltage ?? '0.00')
const avgCurrent = computed(() => chartRef.value?.avgCurrent ?? '0.00')
const avgPower = computed(() => chartRef.value?.avgPower ?? '0.00')

const toolbarStatusText = computed(() => {
  if (!deviceStore.isConnected) return '未连接'
  if (dataStore.recordingStatus === 'countdown') return `${dataStore.pauseCountdown}s 后暂停`
  if (dataStore.recordingStatus === 'recording') return '录制中'
  if (dataStore.recordingStatus === 'paused') return '已暂停'
  if (settingsStore.recordingMode === 'auto' && !dataStore.userStopped) return '等待负载'
  return '待机'
})

// 档位功率摘要（前三大功率）
const powerSummary = computed(() => {
  if (dataStore.pdos.length === 0) return null
  const powers = dataStore.pdos.map(p => {
    if (p.max_power && p.max_power > 0) return p.max_power
    // AVS/Battery 的 current 已是瓦特值（如 "140W"），直接取数值
    if (p.current.includes('W')) {
      const w = parseFloat(p.current)
      return isNaN(w) ? 0 : w
    }
    const vStr = p.voltage.includes('-') ? p.voltage.split('-').pop()! : p.voltage
    const v = parseFloat(vStr)
    const c = parseFloat(p.current)
    if (isNaN(v) || isNaN(c)) return 0
    return v * c
  }).filter(p => p > 0)

  if (powers.length === 0) return null
  const uniquePowers = [...new Set(powers)].sort((a, b) => b - a)
  return uniquePowers.slice(0, 3).map(p => `${Math.round(p)}W`).join('/')
})
</script>

<template>
  <div class="voltage-view">
    <!-- 图表区域 -->
    <div class="chart-area">
      <div class="chart-toolbar">
        <div class="chart-title-wrap">
          <span class="chart-title">实时数据</span>
          <span class="toolbar-status" :class="{
            'toolbar-status--idle': !deviceStore.isConnected || dataStore.recordingStatus === 'idle',
            'toolbar-status--recording': deviceStore.isConnected && dataStore.recordingStatus === 'recording',
            'toolbar-status--paused': deviceStore.isConnected && (dataStore.recordingStatus === 'paused' || dataStore.recordingStatus === 'countdown'),
          }">
            <span class="toolbar-status-dot"></span>
            <span>{{ toolbarStatusText }}</span>
          </span>
        </div>
        <div class="toolbar-actions">
          <button class="tbtn" @click="chartRef?.resetZoom?.()" title="清除选区与缩放，恢复全选视图">重置视图</button>
          <button class="tbtn tbtn--clear" @click="clearAndArchive" title="归档当前记录并同时清空主页与 PD 日志">清空</button>
          <button class="tbtn" @click="importElectrical">导入</button>
          <button class="tbtn" @click="exportElectrical">导出</button>
        </div>
      </div>
      <RealtimeChart ref="chartRef" />
    </div>

    <!-- 右侧面板 -->
    <div class="side-panel">
      <!-- 实时数据卡片 -->
      <div class="cards-grid">
        <MetricCard label="电压" :value="dataStore.electrical.voltage.toFixed(2)" unit="V" variant="voltage"
          clickable :active="dataStore.showVoltage" @click="dataStore.toggleVoltage()" />
        <MetricCard label="电流" :value="dataStore.electrical.current.toFixed(2)" unit="A" variant="current"
          clickable :active="dataStore.showCurrent" @click="dataStore.toggleCurrent()" />
        <MetricCard label="功率" :value="dataStore.electrical.power.toFixed(2)" unit="W" variant="power"
          clickable :active="dataStore.showPower" @click="dataStore.togglePower()" />
        <MetricCard label="当前档位" :value="dataStore.handshakeMode" variant="handshake" />
      </div>

      <!-- 选区均值（3 列精密仪表读数栏） -->
      <div class="avg-card">
        <div class="avg-label">区间均值</div>
        <div class="avg-grid">
          <div class="avg-cell" :class="{ 'avg-cell--dim': !dataStore.showVoltage }">
            <span class="avg-key">电压</span>
            <span class="avg-val mono" :style="{ color: dataStore.showVoltage ? 'var(--color-voltage)' : 'var(--muted-soft)' }">{{ avgVoltage }}<small class="avg-unit">V</small></span>
          </div>
          <div class="avg-cell" :class="{ 'avg-cell--dim': !dataStore.showCurrent }">
            <span class="avg-key">电流</span>
            <span class="avg-val mono" :style="{ color: dataStore.showCurrent ? 'var(--color-current)' : 'var(--muted-soft)' }">{{ avgCurrent }}<small class="avg-unit">A</small></span>
          </div>
          <div class="avg-cell" :class="{ 'avg-cell--dim': !dataStore.showPower }">
            <span class="avg-key">功率</span>
            <span class="avg-val mono" :style="{ color: dataStore.showPower ? 'var(--color-power)' : 'var(--muted-soft)' }">{{ avgPower }}<small class="avg-unit">W</small></span>
          </div>
        </div>
      </div>

      <!-- 档位信息（点击打开弹窗） -->
      <div class="pdo-card" @click="showPdoModal = true">
        <div class="pdo-head">
          <span class="pdo-label">档位信息</span>
          <span class="pdo-arrow">›</span>
        </div>
        <div class="pdo-power-summary" v-if="powerSummary">
          <span class="pdo-power-tags">
            <span v-for="(p, i) in powerSummary.split('/')" :key="i" class="pdo-power-tag" :class="{ 'pdo-power-tag--max': i === 0 }">{{ p }}</span>
          </span>
        </div>
        <div class="pdo-summary pdo-empty" v-else>--</div>
      </div>

      <!-- 数据线信息 -->
      <CableInfoPanel />

      <!-- 录制控制 -->
      <RecordingControls />
    </div>

    <!-- PDO 档位弹窗 -->
    <PdoModal :show="showPdoModal" @close="showPdoModal = false" />
  </div>
</template>

<style scoped>
.voltage-view { display: grid; grid-template-columns: 1fr 266px; gap: var(--sp-3); height: 100%; min-height: 0; }

/* 图表区域 */
.chart-area {
  background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg);
  padding: var(--sp-3); display: flex; flex-direction: column; overflow: hidden;
  min-width: 0; min-height: 0; box-shadow: var(--shadow-card);
}
.chart-toolbar { display: flex; justify-content: space-between; align-items: center; margin-bottom: var(--sp-2); gap: var(--sp-2); }
.chart-title-wrap { display: flex; align-items: center; gap: var(--sp-2); }
.chart-title { font-size: 13px; font-weight: 600; color: var(--ink); }
.toolbar-status { display: inline-flex; align-items: center; gap: 5px; font-size: 10px; font-weight: 600; padding: 2px 7px; border-radius: var(--r-pill); }
.toolbar-status--idle { background: var(--surface-strong); color: var(--muted); }
.toolbar-status--recording { background: var(--semantic-success-soft); color: var(--semantic-success); }
.toolbar-status--paused { background: var(--semantic-warning-soft); color: var(--semantic-warning); }
.toolbar-status-dot { width: 6px; height: 6px; border-radius: 50%; background: currentColor; }
.toolbar-actions { display: flex; gap: 6px; flex-shrink: 0; }

.tbtn { font-size: 11px; font-weight: 500; padding: 3px 9px; border-radius: var(--r-xs); border: 1px solid var(--hairline); background: var(--surface-card); color: var(--body); cursor: pointer; transition: all 0.14s ease; }
.tbtn:hover { border-color: var(--primary); color: var(--primary); background: var(--primary-soft); }
.tbtn--clear:hover:not(:disabled) { border-color: color-mix(in srgb, var(--semantic-error) 50%, transparent); background: var(--semantic-error-soft); color: var(--semantic-error); }

/* 右侧面板：紧凑垂直节奏确保 1200x720 下完整可见 */
.side-panel { display: flex; flex-direction: column; gap: 8px; overflow-y: auto; min-height: 0; }
.cards-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }

/* 选区均值（3 列精密仪表读数栏） */
.avg-card {
  background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg);
  padding: 9px 12px; box-shadow: var(--shadow-card); display: flex; flex-direction: column; gap: 7px;
  transition: border-color 0.16s ease, box-shadow 0.16s ease;
}
.avg-card:hover { border-color: var(--hairline-strong); box-shadow: var(--shadow-hover); }
.avg-label { font-size: 10px; font-weight: 600; color: var(--muted); letter-spacing: 0.35px; }
.avg-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); }
.avg-cell { display: flex; flex-direction: column; gap: 2px; min-width: 0; padding: 0 6px; }
.avg-cell:first-child { padding-left: 0; }
.avg-cell:last-child { padding-right: 0; }
.avg-cell + .avg-cell { border-left: 1px solid var(--hairline-soft); }
.avg-cell--dim { opacity: 0.42; }
.avg-key { font-size: 9px; color: var(--muted); font-weight: 500; }
.avg-val { font-size: 13px; font-weight: 700; line-height: 1.15; letter-spacing: -0.01em; transition: color 0.15s; white-space: nowrap; }
.avg-unit { font-size: 9px; font-weight: 500; color: var(--muted); margin-left: 1px; }

/* 档位信息卡片 */
.pdo-card {
  background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg);
  padding: 10px 12px; cursor: pointer; box-shadow: var(--shadow-card);
  transition: border-color 0.16s ease, box-shadow 0.16s ease, transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.pdo-card:hover { border-color: var(--hairline-strong); box-shadow: var(--shadow-hover); transform: translateY(-1px); }
.pdo-card:hover .pdo-arrow { transform: translateX(2px); color: var(--ink); }
.pdo-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 7px; }
.pdo-label { font-size: 10px; font-weight: 600; color: var(--muted); letter-spacing: 0.35px; }
.pdo-arrow { font-size: 15px; color: var(--muted); line-height: 1; transition: transform 0.16s ease, color 0.16s ease; }
.pdo-summary { font-size: 11px; color: var(--muted); }
.pdo-empty { color: var(--muted-soft); }
.pdo-power-summary { margin-top: 1px; }
.pdo-power-tags { display: flex; flex-wrap: wrap; gap: 6px; }
.pdo-power-tag { font-size: 11px; font-weight: 700; padding: 2px 8px; border-radius: var(--r-pill); background: var(--pdo-pps-bg); color: var(--pdo-pps-fg); font-family: var(--font-mono); }
.pdo-power-tag--max { background: var(--pdo-batt-bg); color: var(--pdo-batt-fg); }

@media (max-width: 768px) { .voltage-view { grid-template-columns: 1fr; } }
</style>
