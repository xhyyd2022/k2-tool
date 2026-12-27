<script setup lang="ts">
import { Icon } from '@iconify/vue'
import { useDataStore } from '@/stores'
import { useToast } from '@/composables/useToast'
import type { ParsedPdPacket, ParsedPdo, PacketItem } from '@/types'

defineProps<{
  selectedPacket: number | null
  detail: ParsedPdPacket | null
}>()

const dataStore = useDataStore()
const toast = useToast()

/** 计算功率：范围电压取最大值（PPS/AVS），如 "5.0-21.0" → 21.0×5A=105W */
function calculatePower(voltage: string, current: string): string {
  const vStr = voltage.includes('-') ? voltage.split('-').pop()! : voltage
  const v = parseFloat(vStr)
  const c = parseFloat(current)
  if (isNaN(v) || isNaN(c)) return '--'
  return `${Math.round(v * c)}W`
}

/** 查找匹配的 Source Cap PDO（用于电压补全 + 类型修正 + 关联解析标记） */
function findMatchedPdo(pdo: ParsedPdo, beforeIndex: number): ParsedPdo | null {
  const pkts = dataStore.packets as PacketItem[]
  const pos = pkts.findIndex(p => p.index === beforeIndex)
  const start = pos >= 0 ? pos - 1 : pkts.length - 1
  for (let i = start; i >= 0; i--) {
    const p = pkts[i]
    if ((p.name === 'Source_Capabilities' || p.name === 'EPR_Source_Capabilities') && p.detail?.pdos) {
      const ref = p.detail.pdos.find(d => d.index === pdo.index)
      // 跳过无效/保留/零值 PDO（设备重传时可能用 0xFF 填充未使用的槽位）
      if (ref && !isInvalidPdo(ref)) return ref
    }
  }
  return null
}

/** 判断 PDO 是否为无效数据（全 F 填充、保留位、全零） */
function isInvalidPdo(pdo: ParsedPdo): boolean {
  const t = pdo.pdo_type.toLowerCase()
  return t === 'invalid' || t === 'reserved' || pdo.raw === '0x00000000'
    || pdo.voltage === '-' || pdo.current === '-'
}

/** 获取 Request PDO 的完整显示信息
 *  RDO 可能缺少电压（Fixed RDO），或类型被误判（PPS RDO bits 8:7 非零 / GiveBack=0 的 Fixed RDO）
 *  → 向前查找最近的 Source_Capabilities 来补全电压 + 修正类型 + 双向校正 */
function getRequestPdoDisplay(pdo: ParsedPdo, pktIndex: number): { voltage: string; pdoType: string; isContextResolved: boolean } {
  const matched = findMatchedPdo(pdo, pktIndex)
  if (!matched) return { voltage: pdo.voltage, pdoType: pdo.pdo_type, isContextResolved: false }

  const srcType = matched.pdo_type.replace('SPR ', '').replace('EPR ', '')
  const rdoType = pdo.pdo_type.replace('SPR ', '').replace('EPR ', '')

  // 双向类型修正：以 Source_Capabilities 中的 PDO 类型为准
  let type = pdo.pdo_type
  const typeChanged = rdoType !== srcType && (
    (rdoType === 'PPS' && srcType.includes('Fixed')) ||
    (rdoType === 'AVS' && srcType.includes('Fixed')) ||
    (rdoType.includes('Fixed') && (srcType === 'PPS' || srcType === 'AVS'))
  )
  if (typeChanged) {
    type = matched.pdo_type
  }

  // 电压：类型被修正时优先用 Source Cap PDO 电压；否则 RDO 自带电压优先
  const voltage = typeChanged ? matched.voltage : (pdo.voltage || matched.voltage)
  const isResolved = typeChanged || !pdo.voltage

  return { voltage, pdoType: type, isContextResolved: isResolved }
}

/** 复制原始十六进制到剪贴板 */
function copyRawHex(hex: string) {
  navigator.clipboard.writeText(hex).then(() => toast.success('已复制')).catch(() => toast.error('复制失败'))
}
</script>

