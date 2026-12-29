<script setup lang="ts">
import { Icon } from '@iconify/vue'

defineProps<{
  packets: { index: number; time: string; name: string; raw: string; sop?: string; power_role?: string; data_role?: string }[]
  selected?: number | null
  sortOrder?: 'asc' | 'desc'
  hasFilter?: boolean
}>()

const emit = defineEmits<{
  select: [index: number]
  toggleSort: []
  toggleFilter: []
  toggleRole: []
}>()

/** 格式化原始 hex：每字节用空格分隔 */
function formatRawHex(raw: string): string {
  const clean = raw.replace(/\s/g, '').replace(/^0x/i, '')
  return clean.replace(/(.{2})/g, '$1 ').trim()
}

function getRowClass(name: string): string {
  const m: Record<string, string> = {
    'Source_Capabilities': 'r-cap', 'Sink_Capabilities': 'r-cap',
    'EPR_Source_Capabilities': 'r-cap', 'EPR_Sink_Capabilities': 'r-cap',
    'Source_Capabilities_Extended': 'r-ext', 'Sink_Capabilities_Extended': 'r-ext',
    'Manufacturer_Info': 'r-ext', 'Source_Info': 'r-ext',
    'Request': 'r-req', 'EPR_Request': 'r-req',
    'Accept': 'r-accept', 'Reject': 'r-reject', 'Not_Supported': 'r-reject',
    'PS_RDY': 'r-psrdy', 'Wait': 'r-wait',
    'Soft_Reset': 'r-reset', 'Hard_Reset': 'r-reset',
    'Data_Reset': 'r-reset', 'FR_Swap': 'r-wait',
    'Alert': 'r-alert', 'GoodCRC': 'r-crc',
    'Vendor_Defined': 'r-vdm', 'Vendor_Defined_Extended': 'r-vdm',
    'Enter_USB': 'r-vdm', 'EPR_Mode': 'r-ext',
  }
  return m[name] ?? ''
}

function getRoleClass(role: string): string {
  if (role === 'Source' || role === 'DFP') return 'role-src'
  if (role === 'Sink' || role === 'UFP') return 'role-snk'
  if (role === 'Cable/VPD' || role === 'DFP/UFP') return 'role-cable'
  return ''
}
</script>

<template>
  <div class="pkt">
    <div class="pkt-head">
      <span class="c-idx">#</span>
      <span class="c-time" @click="emit('toggleSort')">
        时间
        <Icon :icon="sortOrder === 'asc' ? 'mdi:arrow-up' : 'mdi:arrow-down'" class="sort-icon" />
      </span>
      <span class="c-sop">SOP</span>
      <span class="c-msg c-msg-head" :class="{ 'c-msg--active': hasFilter }" @click="emit('toggleFilter')">
        <span>消息类型</span>
        <Icon icon="mdi:filter-variant" class="filter-icon" />
        <span v-if="hasFilter" class="filter-dot" aria-label="已启用筛选"></span>
      </span>
      <span class="c-power-role">电源角色</span>
      <span class="c-data-role">数据角色</span>
      <span class="c-raw">原始数据</span>
    </div>
    <div class="pkt-body">
      <div
        v-for="pkt in packets" :key="pkt.index"
        class="pkt-row" :class="[getRowClass(pkt.name), { 'pkt-sel': selected === pkt.index }]"
        @click="emit('select', pkt.index)"
      >
        <span class="c-idx mono">{{ pkt.index }}</span>
        <span class="c-time mono">{{ pkt.time }}</span>
        <span class="c-sop"><span class="sop-tag" :class="{ 'sop-sopp': pkt.sop === 'SOP\'', 'sop-soppp': pkt.sop === 'SOP\'\'' }">{{ pkt.sop || 'SOP' }}</span></span>
        <span class="c-msg" :title="pkt.name">{{ pkt.name }}</span>
        <span class="c-power-role">
          <span v-if="pkt.power_role" class="role-tag" :class="getRoleClass(pkt.power_role)">{{ pkt.power_role }}</span>
        </span>
        <span class="c-data-role">
          <span v-if="pkt.data_role && pkt.data_role !== '-' && pkt.data_role !== '--'" class="role-tag" :class="pkt.data_role === 'DFP' ? 'role-src' : 'role-snk'">{{ pkt.data_role }}</span>
          <span v-else-if="pkt.data_role === '-' || pkt.data_role === '--'" class="role-tag role-na">--</span>
        </span>
        <span class="c-raw mono" :title="pkt.raw">{{ formatRawHex(pkt.raw) }}</span>
      </div>
      <div v-if="packets.length === 0" class="pkt-empty">
        <div class="pkt-empty-icon">
          <Icon icon="mdi:file-document-outline" />
        </div>
        <div class="pkt-empty-title">暂无 PD 报文</div>
        <div class="pkt-empty-desc">连接设备或导入 CSV 后开始查看</div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.pkt { display: flex; flex-direction: column; height: 100%; font-size: 12px; }

