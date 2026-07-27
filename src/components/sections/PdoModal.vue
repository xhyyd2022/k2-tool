<script setup lang="ts">
import { computed } from 'vue'
import { Icon } from '@iconify/vue'
import { useDataStore } from '@/stores'

defineProps<{ show: boolean }>()
defineEmits<{ close: [] }>()

const dataStore = useDataStore()

/** 计算功率：watt-based PDO 直接返回，否则电压 × 电流 */
function calculatePower(voltage: string, current: string): string {
  // AVS/Battery 的 current 已是瓦特值（如 "140W"），直接返回
  if (current.includes('W')) {
    const w = parseFloat(current)
    return isNaN(w) ? '--' : `${Math.round(w)}W`
  }
  // 取电压范围的最大值（PPS/AVS 有范围如 "5.0-21.0"）
  const vStr = voltage.includes('-') ? voltage.split('-').pop()! : voltage
  const v = parseFloat(vStr)
  const c = parseFloat(current)
  if (isNaN(v) || isNaN(c)) return '--'
  return `${Math.round(v * c)}W`
}

/** 格式化电流显示：watt-based 不加 A 后缀 */
function formatCurrent(current: string): string {
  return current.includes('W') ? current : current + 'A'
}

/** 根据 PDO 类型返回样式类名 */
function getTypeClass(t: string): string {
  if (t.includes('Fixed')) return 'pdo-fixed'
  if (t.includes('PPS')) return 'pdo-pps'
  if (t.includes('AVS')) return 'pdo-avs'
  if (t.includes('Battery')) return 'pdo-batt'
  if (t.includes('Variable')) return 'pdo-var'
  if (t.includes('Invalid') || t.includes('Reserved')) return 'pdo-invalid'
  return ''
}

/** 缩写 PDO 类型名称：Fixed→FIX, SPR PPS→PPS, EPR AVS→AVS */
function shortType(t: string): string {
  if (t.includes('PPS')) return 'PPS'
  if (t.includes('AVS')) return 'AVS'
  if (t.includes('Fixed')) return 'FIX'
  if (t.includes('Battery')) return 'BATT'
  if (t.includes('Variable')) return 'VAR'
  if (t.includes('Invalid')) return 'INV'
  if (t.includes('Reserved')) return 'RSV'
  return t
}

/**
 * 匹配当前使用的 PDO — 优先通过 ObjPos 直接匹配（后端已精确匹配好），
 * 兼容旧格式：尝试从 activePdo 文本中解析类型+电压
 */
const activePdoMatch = computed(() => {
  if (dataStore.pdos.length === 0) return undefined

  // 优先：直接用 ObjPos 查找（后端 hid.rs 已通过 RDO ObjPos 精确匹配 PDO）
  if (dataStore.activePdoIndex !== null) {
    const found = dataStore.pdos.find(p => p.index === dataStore.activePdoIndex)
    if (found) {
      // 跳过无效/保留 PDO
      const t = found.pdo_type.replace('SPR ', '').replace('EPR ', '')
      if (t !== 'Invalid' && t !== 'Reserved') return found
    }
  }

  // 兼容：旧格式文本解析（activePdo 字符串如 "Fixed 28V 5A"）
  const active = dataStore.activePdo
  if (!active || active === '--') return undefined

  const parts = active.split(' ')
  if (parts.length < 2) return undefined

  const typePart = parts.length >= 3
    ? parts.slice(0, -2).join(' ')
    : parts[0] ?? ''
  const voltToken = parts.length >= 3 ? parts[parts.length - 2] : parts[parts.length - 1]
  const voltPart = voltToken.replace(/V$/i, '')

  if (!typePart) return undefined

  const cleanType = (s: string) => s.replace(/^(SPR|EPR)\s+/i, '')
  const matchType = cleanType(typePart)
  const activeV = parseFloat(voltPart)

  const found = dataStore.pdos.find(p => {
    const pdoType = cleanType(p.pdo_type)
    if (pdoType === 'Invalid' || pdoType === 'Reserved') return false
    if (isNaN(activeV)) return pdoType.toUpperCase() === matchType.toUpperCase()
    if (p.voltage.includes('-')) {
      const [vMin, vMax] = p.voltage.split('-').map(parseFloat)
      if (!isNaN(vMin) && !isNaN(vMax)) {
        return pdoType.toUpperCase() === matchType.toUpperCase() && activeV >= vMin && activeV <= vMax
      }
    }
    const pdoV = parseFloat(p.voltage)
    if (!isNaN(pdoV)) {
      return pdoType.toUpperCase() === matchType.toUpperCase() && pdoV === activeV
    }
    return false
  })
  if (found) return found

  // 兼容旧 ObjPos 文本格式
  const m = active.match(/ObjPos:\s*(\d+)/i)
  if (m) return dataStore.pdos.find(p => p.index === parseInt(m[1]))

  return undefined
})
</script>