<template>
  <div class="detail-panel">
    <div class="dp-header">报文详情</div>
    <div class="dp-scroll">
      <template v-if="detail">
        <!-- 概览 -->
        <div class="dc">
          <div class="dc-head">
            <div class="dc-name">{{ detail.message_name }}</div>
            <div class="dc-meta">#{{ selectedPacket }} &bull; {{ (dataStore.packets as PacketItem[]).find(p => p.index === selectedPacket)?.time }}</div>
          </div>
          <div class="dc-grid" v-if="detail.header">
            <div class="dc-cell">
              <div class="dc-label">SOP</div>
              <div class="dc-val">{{ detail.sop }}</div>
            </div>
            <div class="dc-cell">
              <div class="dc-label">版本</div>
              <div class="dc-val">{{ detail.header.spec_rev }}</div>
            </div>
            <div class="dc-cell">
              <div class="dc-label">电源角色</div>
              <div class="dc-val">
                <span class="badge" :class="{ 'badge--src': detail.header.power_role === 'Source', 'badge--snk': detail.header.power_role === 'Sink', 'badge--cable': detail.header.power_role === 'Cable Plug' || detail.header.power_role === 'Cable/VPD' || detail.header.power_role === 'DFP/UFP' }">
                  {{ detail.header.power_role }}
                </span>
              </div>
            </div>
            <div class="dc-cell">
              <div class="dc-label">数据角色</div>
              <div class="dc-val">
                <span v-if="detail.header.data_role !== '-' && detail.header.data_role !== '--'" class="badge" :class="detail.header.data_role === 'DFP' ? 'badge--dfp' : 'badge--ufp'">
                  {{ detail.header.data_role }}
                </span>
                <span v-else class="badge badge--na">--</span>
              </div>
            </div>
            <div class="dc-cell">
              <div class="dc-label">载荷长度</div>
              <div class="dc-val">{{ detail.payload_length }} 字节</div>
            </div>
          </div>
        </div>

        <!-- 消息头位域 -->
        <div class="dc" v-if="detail.header">
          <div class="dc-name">消息头 <span class="header-raw">{{ detail.header.header_raw }}</span></div>
          <div class="ht">
            <div class="hr"><span class="hb">[b15]</span><span class="hn">Extended</span><span class="hv">{{ detail.header.extended ? 'True' : 'False' }}</span></div>
            <div class="hr"><span class="hb">[b14-b12]</span><span class="hn">NumDataObjects</span><span class="hv">{{ detail.header.num_objects }}</span></div>
            <div class="hr"><span class="hb">[b11-b9]</span><span class="hn">MessageID</span><span class="hv">{{ detail.header.message_id }}</span></div>
            <div class="hr"><span class="hb">[b8]</span><span class="hn">PortPowerRole</span><span class="hv">{{ detail.header.power_role }}</span></div>
            <div class="hr"><span class="hb">[b7-b6]</span><span class="hn">SpecRevision</span><span class="hv">{{ detail.header.spec_rev }}</span></div>
            <div class="hr"><span class="hb">[b5]</span><span class="hn">PortDataRole</span><span class="hv">{{ detail.header.data_role }}</span></div>
            <div class="hr"><span class="hb">[b4-b0]</span><span class="hn">MessageType</span><span class="hv">{{ detail.message_name }} ({{ '0x' + (detail.header.message_type).toString(16).toUpperCase().padStart(2, '0') }})</span></div>
          </div>
        </div>

        <!-- 扩展消息头 -->
        <div class="dc" v-if="detail.header?.ext_header">
          <div class="dc-name">扩展消息头</div>
          <div class="ht">
            <div class="hr"><span class="hb">[b15]</span><span class="hn">Chunked</span><span class="hv">{{ detail.header.ext_header.chunked ? 'True' : 'False' }}</span></div>
            <div class="hr"><span class="hb">[b8-b0]</span><span class="hn">DataSize</span><span class="hv">{{ detail.header.ext_header.data_size }} bytes</span></div>
            <div class="hr"><span class="hb">[b14-b11]</span><span class="hn">ChunkNum</span><span class="hv">{{ detail.header.ext_header.chunk_number }}</span></div>
            <div class="hr"><span class="hb">[b10]</span><span class="hn">ReqChunk</span><span class="hv">{{ detail.header.ext_header.request_chunk ? 'True' : 'False' }}</span></div>
          </div>
        </div>

        <!-- VDM 详情 -->
        <div class="dc" v-if="detail.vdm">
          <div class="dc-name">VDM 详情</div>
          <div class="ht">
            <div class="hr"><span class="hb">SVID</span><span class="hn"></span><span class="hv">{{ detail.vdm.svid }}</span></div>
            <div class="hr"><span class="hb">Type</span><span class="hn"></span><span class="hv">{{ detail.vdm.vdm_type }}</span></div>
            <div class="hr"><span class="hb">Command</span><span class="hn"></span><span class="hv">{{ detail.vdm.command }}</span></div>
          </div>
          <template v-if="detail.vdm.id_header">
            <div class="dc-name" style="margin-top:8px">ID Header</div>
            <div class="ht">
              <div class="hr"><span class="hb">VID</span><span class="hn"></span><span class="hv">{{ detail.vdm.id_header.usb_vid }}</span></div>
              <div class="hr"><span class="hb">PID</span><span class="hn"></span><span class="hv">{{ detail.vdm.id_header.pid }}</span></div>
              <div class="hr"><span class="hb">Product</span><span class="hn"></span><span class="hv">{{ detail.vdm.id_header.is_product ? 'Yes' : 'No' }}</span></div>
              <div class="hr"><span class="hb">Type</span><span class="hn"></span><span class="hv">{{ detail.vdm.id_header.product_type }}</span></div>
              <div class="hr"><span class="hb">Modal</span><span class="hn"></span><span class="hv">{{ detail.vdm.id_header.modal_op }}</span></div>
            </div>
          </template>
          <template v-if="detail.vdm.cert_stat">
            <div class="dc-name" style="margin-top:8px">Cert Stat VDO</div>
            <div class="ht"><div class="hr"><span class="hb">XID</span><span class="hn"></span><span class="hv">{{ detail.vdm.cert_stat.xid }}</span></div></div>
          </template>
          <template v-if="detail.vdm.product">
            <div class="dc-name" style="margin-top:8px">Product VDO</div>
            <div class="ht">
              <div class="hr"><span class="hb">HW</span><span class="hn"></span><span class="hv">{{ detail.vdm.product.hw_version }}</span></div>
              <div class="hr"><span class="hb">FW</span><span class="hn"></span><span class="hv">{{ detail.vdm.product.fw_version }}</span></div>
            </div>
          </template>
          <template v-if="detail.vdm.cable_vdo">
            <div class="dc-name" style="margin-top:8px">Cable VDO</div>
            <div class="ht">
              <div class="hr"><span class="hb">HW</span><span class="hn"></span><span class="hv">{{ detail.vdm.cable_vdo.hw_version }}</span></div>
              <div class="hr"><span class="hb">FW</span><span class="hn"></span><span class="hv">{{ detail.vdm.cable_vdo.fw_version }}</span></div>
              <div class="hr"><span class="hb">Type</span><span class="hn"></span><span class="hv">{{ detail.vdm.cable_vdo.cable_type }}</span></div>
              <div class="hr"><span class="hb">Latency</span><span class="hn"></span><span class="hv">{{ detail.vdm.cable_vdo.latency }}</span></div>
              <div class="hr"><span class="hb">长度</span><span class="hn"></span><span class="hv">{{ detail.vdm.cable_vdo.length || '--' }}</span></div>
              <div class="hr"><span class="hb">MaxV</span><span class="hn"></span><span class="hv">{{ detail.vdm.cable_vdo.max_voltage }}</span></div>
              <div class="hr"><span class="hb">Current</span><span class="hn"></span><span class="hv">{{ detail.vdm.cable_vdo.input_current }}</span></div>
              <div class="hr"><span class="hb">Speed</span><span class="hn"></span><span class="hv">{{ detail.vdm.cable_vdo.speed }}</span></div>
            </div>
          </template>
          <template v-if="detail.vdm.ama_vdo">
            <div class="dc-name" style="margin-top:8px">AMA VDO</div>
            <div class="ht">
              <div class="hr"><span class="hb">HW</span><span class="hn"></span><span class="hv">{{ detail.vdm.ama_vdo.hw_version }}</span></div>
              <div class="hr"><span class="hb">FW</span><span class="hn"></span><span class="hv">{{ detail.vdm.ama_vdo.fw_version }}</span></div>
              <div class="hr"><span class="hb">Type</span><span class="hn"></span><span class="hv">{{ detail.vdm.ama_vdo.cable_type }}</span></div>
              <div class="hr"><span class="hb">Latency</span><span class="hn"></span><span class="hv">{{ detail.vdm.ama_vdo.latency }}</span></div>
              <div class="hr"><span class="hb">MaxV</span><span class="hn"></span><span class="hv">{{ detail.vdm.ama_vdo.max_voltage || '--' }}</span></div>
              <div class="hr"><span class="hb">InputCur</span><span class="hn"></span><span class="hv">{{ detail.vdm.ama_vdo.input_current || '--' }}</span></div>
            </div>
          </template>
        </div>

        <!-- PDO / RDO 解码 -->
        <div class="dc" v-if="detail.pdos.length > 0">
          <div class="dc-name">
            解码数据对象
            <span v-if="detail.pdos[0]?.role && detail.pdos[0].role !== 'Request'" class="role-chip">{{ detail.pdos[0].role }}</span>
          </div>
          <template v-for="pdo in detail.pdos" :key="`${pdo.index}-${pdo.raw}`">
            <div v-if="pdo.flags.includes('Requested')" class="pdo-item-block pdo-request">
              <div class="pdo-decode">
                <span class="pdo-idx pdo-idx--req">{{ pdo.index }}</span>
                <span class="pdo-type-tag" :class="'pdo-tag-' + getRequestPdoDisplay(pdo, selectedPacket ?? 0).pdoType.toLowerCase().replace(/\s/g, '-')">{{ getRequestPdoDisplay(pdo, selectedPacket ?? 0).pdoType }}</span>
                <span v-if="getRequestPdoDisplay(pdo, selectedPacket ?? 0).voltage" class="pdo-voltage">{{ getRequestPdoDisplay(pdo, selectedPacket ?? 0).voltage }}V</span>
                <span class="pdo-current">{{ pdo.current.includes('W') ? pdo.current : pdo.current + 'A' }}</span>
                <span v-if="getRequestPdoDisplay(pdo, selectedPacket ?? 0).voltage" class="pdo-power">{{ pdo.max_power ? `${Math.round(pdo.max_power)}W` : calculatePower(getRequestPdoDisplay(pdo, selectedPacket ?? 0).voltage, pdo.current) }}</span>
                <span class="pdo-req-badge">Requested</span>
                <span v-if="getRequestPdoDisplay(pdo, selectedPacket ?? 0).isContextResolved" class="pdo-context-badge" title="电压/类型从 Source_Capabilities 补全">关联解析</span>
              </div>
              <div v-if="pdo.flags.length" class="pdo-flags">
                <span v-for="f in pdo.flags.filter(x => x !== 'Requested')" :key="f" class="pdo-f">{{ f }}</span>
                <span class="pdo-raw mono">{{ pdo.raw }}</span>
              </div>
              <div v-if="pdo.rdo_detail" class="rdo-grid mono">
                <span v-if="pdo.rdo_detail.output_voltage !== null">Vout: <b>{{ pdo.rdo_detail.output_voltage.toFixed(2) }}V</b></span>
                <span v-if="pdo.rdo_detail.op_current !== null">OpI: <b>{{ pdo.rdo_detail.op_current.toFixed(2) }}A</b></span>
                <span v-if="pdo.rdo_detail.max_current !== null">MaxI: <b>{{ pdo.rdo_detail.max_current.toFixed(2) }}A</b></span>
                <span v-if="pdo.rdo_detail.op_power !== null">OpP: <b>{{ pdo.rdo_detail.op_power.toFixed(2) }}W</b></span>
                <span v-if="pdo.rdo_detail.max_power !== null">MaxP: <b>{{ pdo.rdo_detail.max_power.toFixed(2) }}W</b></span>
                <span>Mismatch: <b>{{ pdo.rdo_detail.cap_mismatch ? 'Yes' : 'No' }}</b></span>
                <span>USBComm: <b>{{ pdo.rdo_detail.usb_comm ? 'Yes' : 'No' }}</b></span>
                <span>NoSusp: <b>{{ pdo.rdo_detail.no_suspend ? 'Yes' : 'No' }}</b></span>
                <span>EPR: <b>{{ pdo.rdo_detail.epr_capable ? 'Yes' : 'No' }}</b></span>
              </div>
            </div>
            <div v-else class="pdo-item-block" :class="{ 'pdo-zero': pdo.raw === '0x00000000' }">
              <div class="pdo-decode">
                <span class="pdo-idx">{{ pdo.index }}</span>
                <span class="pdo-type-tag" :class="'pdo-tag-' + pdo.pdo_type.toLowerCase().replace(/\s/g, '-')">{{ pdo.pdo_type }}</span>
                <span class="pdo-voltage">{{ pdo.voltage }}V</span>
                <span class="pdo-current">{{ pdo.current.includes('W') ? pdo.current : pdo.current + 'A' }}</span>
                <span class="pdo-power">{{ pdo.max_power ? `${Math.round(pdo.max_power)}W` : (pdo.pdo_type === 'EPR AVS' ? pdo.current : calculatePower(pdo.voltage, pdo.current)) }}</span>
                <span class="pdo-raw mono">{{ pdo.raw }}</span>
              </div>
              <div v-if="pdo.flags.length || pdo.description" class="pdo-flags">
                <span v-for="f in pdo.flags" :key="f" class="pdo-f">{{ f }}</span>
                <span v-if="pdo.peak_current" class="pdo-peak" :title="pdo.peak_current">{{ pdo.peak_current }}</span>
              </div>
            </div>
          </template>
        </div>

        <!-- 无载荷 -->
        <div class="dc" v-if="detail.header && detail.header.num_objects === 0 && !detail.vdm && detail.pdos.length === 0">
          <div class="dc-name">载荷数据</div>
          <div class="no-payload">无载荷数据</div>
        </div>

        <!-- 原始数据 -->
        <div class="dc" v-if="detail.raw_hex">
          <div class="dc-head" style="display:flex;justify-content:space-between;align-items:center">
            <div class="dc-name" style="margin:0">原始十六进制</div>
            <button class="copy-btn" @click="copyRawHex(detail.raw_hex)"><Icon icon="mdi:content-copy" style="font-size:13px" /> 复制</button>
          </div>
          <pre class="raw-hex-text">0x{{ detail.raw_hex }}</pre>
        </div>
      </template>

      <div v-else class="dp-empty">
        <Icon icon="mdi:file-document-outline" class="empty-icon" />
        <div>点击数据包查看详情</div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.detail-panel { background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg); display: flex; flex-direction: column; overflow: hidden; box-shadow: var(--shadow-card); }
