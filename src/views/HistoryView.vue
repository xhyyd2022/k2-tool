<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Icon } from '@iconify/vue'
import { invoke } from '@tauri-apps/api/core'
import { save } from '@tauri-apps/plugin-dialog'
import { useDataStore } from '@/stores'
import { useToast } from '@/composables/useToast'
import { lookupVendor } from '@/utils/vendorDb'
import type {
  DbInfo,
  SessionSummary,
  ElectricalSampleRow,
  PdPacketRow,
  SessionEventRow,
  ParsedPdPacket,
  CableInfo,
  SourceInfo,
  ParsedPdo,
} from '@/types'

const router = useRouter()
const dataStore = useDataStore()
const toast = useToast()

const dbInfo = ref<DbInfo | null>(null)
const sessions = ref<SessionSummary[]>([])
const searchQuery = ref('')
const loadingList = ref(false)
const loadingDetail = ref(false)

const selectedId = ref<number | null>(null)
const selectedSession = ref<SessionSummary | null>(null)
const samples = ref<ElectricalSampleRow[]>([])
const packets = ref<PdPacketRow[]>([])
const events = ref<SessionEventRow[]>([])
const activeTab = ref<'samples' | 'packets' | 'events'>('samples')

const editTitle = ref('')
const editNotes = ref('')
const savingMeta = ref(false)

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`
}

function formatDuration(s: SessionSummary): string {
  const endMs = s.ended_at_ms ?? Date.now()
  const sec = Math.max(0, Math.floor((endMs - s.started_at_ms) / 1000))
  const h = Math.floor(sec / 3600)
  const m = Math.floor((sec % 3600) / 60)
  const rem = sec % 60
  if (h > 0) return `${h}:${String(m).padStart(2, '0')}:${String(rem).padStart(2, '0')}`
  return `${String(m).padStart(2, '0')}:${String(rem).padStart(2, '0')}`
}

function formatTimestamp(ms: number): string {
  const d = new Date(ms)
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`
}