.pkt-head {
  display: grid; grid-template-columns: 42px 66px 40px minmax(150px, 1.5fr) 62px 46px minmax(64px, 1fr);
  gap: 5px; padding: 6px 10px;
  background: var(--canvas-soft); border-radius: var(--r-sm);
  border: 1px solid var(--hairline-soft);
  font-size: 10px; font-weight: 600; color: var(--muted);
  letter-spacing: 0.2px;
  flex-shrink: 0; position: sticky; top: 0; z-index: 2;
}

.c-time, .pkt-head .c-msg-head {
  cursor: pointer; display: flex; align-items: center; gap: 3px;
  font-weight: 600; color: var(--muted);
  transition: color 0.12s ease;
}
.c-time:hover, .pkt-head .c-msg-head:hover { color: var(--ink); }
.pkt-head .c-msg--active { color: var(--ink); }
.sort-icon, .filter-icon { font-size: 12px; opacity: 0.7; flex-shrink: 0; transition: opacity 0.12s ease; }
.c-time:hover .sort-icon, .pkt-head .c-msg-head:hover .filter-icon, .pkt-head .c-msg--active .filter-icon { opacity: 1; }
.filter-dot {
  width: 5px; height: 5px; border-radius: 50%;
  background: var(--primary); flex-shrink: 0;
}

.pkt-body { flex: 1; overflow-y: auto; margin-top: 2px; }

.pkt-row {
  display: grid; grid-template-columns: 42px 66px 40px minmax(150px, 1.5fr) 62px 46px minmax(64px, 1fr);
  gap: 5px; padding: 5px 10px; align-items: center;
  border-bottom: 1px solid var(--hairline-soft);
  cursor: pointer;
  transition: background-color 0.12s ease, box-shadow 0.12s ease;
}
.pkt-row:hover { background: var(--surface-hover); }
.pkt-sel { background: var(--primary-soft) !important; box-shadow: inset 3px 0 0 var(--primary); }

.pkt-empty {
  min-height: 220px; height: 100%; padding: 48px 24px;
  text-align: center; color: var(--muted);
  display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px;
}
.pkt-empty-icon {
  width: 40px; height: 40px; border-radius: var(--r-md);
  display: flex; align-items: center; justify-content: center;
  background: var(--canvas-soft); border: 1px solid var(--hairline-soft);
  color: var(--muted-soft); font-size: 20px; margin-bottom: 4px;
}
.pkt-empty-title { font-size: 13px; font-weight: 600; color: var(--body); }
.pkt-empty-desc { font-size: 11px; color: var(--muted-soft); }

.c-idx { color: var(--muted); font-size: 11px; }
.c-time { color: var(--muted); font-size: 11px; }
.c-msg { font-weight: 500; color: var(--ink); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
.c-power-role, .c-data-role { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.c-raw { color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 10px; }

.sop-tag { font-size: 9px; font-weight: 600; padding: 1px 5px; border-radius: 3px; background: var(--surface-strong); color: var(--muted); }
.sop-sopp { background: var(--pdo-avs-bg); color: var(--pdo-avs-fg); }
.sop-soppp { background: var(--pdo-pps-bg); color: var(--pdo-pps-fg); }

.role-tag { font-size: 9px; font-weight: 600; padding: 1px 5px; border-radius: 3px; white-space: nowrap; }
.role-src { background: var(--pdo-epr-fixed-bg); color: var(--pdo-epr-fixed-fg); }
.role-snk { background: var(--pdo-fixed-bg); color: var(--pdo-fixed-fg); }
.role-cable { background: var(--pdo-avs-bg); color: var(--pdo-avs-fg); }
.role-na { background: var(--surface-strong); color: var(--muted-soft); }

.r-cap { background: color-mix(in srgb, var(--pdo-fixed-bg) 45%, transparent); }
.r-req { background: color-mix(in srgb, var(--pdo-avs-bg) 45%, transparent); }
.r-accept .c-msg { color: var(--pdo-batt-fg); }
.r-reject { background: var(--semantic-error-soft); }
.r-reject .c-msg { color: var(--semantic-error); }
.r-psrdy { background: color-mix(in srgb, var(--pdo-pps-bg) 40%, transparent); }
.r-psrdy .c-msg { color: var(--pdo-pps-fg); }
.r-wait { background: color-mix(in srgb, var(--pdo-var-bg) 40%, transparent); }
.r-ext { background: color-mix(in srgb, var(--pdo-epr-fixed-bg) 30%, transparent); }
.r-vdm { background: color-mix(in srgb, var(--pdo-avs-bg) 24%, transparent); }
.r-reset { background: var(--semantic-error-soft); font-weight: 600; }
.r-alert { background: var(--semantic-error-soft); }
.r-crc { opacity: 0.55; }
</style>