.dp-header { font-size: 11px; font-weight: 600; color: var(--muted); letter-spacing: 0.4px; padding: var(--sp-3); border-bottom: 1px solid var(--hairline-soft); flex-shrink: 0; }
.dp-scroll { flex: 1; overflow-y: auto; padding: var(--sp-3); }
.dp-empty { display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: var(--sp-2); color: var(--muted); }
.empty-icon { font-size: 32px; }

.dc { border: 1px solid var(--hairline); border-radius: var(--r-md); padding: var(--sp-3); margin-bottom: var(--sp-3); display: flex; flex-direction: column; gap: var(--sp-2); overflow: hidden; word-break: break-word; background: var(--surface-card); }
.dc-head { padding-bottom: var(--sp-2); border-bottom: 1px solid var(--hairline-soft); }
.dc-name { font-size: 13px; font-weight: 600; color: var(--ink); letter-spacing: 0.01em; }
.dc-meta { font-size: 11px; color: var(--muted); margin-top: 2px; font-family: var(--font-mono); }

.dc-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--sp-2); }
.dc-cell { background: var(--canvas-soft); border: 1px solid var(--hairline-soft); border-radius: var(--r-sm); padding: 7px 9px; }
.dc-label { font-size: 10px; color: var(--muted); letter-spacing: 0.2px; margin-bottom: 2px; }
.dc-val { font-size: 12px; font-weight: 600; color: var(--ink); font-family: var(--font-mono); }