function formatElapsedMs(ms: number): string {
  const totalSec = Math.max(0, Math.round(ms / 1000))
  const h = Math.floor(totalSec / 3600)
  const m = Math.floor((totalSec % 3600) / 60)
  const s = totalSec % 60
  if (h > 0) return `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
}

function statusLabel(status: string): string {
  switch (status) {
    case 'recording': return '录制中'
    case 'completed': return '已完成'
    case 'interrupted': return '异常中断'
    default: return status
  }
}

function eventLabel(type: string): string {
  const map: Record<string, string> = {
    session_start: '会话开始',
    session_end: '会话结束',
    recording_start: '开始录制',
    recording_end: '结束录制',
    recording_pause: '暂停录制',
    recording_resume: '恢复录制',
    mode_changed: '切换模式',
    pdo_change: '协议变更',
    cable_detected: '识别线缆',
    source_detected: '识别充电头',
    note_updated: '更新备注',
  }
  return map[type] ?? type
}

function sampleStateLabel(state: string): string {
  switch (state) {
    case 'recording': return '录制中'
    case 'paused': return '已暂停'
    case 'idle': return '待机'
    default: return state
  }
}

function formatSnapshotVendor(vid: string): string {
  if (!vid || vid === '--') return '--'
  const name = lookupVendor(vid)
  return name !== '--' ? name : `VID ${vid}`
}

const cableSnapshot = computed<CableInfo | null>(() => {
  if (!selectedSession.value?.cable_json) return null
  try { return JSON.parse(selectedSession.value.cable_json) as CableInfo } catch { return null }
})

const sourceSnapshot = computed<SourceInfo | null>(() => {
  if (!selectedSession.value?.source_json) return null
  try { return JSON.parse(selectedSession.value.source_json) as SourceInfo } catch { return null }
})

const previewSamples = computed(() => samples.value.slice(0, 300))
const previewPackets = computed(() => packets.value.slice(0, 300))

async function refreshAll() {
  loadingList.value = true
  try {
    const [info, list] = await Promise.all([
      invoke<DbInfo>('db_get_info'),
      invoke<SessionSummary[]>('db_list_sessions', {
        limit: 200,
        offset: 0,
        search: searchQuery.value.trim() || null,
      }),
    ])
    dbInfo.value = info
    sessions.value = list
    if (selectedId.value !== null && !list.some(s => s.id === selectedId.value)) {
      selectSeq++
      selectedId.value = null
      selectedSession.value = null
      samples.value = []
      packets.value = []
      events.value = []
    }
    if (selectedId.value === null && list.length > 0) {
      await selectSession(list[0].id)
    } else if (selectedId.value !== null) {
      await selectSession(selectedId.value, false)
    }
  } catch (e) {
    toast.error(`读取历史记录失败：${String(e)}`)
  } finally {
    loadingList.value = false
  }
}

let selectSeq = 0

async function selectSession(id: number, resetTab = false) {
  const seq = ++selectSeq
  selectedId.value = id
  if (resetTab) activeTab.value = 'samples'
  loadingDetail.value = true
  try {
    const [s, smp, pkts, evts] = await Promise.all([
      invoke<SessionSummary>('db_get_session', { sessionId: id }),
      invoke<ElectricalSampleRow[]>('db_load_session_samples', { sessionId: id, limit: 50000, offset: 0 }),
      invoke<PdPacketRow[]>('db_load_session_packets', { sessionId: id, limit: 20000, offset: 0 }),
      invoke<SessionEventRow[]>('db_load_session_events', { sessionId: id }),
    ])
    if (seq !== selectSeq) return
    selectedSession.value = s
    samples.value = smp
    packets.value = pkts
    events.value = evts
    editTitle.value = s.title
    editNotes.value = s.notes
  } catch (e) {
    if (seq !== selectSeq) return
    toast.error(`读取记录详情失败：${String(e)}`)
  } finally {
    if (seq === selectSeq) {
      loadingDetail.value = false
    }
  }
}

async function saveMeta() {
  if (!selectedSession.value) return
  savingMeta.value = true
  try {
    await invoke('db_update_session', {
      sessionId: selectedSession.value.id,
      title: editTitle.value,
      notes: editNotes.value,
    })
    toast.success('已保存标题与备注')
    await refreshAll()
  } catch (e) {
    toast.error(`保存失败：${String(e)}`)
  } finally {
    savingMeta.value = false
  }
}

async function deleteSelected() {
  if (!selectedSession.value) return
  if (selectedSession.value.status === 'recording') {
    toast.warning('当前正在录制的记录不能删除，请先结束录制或断开设备')
    return
  }
  const ok = window.confirm(`确定删除记录「${selectedSession.value.title}」吗？\n删除后不可恢复。`)
  if (!ok) return
  try {
    await invoke('db_delete_session', { sessionId: selectedSession.value.id })
    toast.success('记录已删除')
    selectedId.value = null
    selectedSession.value = null
    await refreshAll()
  } catch (e) {
    toast.error(`删除失败：${String(e)}`)
  }
}

function replayToHome() {
  if (!selectedSession.value || samples.value.length === 0) {
    toast.warning('当前记录没有可载入的电气样本')
    return
  }
  dataStore.resetChart()
  dataStore.setActivePdoIndex(null)
  dataStore.chartVoltage = samples.value.map(s => s.voltage)
  dataStore.chartCurrent = samples.value.map(s => s.current)
  dataStore.chartPower = samples.value.map(s => s.power)
  dataStore.chartLabels = samples.value.map(s => formatElapsedMs(s.elapsed_ms))

  if (selectedSession.value.active_pdo && selectedSession.value.active_pdo !== '--') {
    dataStore.setActivePdo(selectedSession.value.active_pdo)
    dataStore.setHandshake(selectedSession.value.active_pdo)
  }
  if (selectedSession.value.spec_rev && selectedSession.value.spec_rev !== '--') {
    dataStore.setSpecRev(selectedSession.value.spec_rev)
  }
  if (cableSnapshot.value) dataStore.setCableInfo(cableSnapshot.value)
  if (sourceSnapshot.value) dataStore.setSourceInfo(sourceSnapshot.value)
  if (selectedSession.value.pdos_json) {
    try {
      const pdos = JSON.parse(selectedSession.value.pdos_json) as ParsedPdo[]
      dataStore.setPdos(pdos)
    } catch { /* ignore */ }
  }
  toast.success(`已载入 ${samples.value.length} 个样本到主页图表`)
  router.push('/voltage')
}

async function replayToPdo() {
  if (!selectedSession.value || packets.value.length === 0) {
    toast.warning('当前记录没有可载入的 PD 报文')
    return
  }
  try {
    // 直接从 raw_hex 用最新解析器批量重建（不依赖缓存快照，无历史包袱）
    const details = await invoke<ParsedPdPacket[]>('parse_pd_packets', {
      rawHexList: packets.value.map(p => p.raw_hex),
    })
    dataStore.setPackets(packets.value.map((p, i) => {
      const detail = details[i]
      return {
        index: p.packet_index,
        time: p.rel_time,
        name: detail?.message_name ?? p.name,
        raw: p.raw_hex,
        sop: detail?.sop ?? p.sop,
        detail,
      }
    }))
    toast.success(`已重新解析并载入 ${packets.value.length} 条报文`)
    router.push('/pdo')
  } catch (e) {
    toast.error(`载入失败：${String(e)}`)
  }
}

async function exportSession(kind: 'electrical' | 'packets' | 'json') {
  if (!selectedSession.value) return
  const sid = selectedSession.value.id
  const uidShort = selectedSession.value.session_uid.slice(0, 8)
  const ext = kind === 'json' ? 'json' : 'csv'
  const defaultName = `k2-session-${sid}-${uidShort}-${kind}.${ext}`
  const path = await save({
    defaultPath: defaultName,
    filters: [{ name: ext.toUpperCase(), extensions: [ext] }],
  })
  if (!path) return
  try {
    if (kind === 'json') {
      await invoke('db_export_session_json', { sessionId: sid, path })
    } else {
      await invoke('db_export_session_csv', { sessionId: sid, kind, path })
    }
    toast.success('导出成功')
  } catch (e) {
    toast.error(`导出失败：${String(e)}`)
  }
}

async function backupDb() {
  const ts = new Date().toISOString().replace(/[:.]/g, '-').slice(0, 19)
  const path = await save({
    defaultPath: `k2-records-backup-${ts}.db`,
    filters: [{ name: '记录备份文件', extensions: ['db'] }],
  })
  if (!path) return
  try {
    await invoke('db_backup', { path })
    toast.success('备份成功')
  } catch (e) {
    toast.error(`备份失败：${String(e)}`)
  }
}

async function openDbFolder() {
  try {
    await invoke('db_open_folder')
  } catch (e) {
    toast.error(`打开目录失败：${String(e)}`)
  }
}

let searchTimer: ReturnType<typeof setTimeout> | null = null
watch(searchQuery, () => {
  if (searchTimer) clearTimeout(searchTimer)
  searchTimer = setTimeout(() => { void refreshAll() }, 220)
})

onMounted(() => {
  void refreshAll()
})

onUnmounted(() => {
  if (searchTimer) {
    clearTimeout(searchTimer)
    searchTimer = null
  }
})
</script>

<template>
  <div class="history-view">
    <!-- 顶部栏 -->
    <div class="panel-header">
      <div class="header-left">
        <span class="panel-title">历史记录</span>
        <span v-if="dbInfo" class="db-stats mono">
          {{ dbInfo.session_count }} 记录 · {{ dbInfo.sample_count }} 样本 · {{ dbInfo.packet_count }} 报文 · {{ formatBytes(dbInfo.size_bytes) }}
        </span>
      </div>
      <div class="panel-actions">
        <button class="abtn" @click="refreshAll">
          <Icon icon="mdi:refresh" /> 刷新
        </button>
        <button class="abtn" @click="openDbFolder">
          <Icon icon="mdi:folder-outline" /> 打开目录
        </button>
        <button class="abtn" @click="backupDb">
          <Icon icon="mdi:database-export-outline" /> 备份记录
        </button>
      </div>
    </div>

    <div class="history-body">
      <!-- 左侧会话列表 -->
      <div class="session-list-panel">
        <div class="search-wrap">
          <Icon icon="mdi:magnify" class="search-icon" />
          <input
            v-model="searchQuery"
            class="search-input"
            placeholder="搜索标题、备注、档位、ID、线缆…"
          />
        </div>

        <div class="session-list" v-if="sessions.length > 0">
          <div
            v-for="s in sessions"
            :key="s.id"
            class="session-card"
            :class="{ 'session-card--active': selectedId === s.id }"
            @click="selectSession(s.id, true)"
          >
            <div class="sc-top">
              <span class="sc-title">{{ s.title }}</span>
              <span class="sc-status" :class="'status--' + s.status">{{ statusLabel(s.status) }}</span>
            </div>
            <div class="sc-meta mono">
              <span>#{{ s.id }}</span>
              <span>{{ formatDuration(s) }}</span>
              <span>{{ s.sample_count }} 样本</span>
              <span>{{ s.packet_count }} 报文</span>
            </div>
            <div class="sc-bottom mono">
              <span class="sc-pdo">{{ s.active_pdo || '--' }}</span>
              <span class="sc-power">{{ s.max_power.toFixed(1) }}W · {{ s.energy_wh.toFixed(3) }}Wh</span>
            </div>
          </div>
        </div>
        <div v-else class="list-empty">
          <Icon icon="mdi:database-off-outline" class="empty-icon" />
          <div>{{ loadingList ? '加载中...' : '暂无历史记录' }}</div>
          <div class="empty-hint">连接 K2 设备后将自动记录所有电参与 PD 报文</div>
        </div>
      </div>

      <!-- 右侧追溯详情 -->
      <div class="session-detail-panel">
        <template v-if="selectedSession">
          <div class="detail-head">
            <div class="detail-title-row">
              <input v-model="editTitle" class="title-input" placeholder="记录标题" />
              <button class="abtn abtn--primary" :disabled="savingMeta" @click="saveMeta">
                {{ savingMeta ? '保存中...' : '保存' }}
              </button>
              <button class="abtn abtn--clear" @click="deleteSelected">删除</button>
            </div>
            <div class="detail-actions">
              <button class="abtn" @click="replayToHome">
                <Icon icon="mdi:chart-line" /> 载入到主页图表
              </button>
              <button class="abtn" @click="replayToPdo">
                <Icon icon="mdi:file-document-outline" /> 载入到 PD 日志
              </button>
              <button class="abtn" @click="exportSession('electrical')">导出电气 CSV</button>
              <button class="abtn" @click="exportSession('packets')">导出报文 CSV</button>
              <button class="abtn" @click="exportSession('json')">导出完整 JSON</button>
            </div>
          </div>

          <!-- 溯源信息卡片 -->
          <div class="trace-grid mono">
            <div class="trace-item">
              <span class="t-key">记录 ID</span>
              <span class="t-val">{{ selectedSession.session_uid }}</span>
            </div>
            <div class="trace-item">
              <span class="t-key">设备</span>
              <span class="t-val">{{ selectedSession.device_name }} {{ selectedSession.device_serial ? `(${selectedSession.device_serial})` : '' }}</span>
            </div>
            <div class="trace-item">
              <span class="t-key">时间范围</span>
              <span class="t-val">{{ formatTimestamp(selectedSession.started_at_ms) }} → {{ selectedSession.ended_at_ms ? formatTimestamp(selectedSession.ended_at_ms) : '进行中' }}</span>
            </div>
            <div class="trace-item">
              <span class="t-key">最高协商档位</span>
              <span class="t-val">{{ selectedSession.active_pdo || '--' }}</span>
            </div>
            <div class="trace-item">
              <span class="t-key">峰值 (V/A/W)</span>
              <span class="t-val">{{ selectedSession.max_voltage.toFixed(2) }}V / {{ selectedSession.max_current.toFixed(2) }}A / {{ selectedSession.max_power.toFixed(2) }}W</span>
            </div>
            <div class="trace-item">
              <span class="t-key">平均功率 / 累计能量 / 应用版本</span>
              <span class="t-val">{{ selectedSession.avg_power.toFixed(2) }}W · {{ selectedSession.energy_wh.toFixed(4) }}Wh · v{{ selectedSession.app_version }}</span>
            </div>
            <div class="trace-item">
              <span class="t-key">线缆快照</span>
              <span class="t-val" :class="{ 't-muted': !cableSnapshot }">
                {{ cableSnapshot ? `${cableSnapshot.speed} / ${cableSnapshot.power} · ${formatSnapshotVendor(cableSnapshot.vid)}` : '--' }}
              </span>
            </div>
            <div class="trace-item">
              <span class="t-key">充电头快照</span>
              <span class="t-val" :class="{ 't-muted': !sourceSnapshot }">
                {{ sourceSnapshot ? `${formatSnapshotVendor(sourceSnapshot.vid)} · PID ${sourceSnapshot.pid}` : '--' }}
              </span>
            </div>
          </div>

          <textarea
            v-model="editNotes"
            class="notes-input"
            rows="2"
            placeholder="添加备注（设备型号、充电头、线缆、环境温度等，点击右上角保存）…"
          ></textarea>

          <!-- 子标签 -->
          <div class="sub-tabs">
            <button class="stab" :class="{ 'stab--active': activeTab === 'samples' }" @click="activeTab = 'samples'">
              电气样本 ({{ samples.length }})
            </button>
            <button class="stab" :class="{ 'stab--active': activeTab === 'packets' }" @click="activeTab = 'packets'">
              PD 报文 ({{ packets.length }})
            </button>
            <button class="stab" :class="{ 'stab--active': activeTab === 'events' }" @click="activeTab = 'events'">
              事件日志 ({{ events.length }})
            </button>
          </div>

          <!-- 样本表 -->
          <div v-if="activeTab === 'samples'" class="sub-table-wrap">
            <table class="data-table mono" v-if="previewSamples.length > 0">
              <thead>
                <tr>
                  <th>#</th>
                  <th>耗时</th>
                  <th>电压(V)</th>
                  <th>电流(A)</th>
                  <th>功率(W)</th>
                  <th>原始值 (V/A)</th>
                  <th>CC1/CC2</th>
                  <th>PDO</th>
                  <th>状态</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="row in previewSamples" :key="row.id">
                  <td>{{ row.seq }}</td>
                  <td>{{ formatElapsedMs(row.elapsed_ms) }}</td>
                  <td class="col-v">{{ row.voltage.toFixed(2) }}</td>
                  <td class="col-c">{{ row.current.toFixed(2) }}</td>
                  <td class="col-p">{{ row.power.toFixed(2) }}</td>
                  <td>{{ (row.raw_voltage ?? row.voltage).toFixed(2) }}/{{ (row.raw_current ?? row.current).toFixed(2) }}</td>
                  <td>{{ row.cc1.toFixed(1) }}/{{ row.cc2.toFixed(1) }}</td>
                  <td class="col-pdo">{{ row.active_pdo }}</td>
                  <td>{{ sampleStateLabel(row.recording_state) }}</td>
                </tr>
              </tbody>
            </table>
            <div v-else class="tab-empty">{{ loadingDetail ? '加载中...' : '无电气样本数据' }}</div>
            <div v-if="samples.length > previewSamples.length" class="preview-note">
              仅预览前 {{ previewSamples.length }} 条，导出或回放包含全部 {{ samples.length }} 条
            </div>
          </div>

          <!-- 报文表 -->
          <div v-else-if="activeTab === 'packets'" class="sub-table-wrap">
            <table class="data-table mono" v-if="previewPackets.length > 0">
              <thead>
                <tr>
                  <th>#</th>
                  <th>相对时间</th>
                  <th>SOP</th>
                  <th>消息类型</th>
                  <th>电源/数据角色</th>
                  <th>摘要</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="p in previewPackets" :key="p.id">
                  <td>{{ p.packet_index }}</td>
                  <td>{{ p.rel_time }}</td>
                  <td>{{ p.sop }}</td>
                  <td>{{ p.name }}</td>
                  <td>{{ p.power_role }}/{{ p.data_role }}</td>
                  <td class="td-ellipsis" :title="p.summary || p.raw_hex">{{ p.summary || p.raw_hex }}</td>
                </tr>
              </tbody>
            </table>
            <div v-else class="tab-empty">{{ loadingDetail ? '加载中...' : '无 PD 报文数据' }}</div>
            <div v-if="packets.length > previewPackets.length" class="preview-note">
              仅预览前 {{ previewPackets.length }} 条，导出或载入包含全部 {{ packets.length }} 条
            </div>
          </div>

          <!-- 事件时间线 -->
          <div v-else class="sub-table-wrap">
            <div class="event-list" v-if="events.length > 0">
              <div v-for="ev in events" :key="ev.id" class="event-row">
                <span class="ev-time mono">{{ formatTimestamp(ev.recorded_at_ms) }}</span>
                <span class="ev-type">{{ eventLabel(ev.event_type) }}</span>
                <span class="ev-payload mono">{{ ev.payload_json }}</span>
              </div>
            </div>
            <div v-else class="tab-empty">暂无事件记录</div>
          </div>
        </template>

        <div v-else class="detail-empty">
          <Icon icon="mdi:history" class="empty-icon" />
          <div>选择左侧记录查看详情</div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.history-view { display: flex; flex-direction: column; height: 100%; gap: var(--sp-3); }
.panel-header { display: flex; justify-content: space-between; align-items: center; gap: var(--sp-2); flex-shrink: 0; }
.header-left { display: flex; align-items: center; gap: var(--sp-3); min-width: 0; }
.panel-title { font-size: 13px; font-weight: 600; color: var(--ink); white-space: nowrap; }
.db-stats { font-size: 11px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.panel-actions { display: flex; gap: var(--sp-2); flex-shrink: 0; }

.abtn {
  display: inline-flex; align-items: center; gap: 4px;
  font-size: 11px; font-weight: 500; padding: 3px 8px;
  border-radius: var(--r-xs); border: 1px solid var(--hairline);
  background: var(--surface-card); color: var(--body); cursor: pointer;
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.abtn:hover:not(:disabled) { border-color: var(--hairline-strong); background: var(--surface-hover); color: var(--ink); }
.abtn:active:not(:disabled) { transform: scale(0.975); }
.abtn:disabled { opacity: 0.48; cursor: default; }
.abtn--primary { border-color: var(--primary); background: var(--primary); color: var(--on-primary); }
.abtn--primary:hover:not(:disabled) { border-color: var(--primary-active); background: var(--primary-active); color: var(--on-primary); }
.abtn--clear { border-color: var(--hairline); background: var(--surface-card); color: var(--body); }
.abtn--clear:hover:not(:disabled) { border-color: color-mix(in srgb, var(--semantic-error) 50%, transparent); background: var(--semantic-error-soft); color: var(--semantic-error); }

.history-body { display: grid; grid-template-columns: 304px 1fr; gap: var(--sp-3); flex: 1; min-width: 0; min-height: 0; overflow: hidden; }

.session-list-panel, .session-detail-panel {
  background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg);
  padding: var(--sp-3); display: flex; flex-direction: column; overflow: hidden; min-width: 0; min-height: 0; gap: var(--sp-2);
  box-shadow: var(--shadow-card);
  transition: border-color 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.session-list-panel:hover, .session-detail-panel:hover {
  border-color: var(--hairline-strong);
}

.search-wrap { position: relative; display: flex; align-items: center; }
.search-icon { position: absolute; left: 8px; color: var(--muted); font-size: 15px; pointer-events: none; }
.search-input {
  width: 100%; padding: 5px 8px 5px 28px; font-size: 12px;
  background: var(--canvas-soft); border: 1px solid var(--hairline); border-radius: var(--r-sm);
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.search-input:hover { border-color: var(--hairline-strong); }
.search-input:focus { border-color: var(--primary); background: var(--surface-card); }

.session-list { flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: var(--sp-2); padding: 1px 1px 2px; }
.session-card {
  background: var(--surface-card);
  border: 1px solid var(--hairline); border-radius: var(--r-md); padding: 9px 11px;
  cursor: pointer; display: flex; flex-direction: column; gap: 4px;
  transition: border-color 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.session-card:hover {
  background: var(--surface-hover);
  border-color: var(--hairline-strong);
  box-shadow: var(--shadow-card);
  transform: translateY(-1px);
}
.session-card:active { transform: translateY(0) scale(0.988); }
.session-card--active {
  border-color: var(--primary);
  background: var(--primary-soft);
  box-shadow: inset 3px 0 0 var(--primary);
}
.session-card--active:hover {
  border-color: var(--primary);
  background: var(--primary-soft);
  box-shadow: inset 3px 0 0 var(--primary), var(--shadow-card);
  transform: translateY(0);
}

.sc-top { display: flex; justify-content: space-between; align-items: center; gap: 6px; }
.sc-title { font-size: 12px; font-weight: 600; color: var(--ink); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.sc-status { font-size: 9px; font-weight: 600; padding: 1px 6px; border-radius: var(--r-pill); letter-spacing: 0.2px; flex-shrink: 0; }
.status--recording { background: var(--semantic-success-soft); color: var(--semantic-success); }
.status--completed { background: var(--surface-strong); color: var(--muted); }
.status--interrupted { background: var(--semantic-warning-soft); color: var(--semantic-warning); }

.sc-meta, .sc-bottom { display: flex; justify-content: space-between; gap: 6px; font-size: 10px; color: var(--muted); }
.sc-pdo { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--color-voltage); font-weight: 600; }
.sc-power { flex-shrink: 0; color: var(--color-power); font-weight: 600; }

.detail-head { display: flex; flex-direction: column; gap: var(--sp-2); flex-shrink: 0; }
.detail-title-row { display: flex; gap: var(--sp-2); align-items: center; }
.title-input {
  flex: 1; font-size: 13px; font-weight: 600; padding: 5px 9px;
  background: var(--canvas-soft); border: 1px solid var(--hairline); border-radius: var(--r-sm);
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.title-input:hover { border-color: var(--hairline-strong); }
.title-input:focus { border-color: var(--primary); background: var(--surface-card); }
.detail-actions { display: flex; flex-wrap: wrap; gap: var(--sp-2); }

.trace-grid {
  display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px 14px;
  background: var(--canvas-soft); border: 1px solid var(--hairline); border-radius: var(--r-md);
  padding: 10px 12px; flex-shrink: 0; align-items: stretch;
  transition: border-color 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.trace-grid:hover { border-color: var(--hairline-strong); }
.trace-item { display: flex; flex-direction: column; justify-content: center; gap: 2px; min-width: 0; min-height: 32px; }
.t-key { font-size: 9.5px; line-height: 1.2; color: var(--muted); letter-spacing: 0.35px; }
.t-val { font-size: 11px; line-height: 1.35; color: var(--ink); font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.t-muted { color: var(--muted-soft); }

.notes-input {
  width: 100%; resize: vertical; min-height: 44px; max-height: 90px; flex-shrink: 0;
  font-size: 12px; color: var(--ink); background: var(--canvas-soft);
  border: 1px solid var(--hairline); border-radius: var(--r-sm); padding: 6px 9px; outline: none;
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.notes-input:hover { border-color: var(--hairline-strong); }
.notes-input:focus { border-color: var(--primary); background: var(--surface-card); }

.sub-tabs { display: flex; gap: var(--sp-2); border-bottom: 1px solid var(--hairline-soft); padding-bottom: 6px; flex-shrink: 0; }
.stab {
  font-size: 11px; font-weight: 500; padding: 3px 10px; border-radius: var(--r-xs);
  color: var(--muted); cursor: pointer;
  transition: background 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.stab:hover:not(.stab--active) { color: var(--ink); background: var(--surface-hover); }
.stab:active { transform: scale(0.97); }
.stab--active { color: var(--on-primary); background: var(--primary); font-weight: 600; }

.sub-table-wrap { flex: 1; overflow: auto; background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-md); }
.data-table { width: 100%; border-collapse: collapse; font-size: 11px; }
.data-table th {
  position: sticky; top: 0; background: var(--canvas-soft); color: var(--muted);
  text-align: left; font-weight: 600; letter-spacing: 0.2px; padding: 6px 8px; border-bottom: 1px solid var(--hairline); white-space: nowrap;
}
.data-table tbody tr { transition: background 0.14s ease; }
.data-table tbody tr:hover { background: var(--surface-hover); }
.data-table td { padding: 4px 8px; border-bottom: 1px solid var(--hairline-soft); color: var(--body); white-space: nowrap; }
.col-v { color: var(--color-voltage) !important; font-weight: 600; }
.col-c { color: var(--color-current) !important; font-weight: 600; }
.col-p { color: var(--color-power) !important; font-weight: 600; }
.col-pdo { color: var(--ink) !important; font-weight: 500; }
.td-ellipsis { max-width: 240px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.preview-note { padding: 6px 8px; font-size: 10px; color: var(--muted); text-align: center; background: var(--canvas-soft); border-top: 1px solid var(--hairline-soft); }

.event-list { display: flex; flex-direction: column; }
.event-row {
  display: grid; grid-template-columns: 136px 84px minmax(0, 1fr); gap: 8px; padding: 5px 10px;
  border-bottom: 1px solid var(--hairline-soft); font-size: 11px; align-items: center;
  transition: background 0.14s ease;
}
.event-row:hover { background: var(--surface-hover); }
.ev-time { color: var(--muted); font-size: 10px; }
.ev-type { font-weight: 600; color: var(--ink); }
.ev-payload { color: var(--body); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 10px; }

.list-empty, .detail-empty, .tab-empty {
  flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center;
  gap: 6px; color: var(--muted-soft); font-size: 12px; padding: 24px; text-align: center;
}
.empty-icon { font-size: 32px; }
.empty-hint { font-size: 11px; }

@media (max-width: 900px) {
  .history-body { grid-template-columns: 1fr; }
  .trace-grid { grid-template-columns: 1fr; }
}
</style>
