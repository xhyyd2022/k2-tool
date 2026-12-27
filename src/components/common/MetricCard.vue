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
    <template v-if="variant === 'handshake' && handshakeParts">
      <div class="mc-head">
        <div class="mc-label">{{ label }}</div>
        <span v-if="handshakeParts.type" class="mc-badge" :class="handshakeParts.typeClass">{{ handshakeParts.type }}</span>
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
  padding: 9px 11px;
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-height: 54px;
  overflow: hidden;
  user-select: none;
  box-shadow: var(--shadow-card);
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
  opacity: 0.8;
  border-style: solid;
}

.mc-label {
  font-size: 10px;
  font-weight: 600;
  color: var(--muted);
  letter-spacing: 0.4px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

/* 可见性指示点 */
.mc-eye {
  font-size: 8px;
  transition: color 0.15s;
  flex-shrink: 0;
  line-height: 1;
}
.mc--voltage .mc-eye { color: var(--color-voltage); }
.mc--current .mc-eye { color: var(--color-current); }
.mc--power .mc-eye   { color: var(--color-power); }
.mc-eye--off {
  color: var(--muted-soft) !important;
  opacity: 0.6;
}

.mc-value {
  font-size: 20px;
  font-weight: 700;
  line-height: 1.15;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  transition: color 0.15s;
}

.mc-unit {
  font-size: 11px;
  font-weight: 500;
  color: var(--muted);
  margin-left: 2px;
}

/* 协议卡片 */
.mc--handshake { gap: 4px; justify-content: space-between; }
.mc--handshake .mc-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 4px;
}
.mc--handshake .mc-data {
  font-size: 13px;
  font-weight: 700;
  line-height: 1.25;
  color: var(--ink);
}

/* 类型徽标（统一使用 CSS 语义变量，亮暗双主题高对比） */
.mc-badge {
  font-size: 9px;
  font-weight: 700;
  padding: 1px 5px;
  border-radius: var(--r-xs);
  letter-spacing: 0.2px;
  line-height: 1.4;
  flex-shrink: 0;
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