.badge { font-size: 10px; font-weight: 600; padding: 2px 7px; border-radius: var(--r-pill); }
.badge--src { background: var(--pdo-epr-fixed-bg); color: var(--pdo-epr-fixed-fg); }
.badge--snk { background: var(--pdo-fixed-bg); color: var(--pdo-fixed-fg); }
.badge--dfp { background: var(--pdo-fixed-bg); color: var(--pdo-fixed-fg); }
.badge--ufp { background: var(--pdo-batt-bg); color: var(--pdo-batt-fg); }
.badge--cable { background: var(--pdo-avs-bg); color: var(--pdo-avs-fg); }
.badge--na { background: var(--surface-strong); color: var(--muted-soft); }

.header-raw { font-size: 11px; font-weight: 500; color: var(--muted); font-family: var(--font-mono); margin-left: 6px; }
.no-payload { font-size: 12px; color: var(--muted); padding: 4px 0; }

.ht { display: flex; flex-direction: column; }
.hr { display: grid; grid-template-columns: 64px 108px 1fr; gap: 8px; padding: 4px 0; font-size: 11px; align-items: baseline; }
.hr + .hr { border-top: 1px solid var(--hairline-soft); }
.hb { color: var(--muted); font-size: 10px; font-family: var(--font-mono); }
.hn { color: var(--body); }
.hv { color: var(--ink); font-weight: 600; text-align: right; font-family: var(--font-mono); min-width: 0; overflow-wrap: anywhere; }

