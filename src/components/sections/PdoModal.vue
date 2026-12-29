<script setup lang="ts">
import { computed } from 'vue'
import { Icon } from '@iconify/vue'
import { useDataStore } from '@/stores'
import { lookupVendor } from '@/utils/vendorDb'

defineProps<{ show: boolean }>()
defineEmits<{ close: [] }>()

const dataStore = useDataStore()
const sourceVendor = computed(() => lookupVendor(dataStore.sourceInfo.vid))
const hasSourceInfo = computed(() => dataStore.sourceInfo.vid !== '--' || dataStore.sourceInfo.pid !== '--')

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

/** 格式化电流显示：缺失显示 --，watt-based 不加 A 后缀 */
function formatCurrent(current: string): string {
  if (!current || current === '-') return '--'
  return current.includes('W') ? current : current + 'A'
}

/** 根据 PDO 类型返回样式类名 */
function getTypeClass(t: string): string {
  if (t.includes('EPR Fixed')) return 'pdo-epr-fixed'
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

/** 直接通过后端/解析器提供的 ObjPos 索引匹配当前使用的 PDO */
const activePdoMatch = computed(() => {
  if (dataStore.pdos.length === 0 || dataStore.activePdoIndex === null) return undefined
  const found = dataStore.pdos.find(p => p.index === dataStore.activePdoIndex)
  if (!found) return undefined
  const t = found.pdo_type.replace('SPR ', '').replace('EPR ', '')
  return (t !== 'Invalid' && t !== 'Reserved') ? found : undefined
})
</script>

<template>
  <Teleport to="body">
    <Transition name="pdo-modal">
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
                  <div class="pdo-active-meta">
                    <span class="pdo-type-tag" :class="'pdo-tag-' + activePdoMatch.pdo_type.toLowerCase().replace(/\s/g, '-')">{{ shortType(activePdoMatch.pdo_type) }}</span>
                    <div class="pdo-active-detail mono">{{ activePdoMatch.voltage === '-' ? '--' : activePdoMatch.voltage + 'V' }} / {{ formatCurrent(activePdoMatch.current) }}</div>
                  </div>
                  <span class="pdo-active-power mono">{{ calculatePower(activePdoMatch.voltage, activePdoMatch.current) }}</span>
                </div>
              </template>
              <div v-else-if="dataStore.activePdo === '--'" class="pdo-active-empty">
                <Icon icon="mdi:minus-circle-outline" class="pdo-active-empty-icon" />
                <span>尚未协商档位</span>
              </div>
              <div v-else class="pdo-active-value mono">{{ dataStore.activePdo }}</div>
            </div>

            <!-- 充电头厂商信息（支持时展示） -->
            <div v-if="hasSourceInfo" class="source-strip mono">
              <span class="src-label">充电头</span>
              <span class="src-vendor">{{ sourceVendor !== '--' ? sourceVendor : dataStore.sourceInfo.vid }}</span>
              <span v-if="dataStore.sourceInfo.pid !== '--'" class="src-meta">PID {{ dataStore.sourceInfo.pid }}</span>
              <span v-if="dataStore.sourceInfo.product_type !== '--' && dataStore.sourceInfo.product_type !== 'Not a UFP/Cable'" class="src-meta">{{ dataStore.sourceInfo.product_type }}</span>
            </div>

            <!-- 充电头支持的档位列表 -->
            <div class="pdo-section-title">充电头支持的档位</div>
            <div v-if="dataStore.pdos.length > 0" class="pdo-grid">
              <div v-for="pdo in dataStore.pdos" :key="pdo.index" class="pdo-item" :class="[getTypeClass(pdo.pdo_type), { 'pdo-zero': pdo.raw === '0x00000000' }]">
                <div class="pdo-idx">{{ pdo.index }}</div>
                <div class="pdo-info">
                  <div class="pdo-voltage mono">{{ pdo.voltage === '-' ? '--' : pdo.voltage + 'V' }} / {{ formatCurrent(pdo.current) }}</div>
                  <div class="pdo-type-row">
                    <span class="pdo-type">{{ shortType(pdo.pdo_type) }}</span>
                    <span v-for="f in pdo.flags.slice(0, 4)" :key="f" class="pdo-f">{{ f }}</span>
                  </div>
                  <div class="pdo-sub mono">
                    <span>{{ pdo.raw }}</span>
                    <span v-if="pdo.peak_current"> · {{ pdo.peak_current }}</span>
                  </div>
                </div>
                <div class="pdo-power mono">{{ pdo.max_power ? `${Math.round(pdo.max_power)}W` : calculatePower(pdo.voltage, pdo.current) }}</div>
              </div>
            </div>
            <div v-else class="pdo-grid-empty">
              <div class="empty-icon-wrap">
                <Icon icon="mdi:lightning-bolt-outline" class="empty-icon" />
              </div>
              <div class="empty-title">暂无档位信息</div>
              <div class="empty-hint">连接设备并完成 PD 握手后自动显示</div>
            </div>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.modal-bg {
  position: fixed; inset: 0;
  background: rgba(9, 9, 11, 0.38);
  backdrop-filter: blur(2px);
  display: flex; align-items: center; justify-content: center; z-index: 1000;
}
.modal {
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-xl);
  width: 520px; max-width: 90vw; max-height: 70vh;
  display: flex; flex-direction: column; overflow: hidden;
  box-shadow: 0 24px 64px rgba(0, 0, 0, 0.16);
}
.modal-head { display: flex; justify-content: space-between; align-items: center; padding: var(--sp-4) var(--sp-5); border-bottom: 1px solid var(--hairline); }
.modal-title { font-size: 15px; font-weight: 600; color: var(--ink); line-height: 1.3; }
.modal-x {
  width: 28px; height: 28px; border-radius: var(--r-sm);
  display: flex; align-items: center; justify-content: center;
  font-size: 16px;
  color: var(--muted); cursor: pointer;
  transition: background 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.modal-x:hover { background: var(--surface-hover); color: var(--ink); }
.modal-x:active { transform: scale(0.92); }
.modal-body { padding: var(--sp-4) var(--sp-5); overflow-y: auto; }

/* 弹窗淡入缩放过渡 */
.pdo-modal-enter-active,
.pdo-modal-leave-active {
  transition: opacity 0.17s cubic-bezier(0.22, 1, 0.36, 1);
}
.pdo-modal-enter-active .modal,
.pdo-modal-leave-active .modal {
  transition: transform 0.17s cubic-bezier(0.22, 1, 0.36, 1),
              opacity 0.17s cubic-bezier(0.22, 1, 0.36, 1);
}
.pdo-modal-leave-active,
.pdo-modal-leave-active .modal {
  transition-duration: 0.14s;
}
.pdo-modal-enter-from,
.pdo-modal-leave-to {
  opacity: 0;
}
.pdo-modal-enter-from .modal,
.pdo-modal-leave-to .modal {
  opacity: 0;
  transform: translateY(6px) scale(0.97);
}

.pdo-grid { display: flex; flex-direction: column; gap: var(--sp-2); }
.pdo-grid-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  padding: var(--sp-6) var(--sp-4);
  border-radius: var(--r-md);
  border: 1px dashed var(--hairline-strong);
  background: var(--canvas-soft);
}
.empty-icon-wrap {
  width: 40px;
  height: 40px;
  border-radius: var(--r-lg);
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  display: flex;
  align-items: center;
  justify-content: center;
  margin-bottom: var(--sp-2);
}
.empty-icon { font-size: 20px; color: var(--muted-soft); }
.empty-title { font-size: 13px; font-weight: 600; color: var(--body-strong); line-height: 1.4; }
.empty-hint { font-size: 12px; color: var(--muted-soft); margin-top: 2px; line-height: 1.45; }