<template>
  <Teleport to="body">
    <div v-if="show" class="modal-bg" @click.self="$emit('close')">
      <div class="modal">
        <div class="modal-head">
          <span class="modal-title">档位信息</span>
          <button class="modal-x" @click="$emit('close')"><Icon icon="mdi:close" /></button>
        </div>
        <div class="modal-body">
          <!-- 当前使用的 PDO -->
          <div class="pdo-active-card" :class="activePdoMatch ? getTypeClass(activePdoMatch.pdo_type) : ''">
            <div class="pdo-active-title">当前使用</div>
            <template v-if="activePdoMatch">
              <div class="pdo-active-row">
                <span class="pdo-idx">{{ activePdoMatch.index }}</span>
                <span class="pdo-type-tag" :class="'pdo-tag-' + activePdoMatch.pdo_type.toLowerCase().replace(/\s/g, '-')">{{ shortType(activePdoMatch.pdo_type) }}</span>
                <span class="pdo-active-power">{{ calculatePower(activePdoMatch.voltage, activePdoMatch.current) }}</span>
              </div>
              <div class="pdo-active-detail">{{ activePdoMatch.voltage }}V / {{ formatCurrent(activePdoMatch.current) }}</div>
            </template>
            <div v-else class="pdo-active-value" :class="{ 'text-muted': dataStore.activePdo === '--' }">{{ dataStore.activePdo }}</div>
          </div>

          <!-- 充电头支持的档位列表 -->
          <div class="pdo-section-title">充电头支持的档位</div>
          <div class="pdo-grid" v-if="dataStore.pdos.length > 0">
            <div v-for="pdo in dataStore.pdos" :key="pdo.index" class="pdo-item" :class="[getTypeClass(pdo.pdo_type), { 'pdo-zero': pdo.raw === '0x00000000' }]">
              <div class="pdo-idx">{{ pdo.index }}</div>
              <div class="pdo-info">
                <div class="pdo-voltage">{{ pdo.voltage }}V / {{ formatCurrent(pdo.current) }}</div>
                <div class="pdo-type">{{ shortType(pdo.pdo_type) }}</div>
              </div>
              <div class="pdo-power">{{ calculatePower(pdo.voltage, pdo.current) }}</div>
            </div>
          </div>
          <div v-else class="pdo-grid-empty">--</div>
        </div>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.modal-bg { position: fixed; inset: 0; background: rgba(12,10,9,0.4); display: flex; align-items: center; justify-content: center; z-index: 1000; }
.modal { background: var(--surface-card); border-radius: var(--r-xl); width: 520px; max-width: 90vw; max-height: 70vh; display: flex; flex-direction: column; box-shadow: 0 24px 64px rgba(0,0,0,0.16); }
.modal-head { display: flex; justify-content: space-between; align-items: center; padding: var(--sp-4) var(--sp-5); border-bottom: 1px solid var(--hairline); }
.modal-title { font-size: 15px; font-weight: 600; color: var(--ink); }
.modal-x { width: 28px; height: 28px; border-radius: var(--r-sm); display: flex; align-items: center; justify-content: center; color: var(--muted); cursor: pointer; }
.modal-x:hover { background: var(--surface-hover); color: var(--ink); }
.modal-body { padding: var(--sp-4) var(--sp-5); overflow-y: auto; }

.pdo-grid { display: flex; flex-direction: column; gap: var(--sp-2); }
.pdo-grid-empty { text-align: center; padding: var(--sp-8); color: var(--muted-soft); }

/* 当前使用卡片 */
.pdo-active-card { padding: var(--sp-3); border-radius: var(--r-md); border: 1px solid var(--hairline); background: color-mix(in srgb, var(--semantic-success) 8%, transparent); margin-bottom: var(--sp-3); position: relative; overflow: hidden; }
.pdo-active-card::before { content: ''; position: absolute; left: 0; top: 0; bottom: 0; width: 4px; }
.pdo-active-card.pdo-fixed::before { background: var(--gradient-sky); }
.pdo-active-card.pdo-pps::before { background: var(--gradient-peach); }
.pdo-active-card.pdo-avs::before { background: var(--gradient-lavender); }
.pdo-active-card.pdo-batt::before { background: var(--gradient-mint); }
.pdo-active-card.pdo-var::before { background: var(--gradient-rose); }
.pdo-active-title { font-size: 11px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.3px; margin-bottom: 6px; }
.pdo-active-value { font-size: 13px; font-weight: 700; color: var(--ink); font-family: var(--font-mono); word-break: break-word; }
.pdo-active-row { display: flex; align-items: center; gap: var(--sp-2); }
.pdo-active-power { font-size: 18px; font-weight: 700; color: var(--color-power); font-family: var(--font-mono); margin-left: auto; }
.pdo-active-detail { font-size: 12px; color: var(--muted); font-family: var(--font-mono); margin-top: 4px; }