.pdo-item-block { display: flex; flex-direction: column; gap: 4px; padding: 6px 0; border-bottom: 1px solid var(--hairline-soft); }
.pdo-item-block:last-child { border-bottom: none; }
.pdo-decode { display: flex; align-items: center; gap: var(--sp-2); font-size: 12px; flex-wrap: wrap; }
.pdo-flags { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; padding-left: 28px; }
.pdo-f { font-size: 9px; font-weight: 600; padding: 1px 5px; border-radius: 3px; background: var(--surface-strong); color: var(--muted); }
.pdo-raw { font-size: 9px; color: var(--muted-soft); margin-left: auto; }
.pdo-peak { font-size: 9px; color: var(--muted); }
.role-chip { font-size: 9px; font-weight: 600; padding: 1px 6px; border-radius: var(--r-pill); background: var(--surface-strong); color: var(--muted); margin-left: 6px; vertical-align: middle; }
.rdo-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 3px 8px; padding: 5px 8px; margin-left: 28px; background: var(--surface-card); border: 1px solid var(--hairline-soft); border-radius: var(--r-xs); font-size: 10px; color: var(--muted); }
.rdo-grid b { color: var(--ink); font-weight: 600; }
.pdo-idx { width: 20px; height: 20px; border-radius: 50%; background: var(--canvas-soft); border: 1px solid var(--hairline-strong); display: flex; align-items: center; justify-content: center; font-size: 10px; font-weight: 600; color: var(--body); flex-shrink: 0; }
.pdo-type-tag { font-size: 10px; font-weight: 600; padding: 1px 6px; border-radius: 3px; background: var(--pdo-fixed-bg); color: var(--pdo-fixed-fg); }
.pdo-tag-fixed { background: var(--pdo-fixed-bg); color: var(--pdo-fixed-fg); }
.pdo-tag-epr-fixed { background: var(--pdo-epr-fixed-bg); color: var(--pdo-epr-fixed-fg); }
.pdo-tag-spr-pps { background: var(--pdo-pps-bg); color: var(--pdo-pps-fg); }
.pdo-tag-epr-avs { background: var(--pdo-avs-bg); color: var(--pdo-avs-fg); }
.pdo-tag-battery { background: var(--pdo-batt-bg); color: var(--pdo-batt-fg); }
.pdo-tag-variable { background: var(--pdo-var-bg); color: var(--pdo-var-fg); }
.pdo-tag-invalid { background: var(--surface-strong); color: var(--muted-soft); text-decoration: line-through; }
.pdo-tag-reserved { background: var(--surface-strong); color: var(--muted-soft); }
.pdo-voltage { font-family: var(--font-mono); color: var(--color-voltage); font-weight: 600; }
.pdo-current { font-family: var(--font-mono); color: var(--body); }
.pdo-power { font-weight: 700; color: var(--color-power); font-family: var(--font-mono); }
.pdo-zero { opacity: 0.35; }