/* 当前使用卡片（无色底板 + 左侧类型指示线） */
.pdo-active-card {
  padding: var(--sp-3) var(--sp-3) var(--sp-3) calc(var(--sp-3) + 3px);
  border-radius: var(--r-md);
  border: 1px solid var(--hairline);
  background: var(--canvas-soft);
  margin-bottom: var(--sp-3);
  position: relative;
  overflow: hidden;
  transition: border-color 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.pdo-active-card:hover { border-color: var(--hairline-strong); box-shadow: var(--shadow-card); }
.pdo-active-card::before { content: ''; position: absolute; left: 0; top: 8px; bottom: 8px; width: 3px; border-radius: 0 2px 2px 0; background: var(--hairline-strong); }
.pdo-active-card.pdo-fixed::before { background: var(--gradient-sky); }
.pdo-active-card.pdo-epr-fixed::before { background: var(--pdo-epr-fixed-fg); }
.pdo-active-card.pdo-pps::before { background: var(--gradient-peach); }
.pdo-active-card.pdo-avs::before { background: var(--gradient-lavender); }
.pdo-active-card.pdo-batt::before { background: var(--gradient-mint); }
.pdo-active-card.pdo-var::before { background: var(--gradient-rose); }
.pdo-active-title { font-size: 10px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.35px; line-height: 1.2; margin-bottom: 8px; }
.pdo-active-value { font-size: 13px; font-weight: 700; color: var(--ink); word-break: break-word; line-height: 1.35; }
.pdo-active-empty {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  font-weight: 500;
  color: var(--muted-soft);
  line-height: 1.35;
}
.pdo-active-empty-icon { font-size: 14px; color: var(--muted-soft); flex-shrink: 0; }
.pdo-active-row { display: flex; align-items: center; gap: var(--sp-3); }
.pdo-active-meta { display: flex; flex-direction: column; align-items: flex-start; gap: 3px; min-width: 0; flex: 1; }
.pdo-active-power { font-size: 18px; font-weight: 700; line-height: 1; color: var(--color-power); margin-left: auto; flex-shrink: 0; white-space: nowrap; }
.pdo-active-detail { font-size: 12px; font-weight: 500; line-height: 1.3; color: var(--muted); }

/* PDO 项（无色底板 + 左侧类型指示线 + 悬停抬升） */
.pdo-item {
  display: flex; align-items: center; gap: var(--sp-3);
  padding: var(--sp-3) var(--sp-3) var(--sp-3) calc(var(--sp-3) + 3px);
  border-radius: var(--r-md);
  border: 1px solid var(--hairline);
  background: var(--surface-card);
  position: relative;
  overflow: hidden;
  transition: border-color 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.pdo-item:hover {
  border-color: var(--hairline-strong);
  box-shadow: var(--shadow-hover);
  transform: translateY(-1px);
}
.pdo-item::before { content: ''; position: absolute; left: 0; top: 8px; bottom: 8px; width: 3px; border-radius: 0 2px 2px 0; background: var(--hairline-strong); }
.pdo-fixed::before { background: var(--gradient-sky); }
.pdo-epr-fixed::before { background: var(--pdo-epr-fixed-fg); }
.pdo-pps::before { background: var(--gradient-peach); }
.pdo-avs::before { background: var(--gradient-lavender); }
.pdo-batt::before { background: var(--gradient-mint); }
.pdo-var::before { background: var(--gradient-rose); }
.pdo-invalid { opacity: 0.45; }
.pdo-invalid::before { background: var(--muted-soft); }
.pdo-zero { opacity: 0.38; }
.pdo-zero::before { background: var(--muted-soft); }
.pdo-invalid:hover,
.pdo-zero:hover {
  transform: none;
  box-shadow: none;
  border-color: var(--hairline);
}
.pdo-zero .pdo-voltage,
.pdo-zero .pdo-power { color: var(--muted-soft); }

.pdo-idx {
  width: 28px; height: 28px; border-radius: 50%;
  background: var(--canvas-soft); border: 1px solid var(--hairline);
  display: flex; align-items: center; justify-content: center;
  font-size: 12px; font-weight: 600; line-height: 1;
  font-family: var(--font-mono); font-variant-numeric: tabular-nums;
  color: var(--muted); flex-shrink: 0;
}
.pdo-info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
.pdo-voltage { font-size: 14px; font-weight: 600; line-height: 1.25; color: var(--ink); }
.pdo-type-row { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; }
.pdo-type {
  display: inline-flex; align-items: center;
  font-size: 9px; font-weight: 600; line-height: 1.3;
  padding: 1px 5px; border-radius: var(--r-xs);
  background: var(--surface-strong); border: 1px solid var(--hairline);
  color: var(--body-strong); text-transform: uppercase; letter-spacing: 0.3px;
}
.pdo-sub { font-size: 10px; line-height: 1.3; color: var(--muted-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.pdo-power {
  font-size: 14px; font-weight: 700; line-height: 1;
  color: var(--color-power); flex-shrink: 0; white-space: nowrap;
  min-width: 48px; text-align: right;
}
.pdo-f {
  display: inline-flex; align-items: center;
  font-size: 9px; font-weight: 600; line-height: 1.3;
  padding: 1px 5px; border-radius: var(--r-xs);
  background: var(--canvas-soft); border: 1px solid var(--hairline-soft);
  color: var(--muted);
}

.pdo-type-tag {
  display: inline-flex; align-items: center;
  font-size: 10px; font-weight: 600; line-height: 1.3;
  padding: 1px 6px; border-radius: var(--r-xs);
  background: var(--pdo-fixed-bg); color: var(--pdo-fixed-fg);
  letter-spacing: 0.25px;
}
.pdo-tag-fixed { background: var(--pdo-fixed-bg); color: var(--pdo-fixed-fg); }
.pdo-tag-epr-fixed { background: var(--pdo-epr-fixed-bg); color: var(--pdo-epr-fixed-fg); }
.pdo-tag-spr-pps { background: var(--pdo-pps-bg); color: var(--pdo-pps-fg); }
.pdo-tag-spr-avs { background: var(--pdo-avs-bg); color: var(--pdo-avs-fg); }
.pdo-tag-epr-avs { background: var(--pdo-avs-bg); color: var(--pdo-avs-fg); }
.pdo-tag-battery { background: var(--pdo-batt-bg); color: var(--pdo-batt-fg); }
.pdo-tag-variable { background: var(--pdo-var-bg); color: var(--pdo-var-fg); }
.pdo-tag-invalid { background: var(--surface-strong); color: var(--muted-soft); text-decoration: line-through; }
.pdo-tag-reserved { background: var(--surface-strong); color: var(--muted-soft); }

.source-strip {
  display: flex; flex-wrap: wrap; align-items: center; gap: 6px;
  padding: var(--sp-2) var(--sp-3); margin-bottom: var(--sp-3);
  border-radius: var(--r-md); background: var(--canvas-soft);
  border: 1px solid var(--hairline); font-size: 11px; line-height: 1.35; color: var(--body);
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.source-strip:hover { border-color: var(--hairline-strong); }
.src-label { font-size: 10px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.35px; }
.src-vendor { font-weight: 600; color: var(--ink); }
.src-meta {
  display: inline-flex; align-items: center;
  font-size: 10px; line-height: 1.3; color: var(--muted);
  padding: 1px 5px; border-radius: var(--r-xs);
  background: var(--surface-card); border: 1px solid var(--hairline-soft);
}
.pdo-section-title { font-size: 10px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.35px; line-height: 1.2; margin: 2px 0 var(--sp-2); }

[data-theme='dark'] .modal-bg { background: rgba(0, 0, 0, 0.62); }
[data-theme='dark'] .modal { box-shadow: 0 24px 64px rgba(0, 0, 0, 0.45); }
[data-theme='dark'] .pdo-idx { background: var(--surface-strong); border-color: var(--hairline-strong); }
[data-theme='dark'] .pdo-type { background: var(--surface-strong); border-color: var(--hairline-strong); }
[data-theme='dark'] .pdo-f { background: rgba(255, 255, 255, 0.05); border-color: var(--hairline); }
[data-theme='dark'] .src-meta { background: rgba(255, 255, 255, 0.05); border-color: var(--hairline); }
[data-theme='dark'] .empty-icon-wrap { background: var(--surface-strong); border-color: var(--hairline-strong); }
</style>