/* PDO 项 */
.pdo-item { display: flex; align-items: center; gap: var(--sp-3); padding: var(--sp-3); border-radius: var(--r-md); border: 1px solid var(--hairline); position: relative; overflow: hidden; }
.pdo-item::before { content: ''; position: absolute; left: 0; top: 0; bottom: 0; width: 4px; }
.pdo-fixed { background: linear-gradient(90deg, rgba(168,200,232,0.05), var(--surface-card)); }
.pdo-fixed::before { background: var(--gradient-sky); }
.pdo-pps { background: linear-gradient(90deg, rgba(244,197,168,0.05), var(--surface-card)); }
.pdo-pps::before { background: var(--gradient-peach); }
.pdo-avs { background: linear-gradient(90deg, rgba(200,184,224,0.05), var(--surface-card)); }
.pdo-avs::before { background: var(--gradient-lavender); }
.pdo-batt { background: linear-gradient(90deg, rgba(167,229,211,0.05), var(--surface-card)); }
.pdo-batt::before { background: var(--gradient-mint); }
.pdo-var { background: linear-gradient(90deg, rgba(232,184,196,0.05), var(--surface-card)); }
.pdo-var::before { background: var(--gradient-rose); }
.pdo-invalid { opacity: 0.4; }
.pdo-invalid::before { background: var(--muted-soft); }
.pdo-zero { opacity: 0.35; }
.pdo-zero::before { background: var(--muted-soft); }
.pdo-zero .pdo-voltage,
.pdo-zero .pdo-power { color: var(--muted-soft); }

.pdo-idx { width: 28px; height: 28px; border-radius: 50%; background: var(--canvas-soft); border: 1px solid var(--hairline); display: flex; align-items: center; justify-content: center; font-size: 12px; font-weight: 600; color: var(--muted); flex-shrink: 0; }
.pdo-info { flex: 1; min-width: 0; }
.pdo-voltage { font-size: 14px; font-weight: 600; color: var(--ink); font-family: var(--font-mono); }
.pdo-type { font-size: 11px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.3px; }
.pdo-power { font-size: 14px; font-weight: 700; color: var(--color-power); font-family: var(--font-mono); flex-shrink: 0; white-space: nowrap; }
.pdo-flags { display: flex; gap: 3px; }
.pdo-f { font-size: 10px; padding: 1px 5px; border-radius: 3px; background: rgba(0,0,0,0.04); color: var(--muted); }

.pdo-type-tag { font-size: 10px; font-weight: 600; padding: 1px 5px; border-radius: 3px; background: rgba(168,200,232,0.15); color: #2563eb; }
.pdo-tag-fixed { background: rgba(168,200,232,0.15); color: #2563eb; }
.pdo-tag-epr-fixed { background: rgba(251,191,36,0.14); color: #b45309; }
.pdo-tag-spr-pps { background: rgba(244,197,168,0.15); color: #b45309; }
.pdo-tag-epr-avs { background: rgba(200,184,224,0.15); color: #7c3aed; }
.pdo-tag-battery { background: rgba(167,229,211,0.15); color: #16a34a; }
.pdo-tag-variable { background: rgba(232,184,196,0.15); color: #db2777; }
.pdo-tag-invalid { background: rgba(156,163,175,0.12); color: var(--muted-soft); text-decoration: line-through; }
.pdo-tag-reserved { background: rgba(156,163,175,0.12); color: var(--muted-soft); }

.pdo-section-title { font-size: 11px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.3px; margin-top: 2px; }
.text-muted { color: var(--muted-soft) !important; }

[data-theme='dark'] .modal-bg { background: rgba(0,0,0,0.6); }
[data-theme='dark'] .modal { box-shadow: 0 24px 64px rgba(0,0,0,0.4); }
[data-theme='dark'] .pdo-item { border-color: var(--hairline); }
[data-theme='dark'] .pdo-fixed { background: linear-gradient(90deg, rgba(168,200,232,0.08), var(--surface-card)); }
[data-theme='dark'] .pdo-pps { background: linear-gradient(90deg, rgba(244,197,168,0.08), var(--surface-card)); }
[data-theme='dark'] .pdo-avs { background: linear-gradient(90deg, rgba(200,184,224,0.08), var(--surface-card)); }
[data-theme='dark'] .pdo-batt { background: linear-gradient(90deg, rgba(167,229,211,0.08), var(--surface-card)); }
[data-theme='dark'] .pdo-var { background: linear-gradient(90deg, rgba(232,184,196,0.08), var(--surface-card)); }
[data-theme='dark'] .pdo-idx { background: var(--surface-strong); border-color: var(--hairline-strong); }
[data-theme='dark'] .pdo-f { background: rgba(255,255,255,0.06); }
</style>
