<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{
  label: string
  value: string | number
  unit?: string
  variant?: 'voltage' | 'current' | 'power' | 'handshake' | 'default'
  clickable?: boolean
  active?: boolean
}>()

const emit = defineEmits<{
  click: []
}>()

const isActive = computed(() => props.clickable ? (props.active ?? true) : true)

function getColor(variant?: string): string {
  const map: Record<string, string> = {
    voltage: 'var(--color-voltage)',
    current: 'var(--color-current)',
    power: 'var(--color-power)',
  }
  return map[variant ?? ''] ?? 'var(--ink)'
}

/** 从 handshake 字符串拆分为类型标签 + 数据
 *  支持多词类型: "EPR Fixed 28V 5A" → type="EPR Fixed" data="28V 5A"
 *                 "Fixed 5V 3A"      → type="Fixed"     data="5V 3A" */
const handshakeParts = computed(() => {
  if (props.variant !== 'handshake') return null
  const str = String(props.value).trim()
  if (!str || str === '--') return { type: '', data: '--', typeClass: '' }
  const parts = str.split(' ')
  // 找到电压部分（以 'V' 结尾或为 '--' 的 token）来分割类型和数据
  const voltIdx = parts.findIndex(p => p.endsWith('V') || p === '--')
  if (voltIdx > 0) {
    const type = parts.slice(0, voltIdx).join(' ')
    const data = parts.slice(voltIdx).join(' ')
    return { type, data, typeClass: getTypeClass(type) }
  }
  // fallback: 无法识别电压 token，按第一个空格分割
  const spaceIdx = str.indexOf(' ')
  if (spaceIdx === -1) return { type: str, data: '', typeClass: '' }
  return { type: str.slice(0, spaceIdx), data: str.slice(spaceIdx + 1), typeClass: getTypeClass(str.slice(0, spaceIdx)) }
})

function getTypeClass(type: string): string {
  const t = type.toUpperCase()
  // EPR Fixed → 琥珀色；EPR AVS → 紫色（与 PdoModal 档位颜色一致）
  if (t.includes('EPR') && (t.includes('FIX') || t.includes('FIXED'))) return 'badge-epr-fixed'
  if (t.includes('PPS')) return 'badge-pps'
  if (t.includes('AVS')) return 'badge-avs'
  if (t.includes('FIX')) return 'badge-fixed'
  if (t.includes('BATT')) return 'badge-batt'
  if (t.includes('VAR')) return 'badge-var'
  return 'badge-other'
}

/** 每种 PDO 类型对应的文字颜色（引用统一主题变量） */
function getTypeColor(typeClass: string): string {
  const map: Record<string, string> = {
    'badge-fixed': 'var(--pdo-fixed-fg)',
    'badge-epr-fixed': 'var(--pdo-epr-fixed-fg)',
    'badge-pps': 'var(--pdo-pps-fg)',
    'badge-avs': 'var(--pdo-avs-fg)',
    'badge-batt': 'var(--pdo-batt-fg)',
    'badge-var': 'var(--pdo-var-fg)',
  }
  return map[typeClass] ?? 'var(--ink)'
}

function onClick() {
  if (props.clickable) emit('click')
}
</script>

<template>
  <div
    class="mc"
    :class="[
      variant ? 'mc--' + variant : '',
      {
        'mc--handshake': variant === 'handshake',
        'mc--clickable': clickable,
        'mc--inactive': clickable && !isActive,
      },
    ]"
    @click="onClick"
  >
    <span v-if="variant && variant !== 'default'" class="mc-rail" aria-hidden="true"></span>
    <template v-if="variant === 'handshake' && handshakeParts">
      <div class="mc-head">
        <span class="mc-label">{{ label }}</span>
        <span v-if="handshakeParts.type" class="mc-badge" :class="handshakeParts.typeClass">{{ handshakeParts.type }}</span>
      </div>
      <div
        class="mc-data mono"
        :class="{ 'text-muted': handshakeParts.data === '--' }"
        :style="{ color: handshakeParts.data !== '--' ? getTypeColor(handshakeParts.typeClass) : undefined }"
      >
        {{ handshakeParts.data }}
      </div>
    </template>
    <template v-else>
      <div class="mc-head">
        <span class="mc-label">{{ label }}</span>
        <span v-if="clickable" class="mc-state-dot" :class="{ 'mc-state-dot--off': !isActive }" aria-hidden="true"></span>
      </div>
      <div class="mc-value-row mono" :style="{ color: isActive ? getColor(variant) : 'var(--muted-soft)' }">
        <span class="mc-value">{{ value }}</span>
        <span class="mc-unit" v-if="unit">{{ unit }}</span>
      </div>
    </template>
  </div>
