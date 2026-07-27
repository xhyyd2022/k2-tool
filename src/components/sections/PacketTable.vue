<script setup lang="ts">
import { Icon } from '@iconify/vue'

defineProps<{
  packets: { index: number; time: string; name: string; raw: string; sop?: string; power_role?: string; data_role?: string }[]
  selected?: number | null
  sortOrder?: 'asc' | 'desc'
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
    'Source_Capabilities': 'r-cap', 'Sink_Capabilities': 'r-cap', 'EPR_Source_Capabilities': 'r-cap',
    'Request': 'r-req', 'EPR_Request': 'r-req',
    'Accept': 'r-accept', 'Reject': 'r-reject', 'Not_Supported': 'r-reject',
    'PS_RDY': 'r-psrdy', 'Wait': 'r-wait',
    'Soft_Reset': 'r-reset', 'Hard_Reset': 'r-reset',
    'Alert': 'r-alert', 'GoodCRC': 'r-crc',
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
      <span class="c-msg" @click="emit('toggleFilter')">消息类型</span>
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
          <span v-if="pkt.data_role && pkt.data_role !== '-'" class="role-tag" :class="pkt.data_role === 'DFP' ? 'role-src' : 'role-snk'">{{ pkt.data_role }}</span>
          <span v-else-if="pkt.data_role === '-'" class="role-tag role-na">-</span>
        </span>
        <span class="c-raw mono" :title="pkt.raw">{{ formatRawHex(pkt.raw) }}</span>
      </div>
      <div v-if="packets.length === 0" class="pkt-empty">
        <Icon icon="mdi:file-document-outline" />
        <div>等待数据...</div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.pkt { display: flex; flex-direction: column; height: 100%; font-size: 12px; }

.pkt-head {
  display: grid; grid-template-columns: 32px 76px 44px 140px 72px 52px 1fr;
  gap: 2px; padding: 6px 10px;
  background: var(--canvas-soft); border-radius: var(--r-sm);
  font-size: 10px; font-weight: 600; color: var(--muted);
  text-transform: uppercase; letter-spacing: 0.3px;
  flex-shrink: 0; position: sticky; top: 0; z-index: 2;
}

.c-time, .c-msg {
  cursor: pointer; display: flex; align-items: center; gap: 2px;
  transition: color 0.1s;
}
.c-time:hover, .c-msg:hover { color: var(--ink); }
.sort-icon { font-size: 12px; opacity: 0.6; }

.pkt-body { flex: 1; overflow-y: auto; }

.pkt-row {
  display: grid; grid-template-columns: 32px 76px 44px 140px 72px 52px 1fr;
  gap: 2px; padding: 4px 10px;
  border-bottom: 1px solid var(--hairline-soft);
  cursor: pointer; transition: background 0.1s;
}
.pkt-row:hover { background: rgba(0,0,0,0.025); }
.pkt-sel { background: rgba(168,200,232,0.15) !important; box-shadow: inset 3px 0 0 var(--gradient-sky); }

.pkt-empty { padding: 48px; text-align: center; color: var(--muted-soft); display: flex; flex-direction: column; align-items: center; gap: 8px; }

.c-idx { color: var(--muted-soft); }
.c-time { color: var(--muted); font-size: 11px; }
.c-msg { font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.c-power-role, .c-data-role { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.c-raw { color: var(--body); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 11px; }

.sop-tag { font-size: 9px; font-weight: 600; padding: 1px 4px; border-radius: 3px; background: rgba(0,0,0,0.04); color: var(--muted); }
.sop-sopp { background: rgba(200,184,224,0.15); color: #7c3aed; }
.sop-soppp { background: rgba(244,197,168,0.15); color: #b45309; }

.role-tag { font-size: 9px; font-weight: 600; padding: 1px 4px; border-radius: 3px; white-space: nowrap; }
.role-src { background: rgba(210,153,34,0.15); color: #b45309; }
.role-snk { background: rgba(88,166,255,0.15); color: #2563eb; }
.role-cable { background: rgba(200,184,224,0.15); color: #7c3aed; }
.role-na { background: rgba(0,0,0,0.04); color: var(--muted-soft); }

.r-cap { background: rgba(168,200,232,0.06); }
.r-req { background: rgba(200,184,224,0.06); }
.r-accept .c-msg { color: #16a34a; }
.r-reject { background: rgba(232,184,196,0.06); }
.r-reject .c-msg { color: #dc2626; }
.r-psrdy { background: rgba(244,197,168,0.06); }
.r-psrdy .c-msg { color: #b45309; }
.r-wait { background: rgba(232,184,196,0.04); }
.r-reset { background: rgba(232,184,196,0.12); font-weight: 600; }
.r-alert { background: rgba(248,81,73,0.04); }
.r-crc { opacity: 0.55; }

[data-theme='dark'] .pkt-row:hover { background: rgba(255,255,255,0.03); }
[data-theme='dark'] .pkt-sel { background: rgba(168,200,232,0.1) !important; }
[data-theme='dark'] .sop-tag { background: rgba(255,255,255,0.06); }
[data-theme='dark'] .role-na { background: rgba(255,255,255,0.06); }
</style>
