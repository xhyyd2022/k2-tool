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
  const str = String(props.value)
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

/** 每种 PDO 类型对应的文字颜色（与 PdoModal 档位标签颜色一致） */
function getTypeColor(typeClass: string): string {
  const map: Record<string, string> = {
    'badge-fixed': '#2563eb',       // Fixed — 蓝
    'badge-epr-fixed': '#b45309',   // EPR Fixed — 琥珀
    'badge-pps': '#b45309',         // PPS — 橙
    'badge-avs': '#7c3aed',         // AVS — 紫
    'badge-batt': '#16a34a',        // Battery — 绿
    'badge-var': '#db2777',         // Variable — 玫红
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
    :class="{
      'mc--handshake': variant === 'handshake',
      'mc--clickable': clickable,
      'mc--inactive': clickable && !isActive,
    }"
    @click="onClick"
  >
    <template v-if="variant === 'handshake' && handshakeParts">
      <div class="mc-head">
        <div class="mc-label">{{ label }}</div>
        <span class="mc-badge" :class="handshakeParts.typeClass">{{ handshakeParts.type }}</span>
      </div>
      <div class="mc-data mono" :class="{ 'text-muted': handshakeParts.data === '--' }" :style="{ color: handshakeParts.data !== '--' ? getTypeColor(handshakeParts.typeClass) : undefined }">{{ handshakeParts.data }}</div>
    </template>
    <template v-else>
      <div class="mc-label">
        {{ label }}
        <span v-if="clickable" class="mc-eye" :class="{ 'mc-eye--off': !isActive }">
          {{ isActive ? '●' : '○' }}
        </span>
      </div>
      <div class="mc-value mono" :style="{ color: isActive ? getColor(variant) : 'var(--muted-soft)' }">
        {{ value }}
        <span class="mc-unit" v-if="unit">{{ unit }}</span>
      </div>
    </template>
  </div>
</template>

<style scoped>
.mc {
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-lg);
  padding: var(--sp-3) var(--sp-4);
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-height: 52px;
  overflow: hidden;
  user-select: none;
}

/* 可点击卡片 */
.mc--clickable {
  cursor: pointer;
  transition: border-color 0.15s, background 0.15s, opacity 0.15s;
}
.mc--clickable:hover {
  border-color: var(--hairline-strong);
  background: var(--surface-hover);
}
.mc--clickable:active {
  background: var(--surface-strong);
}

/* 已隐藏状态 */
.mc--inactive {
  opacity: 0.55;
  border-style: dashed;
}
.mc--inactive:hover {
  opacity: 0.75;
  border-style: solid;
}

.mc-label {
  font-size: 11px;
  font-weight: 600;
  color: var(--muted);
  letter-spacing: 0.5px;
  text-transform: uppercase;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

/* 可见性指示点 */
.mc-eye {
  font-size: 8px;
  color: var(--muted-soft);
  transition: color 0.15s;
  flex-shrink: 0;
  line-height: 1;
}
.mc-eye--off {
  color: var(--muted-soft);
  opacity: 0.5;
}
.mc--clickable:hover .mc-eye {
  color: var(--muted);
}

.mc-value {
  font-size: var(--text-2xl);
  font-weight: 700;
  line-height: 1.1;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  transition: color 0.15s;
}

.mc-unit {
  font-size: var(--text-sm);
  font-weight: 400;
  color: var(--muted);
  margin-left: 2px;
}

/* 协议卡片 */
.mc--handshake { gap: 4px; }
.mc--handshake .mc-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.mc--handshake .mc-label {
  /* keeps default style */
}
.mc--handshake .mc-data {
  font-size: 13px;
  font-weight: 700;
  line-height: 1.2;
  color: var(--ink);
}

/* 类型徽标 */
.mc-badge {
  font-size: 9px;
  font-weight: 700;
  padding: 1px 5px;
  border-radius: var(--r-xs);
  letter-spacing: 0.3px;
  line-height: 1.4;
  flex-shrink: 0;
}
.badge-fixed      { background: rgba(168,200,232,0.18); color: #2563eb; }
.badge-epr-fixed  { background: rgba(251,191,36,0.16); color: #b45309; }
.badge-pps        { background: rgba(244,197,168,0.18); color: #b45309; }
.badge-avs        { background: rgba(200,184,224,0.18); color: #7c3aed; }
.badge-batt       { background: rgba(167,229,211,0.18); color: #16a34a; }
.badge-var        { background: rgba(232,184,196,0.18); color: #db2777; }
.badge-other      { background: rgba(0,0,0,0.06); color: var(--muted); }

.text-muted { color: var(--muted-soft) !important; }

[data-theme='dark'] .badge-fixed      { background: rgba(168,200,232,0.14); }
[data-theme='dark'] .badge-epr-fixed  { background: rgba(251,191,36,0.12); }
[data-theme='dark'] .badge-pps        { background: rgba(244,197,168,0.14); }
[data-theme='dark'] .badge-avs        { background: rgba(200,184,224,0.14); }
[data-theme='dark'] .badge-batt       { background: rgba(167,229,211,0.14); }
[data-theme='dark'] .badge-var        { background: rgba(232,184,196,0.14); }
[data-theme='dark'] .badge-other      { background: rgba(255,255,255,0.08); }
</style>