.pdo-request { background: var(--primary-soft); border: 1px solid var(--primary-border); border-radius: var(--r-sm); padding: 5px var(--sp-2); }
.pdo-idx--req { background: var(--pdo-fixed-bg); border-color: var(--primary-border); color: var(--pdo-fixed-fg); }
.pdo-req-badge { font-size: 9px; font-weight: 600; padding: 1px 6px; border-radius: 3px; background: var(--pdo-fixed-bg); color: var(--pdo-fixed-fg); white-space: nowrap; }
.pdo-context-badge { font-size: 9px; font-weight: 500; padding: 1px 6px; border-radius: 3px; background: var(--pdo-avs-bg); color: var(--pdo-avs-fg); white-space: nowrap; }

.copy-btn { font-size: 11px; font-weight: 500; padding: 2px 8px; border-radius: var(--r-xs); border: 1px solid var(--hairline); background: var(--surface-card); color: var(--body); cursor: pointer; display: flex; align-items: center; gap: 3px; transition: all 0.12s; }
.copy-btn:hover { border-color: var(--primary); color: var(--primary); background: var(--primary-soft); }
.raw-hex-text { font-family: var(--font-mono); font-size: 11px; color: var(--body); line-height: 1.6; white-space: pre-wrap; word-break: break-all; background: var(--canvas-soft); padding: var(--sp-2); border-radius: var(--r-sm); border: 1px solid var(--hairline-soft); margin: var(--sp-2) 0 0; }
</style>