</template>

<style scoped>
.mc {
  position: relative;
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-lg);
  padding: 10px 12px 10px 14px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 5px;
  min-height: 62px;
  overflow: hidden;
  user-select: none;
  box-shadow: var(--shadow-card);
  transition: border-color 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              opacity 0.16s ease,
              background 0.16s ease;
}

/* 左侧 2px 通道指示线（精密仪表风格，无色框架中的微弱数据锚点） */
.mc-rail {
  position: absolute;
  left: 0;
  top: 10px;
  bottom: 10px;
  width: 2.5px;
  border-radius: 0 2px 2px 0;
  background: var(--hairline-strong);
  transition: background 0.18s ease, opacity 0.18s ease, transform 0.18s ease;
}
.mc--voltage .mc-rail { background: var(--color-voltage); }
.mc--current .mc-rail { background: var(--color-current); }
.mc--power .mc-rail   { background: var(--color-power); }
.mc--handshake .mc-rail { background: var(--color-handshake); }

/* 可点击卡片微动效 */
.mc--clickable {
  cursor: pointer;
}
.mc--clickable:hover {
  border-color: var(--hairline-strong);
  box-shadow: var(--shadow-hover);
  transform: translateY(-1px);
}
.mc--clickable:active {
  transform: translateY(0) scale(0.985);
}

/* 已隐藏通道状态 */
.mc--inactive {
  opacity: 0.48;
  background: var(--canvas-soft);
  border-style: dashed;
}
.mc--inactive .mc-rail {
  opacity: 0;
  transform: scaleY(0.4);
}
.mc--inactive:hover {
  opacity: 0.78;
  border-style: solid;
}

.mc-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

.mc-label {
  font-size: 10px;
  font-weight: 600;
  color: var(--muted);
  letter-spacing: 0.35px;
  line-height: 1.2;
}

/* 通道启用指示点 */
.mc-state-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  flex-shrink: 0;
  transition: background 0.16s ease, transform 0.16s ease, opacity 0.16s ease;
}
.mc--voltage .mc-state-dot { background: var(--color-voltage); }
.mc--current .mc-state-dot { background: var(--color-current); }
.mc--power .mc-state-dot   { background: var(--color-power); }
.mc-state-dot--off {
  background: var(--muted-soft) !important;
  opacity: 0.4;
  transform: scale(0.75);
}

.mc-value-row {
  display: flex;
  align-items: baseline;
  gap: 3px;
  min-width: 0;
  transition: color 0.16s ease;
}

.mc-value {
  font-size: 22px;
  font-weight: 700;
  line-height: 1.1;
  letter-spacing: -0.02em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.mc-unit {
  font-size: 11px;
  font-weight: 500;
  color: var(--muted);
  flex-shrink: 0;
}

/* 协议卡片 */
.mc--handshake .mc-data {
  font-size: 13px;
  font-weight: 700;
  line-height: 1.25;
  color: var(--ink);
  letter-spacing: -0.01em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* 类型徽标 */
.mc-badge {
  font-size: 9px;
  font-weight: 700;
  padding: 1px 6px;
  border-radius: var(--r-pill);
  letter-spacing: 0.2px;
  line-height: 1.45;
  flex-shrink: 0;
  transition: background 0.16s ease, color 0.16s ease;
}
.badge-fixed      { background: var(--pdo-fixed-bg); color: var(--pdo-fixed-fg); }
.badge-epr-fixed  { background: var(--pdo-epr-fixed-bg); color: var(--pdo-epr-fixed-fg); }
.badge-pps        { background: var(--pdo-pps-bg); color: var(--pdo-pps-fg); }
.badge-avs        { background: var(--pdo-avs-bg); color: var(--pdo-avs-fg); }
.badge-batt       { background: var(--pdo-batt-bg); color: var(--pdo-batt-fg); }
.badge-var        { background: var(--pdo-var-bg); color: var(--pdo-var-fg); }
.badge-other      { background: var(--surface-strong); color: var(--muted); }

.text-muted { color: var(--muted-soft) !important; }
</style>
