<script setup lang="ts">
import { ref, computed } from 'vue'
import { useDataStore, useDeviceStore } from '@/stores'
import { useExport } from '@/composables/useExport'
import { useElectricalImport } from '@/composables/useElectricalImport'
import MetricCard from '@/components/common/MetricCard.vue'
import RealtimeChart from '@/components/charts/RealtimeChart.vue'
import CableInfoPanel from '@/components/sections/CableInfoPanel.vue'
import RecordingControls from '@/components/sections/RecordingControls.vue'
import PdoModal from '@/components/sections/PdoModal.vue'

const dataStore = useDataStore()
const deviceStore = useDeviceStore()
const { exportElectrical } = useExport()
const { importElectrical } = useElectricalImport()

const chartRef = ref<InstanceType<typeof RealtimeChart>>()
const showPdoModal = ref(false)

// 选区均值（从图表组件获取）
const avgVoltage = computed(() => chartRef.value?.avgVoltage ?? '0.00')
const avgCurrent = computed(() => chartRef.value?.avgCurrent ?? '0.00')
const avgPower = computed(() => chartRef.value?.avgPower ?? '0.00')

// 档位功率摘要（前三大功率）
const powerSummary = computed(() => {
  if (dataStore.pdos.length === 0) return null
  const powers = dataStore.pdos.map(p => {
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
            'toolbar-status--idle': !deviceStore.isConnected,
            'toolbar-status--recording': deviceStore.isConnected && dataStore.isRecording,
            'toolbar-status--paused': deviceStore.isConnected && !dataStore.isRecording,
          }">
            <span class="toolbar-status-dot"></span>
            <span>{{ !deviceStore.isConnected ? '未连接' : (dataStore.isRecording ? '录制中' : '已暂停') }}</span>
          </span>
        </div>
        <div class="toolbar-actions">
          <button class="tbtn" @click="dataStore.resetHome()">清除</button>
          <button class="tbtn" @click="chartRef?.resetZoom?.()">适应</button>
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
        <MetricCard label="协议" :value="dataStore.handshakeMode" variant="handshake" />
      </div>

      <!-- 选区均值 -->
      <div class="avg-cards">
        <div class="avg-card">
          <div class="avg-label">选区均值</div>
          <div class="avg-row">
            <span class="avg-item" :class="{ 'avg-item--dim': !dataStore.showVoltage }">
              <span class="avg-key">V</span><span class="avg-val mono" :style="{ color: dataStore.showVoltage ? 'var(--color-voltage)' : 'var(--muted-soft)' }">{{ avgVoltage }}</span>
            </span>
            <span class="avg-item" :class="{ 'avg-item--dim': !dataStore.showCurrent }">
              <span class="avg-key">A</span><span class="avg-val mono" :style="{ color: dataStore.showCurrent ? 'var(--color-current)' : 'var(--muted-soft)' }">{{ avgCurrent }}</span>
            </span>
            <span class="avg-item" :class="{ 'avg-item--dim': !dataStore.showPower }">
              <span class="avg-key">W</span><span class="avg-val mono" :style="{ color: dataStore.showPower ? 'var(--color-power)' : 'var(--muted-soft)' }">{{ avgPower }}</span>
            </span>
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
  padding: var(--sp-3); display: flex; flex-direction: column; overflow: hidden; box-shadow: var(--shadow-card);
}
.chart-toolbar { display: flex; justify-content: space-between; align-items: center; margin-bottom: var(--sp-2); gap: var(--sp-2); }
.chart-title-wrap { display: flex; align-items: center; gap: var(--sp-2); }
.chart-title { font-size: 13px; font-weight: 600; color: var(--ink); }
.toolbar-status { display: inline-flex; align-items: center; gap: 5px; font-size: 10px; font-weight: 600; padding: 2px 7px; border-radius: var(--r-pill); }
.toolbar-status--idle { background: var(--surface-strong); color: var(--muted); }
.toolbar-status--recording { background: var(--semantic-success-soft); color: var(--semantic-success); }
.toolbar-status--paused { background: var(--semantic-warning-soft); color: var(--semantic-warning); }
.toolbar-status-dot { width: 6px; height: 6px; border-radius: 50%; background: currentColor; }
.toolbar-actions { display: flex; gap: 6px; }

.tbtn { font-size: 11px; font-weight: 500; padding: 3px 9px; border-radius: var(--r-xs); border: 1px solid var(--hairline); background: var(--surface-card); color: var(--body); cursor: pointer; transition: all 0.12s; }
.tbtn:hover { border-color: var(--primary); color: var(--primary); background: var(--primary-soft); }

/* 右侧面板：紧凑垂直节奏确保 1200x720 下完整可见 */
.side-panel { display: flex; flex-direction: column; gap: 8px; overflow-y: auto; min-height: 0; }
.cards-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }

/* 选区均值 */
.avg-card { background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg); padding: 9px 12px; box-shadow: var(--shadow-card); }
.avg-label { font-size: 10px; font-weight: 600; color: var(--muted); letter-spacing: 0.4px; margin-bottom: 5px; }
.avg-row { display: flex; justify-content: space-between; gap: 6px; }
.avg-item { display: flex; align-items: baseline; gap: 3px; }
.avg-key { font-size: 10px; color: var(--muted); font-weight: 600; }
.avg-val { font-size: 12px; font-weight: 700; transition: color 0.15s; }
.avg-item--dim { opacity: 0.45; }

/* 档位信息卡片 */
.pdo-card { background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg); padding: 9px 12px; cursor: pointer; transition: border-color 0.15s, box-shadow 0.15s; box-shadow: var(--shadow-card); }
.pdo-card:hover { border-color: var(--primary-border); box-shadow: var(--shadow-hover); }
.pdo-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 6px; }
.pdo-label { font-size: 11px; font-weight: 600; color: var(--ink); }
.pdo-arrow { font-size: 15px; color: var(--muted); line-height: 1; }
.pdo-summary { font-size: 11px; color: var(--muted); }
.pdo-empty { color: var(--muted-soft); }
.pdo-power-summary { margin-top: 2px; }
.pdo-power-tags { display: flex; flex-wrap: wrap; gap: 6px; }
.pdo-power-tag { font-size: 11px; font-weight: 700; padding: 2px 8px; border-radius: var(--r-xs); background: var(--pdo-pps-bg); color: var(--pdo-pps-fg); font-family: var(--font-mono); }
.pdo-power-tag--max { background: var(--pdo-batt-bg); color: var(--pdo-batt-fg); }

@media (max-width: 768px) { .voltage-view { grid-template-columns: 1fr; } }
</style>
