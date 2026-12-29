<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from 'vue'
import { useRoute } from 'vue-router'
import { Icon } from '@iconify/vue'
import PacketTable from '@/components/sections/PacketTable.vue'
import PacketDetailPanel from '@/components/sections/PacketDetailPanel.vue'
import { usePdPackets } from '@/composables/usePdPackets'
import { useExport } from '@/composables/useExport'
import { useToast } from '@/composables/useToast'
import { useDataStore } from '@/stores'
import { lookupVendor } from '@/utils/vendorDb'
import type { PacketItem } from '@/types'

const route = useRoute()
const toast = useToast()

const {
  sortOrder, selectedPacket, showImportModal, showFilterMenu, roleFilter,
  importText, blockedTypes, selectedDetail,
  seenCtrl, seenData, seenExt, seenOther, displayPackets,
  selectPacket, toggleBlock, blockGroup, unblockGroup, cycleRole,
  handleImportFile, handleImportText, handleExport, clearPackets,
  parseImportedPackets, syncImportState,
} = usePdPackets()

const hasFilter = computed(() => blockedTypes.value.size > 0 || roleFilter.value !== 'all')
const filterGroups = computed(() => ([
  { key: 'ctrl', title: '控制消息', items: seenCtrl.value },
  { key: 'data', title: '数据消息', items: seenData.value },
  { key: 'ext', title: '扩展消息', items: seenExt.value },
  { key: 'other', title: '其他', items: seenOther.value },
]).filter(g => g.items.length > 0))
const isDefaultFilter = computed(() =>
  roleFilter.value === 'all'
  && blockedTypes.value.size === 1
  && blockedTypes.value.has('GoodCRC')
)
function resetFilter() {
  blockedTypes.value = new Set(['GoodCRC'])
  roleFilter.value = 'all'
}
function groupBadge(items: string[]): string {
  const visible = items.filter(t => !blockedTypes.value.has(t)).length
  return visible < items.length ? `${visible}/${items.length}` : String(items.length)
}

// 切换路由时关闭过滤菜单
watch(() => route.path, () => { showFilterMenu.value = false })

const { importFromText } = useExport()
const dataStore = useDataStore()

/** 充电头 / DisplayPort Alt Mode 身份概览（支持时展示） */
const sourceVendor = computed(() => lookupVendor(dataStore.sourceInfo.vid))
const hasSourceSummary = computed(() =>
  dataStore.sourceInfo.vid !== '--'
  || dataStore.sourceInfo.pid !== '--'
  || dataStore.sourceInfo.power !== '--'
  || (dataStore.sourceInfo.manufacturer && dataStore.sourceInfo.manufacturer !== '--')
)
const dpStatusSummary = computed(() => {
  const pkts = dataStore.packets as PacketItem[]
  let pin = ''
  let hpd = ''
  let connected = false
  for (let i = pkts.length - 1; i >= 0; i--) {
    const dp = pkts[i].detail?.vdm?.dp_detail
    if (!dp) continue
    connected = true
    if (!pin && dp.kind === 'DP Configure') {
      const f = dp.fields.find(x => x.key === 'Pin Assignment')
      if (f) pin = f.value
    }
    if (!hpd && (dp.kind === 'DP Status' || dp.kind === 'DP Attention')) {
      const f = dp.fields.find(x => x.key === 'HPD State')
      if (f) hpd = f.value
    }
    if (pin && hpd) break
  }
  if (!connected) return null
  return { pin: pin || '已识别 DP', hpd }
})

// 拖放导入
const isDragOver = ref(false)
function onDragOver(e: DragEvent) {
  if (!e.dataTransfer?.types?.includes('Files')) return
  e.preventDefault()
  isDragOver.value = true
}
function onDragLeave(e: DragEvent) {
  if (e.relatedTarget === null) isDragOver.value = false
}
async function onDrop(e: DragEvent) {
  e.preventDefault(); isDragOver.value = false
  const file = e.dataTransfer?.files?.[0]
  if (!file) return
  try {
    const text = await file.text()
    const imported = importFromText(text)
    if (!imported) {
      toast.warning('无法识别的 PD 报文 CSV 格式')
      return
    }
    const newPackets = await parseImportedPackets(imported)
    dataStore.setPackets(newPackets)
    syncImportState()
    toast.success(`已导入 ${newPackets.length} 条报文`)
  } catch (err) {
    toast.error(`导入失败：${String(err)}`)
  }
}

onMounted(() => {
  document.addEventListener('dragover', onDragOver)
  document.addEventListener('dragleave', onDragLeave)
  document.addEventListener('drop', onDrop)
})
onUnmounted(() => {
  document.removeEventListener('dragover', onDragOver)
  document.removeEventListener('dragleave', onDragLeave)
  document.removeEventListener('drop', onDrop)
})
</script>

<template>
  <div class="pdo-view" :class="{ 'pdo-view--dragover': isDragOver }">
    <div v-if="isDragOver" class="drop-overlay">
      <Icon icon="mdi:file-upload-outline" class="drop-icon" />
      <span>释放文件以导入 PD 日志</span>
    </div>
    <!-- 顶部工具栏 -->
    <div class="panel-header">
      <span class="panel-title">PD 协议日志</span>
      <div class="panel-actions">
        <button class="abtn" @click="handleImportFile">导入</button>
        <button class="abtn" title="粘贴 CSV 文本导入 PD 报文" @click="showImportModal = true">粘贴</button>
        <button class="abtn" @click="handleExport">导出</button>
        <button class="abtn abtn--clear" title="归档当前记录并同时清空主页与 PD 日志" @click="clearPackets">清空</button>
      </div>
    </div>

    <!-- 设备 / DP 握手身份概览（捕获到对应报文时自动展示） -->
    <div v-if="hasSourceSummary || dpStatusSummary" class="identity-strip">
      <div v-if="hasSourceSummary" class="id-card">
        <span class="id-role id-role--src">充电头</span>
        <span class="id-main">{{ dataStore.sourceInfo.manufacturer && dataStore.sourceInfo.manufacturer !== '--' ? dataStore.sourceInfo.manufacturer : (sourceVendor !== '--' ? sourceVendor : dataStore.sourceInfo.vid) }}</span>
        <span class="id-meta mono">
          <template v-if="dataStore.sourceInfo.vid !== '--'">{{ dataStore.sourceInfo.vid }}</template>
          <template v-if="dataStore.sourceInfo.pid !== '--'"> · PID {{ dataStore.sourceInfo.pid }}</template>
          <template v-if="dataStore.sourceInfo.product_type !== '--' && dataStore.sourceInfo.product_type !== 'Not a UFP/Cable'"> · {{ dataStore.sourceInfo.product_type }}</template>
          <template v-if="dataStore.sourceInfo.power !== '--'"> · {{ dataStore.sourceInfo.power }}</template>
        </span>
      </div>
      <div v-if="dpStatusSummary" class="id-card">
        <span class="id-role id-role--dp">DP</span>
        <span class="id-main">{{ dpStatusSummary.pin }}</span>
        <span v-if="dpStatusSummary.hpd" class="id-meta mono">HPD {{ dpStatusSummary.hpd }}</span>
      </div>
    </div>

    <!-- 主体：左侧报文列表 + 右侧详情 -->
    <div class="pdo-body">
      <div class="log-panel">
        <PacketTable
          :packets="displayPackets" :selected="selectedPacket" :sort-order="sortOrder"
          :has-filter="hasFilter"
          @select="selectPacket($event)"
          @toggle-sort="sortOrder = sortOrder === 'asc' ? 'desc' : 'asc'"
          @toggle-filter="showFilterMenu = !showFilterMenu"
          @toggle-role="cycleRole()"
        />
        <!-- 过滤菜单遮罩（点击空白处关闭） -->
        <div v-if="showFilterMenu" class="filter-backdrop" @click="showFilterMenu = false"></div>
        <!-- 过滤菜单 -->
        <Transition name="filter-menu">
          <div v-if="showFilterMenu" class="filter-menu" @click.stop>
            <div class="fm-head">
              <div class="fm-head-left">
                <span class="fm-title">消息筛选</span>
                <span v-if="filterGroups.length > 0" class="fm-status">
                  {{ blockedTypes.size > 0 ? `已隐藏 ${blockedTypes.size} 项` : '显示全部' }}
                </span>
              </div>
              <div class="fm-head-acts">
                <button
                  v-if="filterGroups.length > 0"
                  class="fm-btn"
                  :disabled="isDefaultFilter"
                  @click="resetFilter"
                >重置筛选</button>
                <button class="fm-btn fm-btn--close" @click="showFilterMenu = false">关闭</button>
              </div>
            </div>
            <div v-if="filterGroups.length > 0" class="fm-body">
              <div v-for="group in filterGroups" :key="group.key" class="fg">
                <div class="fg-head">
                  <div class="fg-title-wrap">
                    <span class="fg-title">{{ group.title }}</span>
                    <span class="fg-count">{{ groupBadge(group.items) }}</span>
                  </div>
                  <div class="fg-acts">
                    <button class="fg-act" @click="unblockGroup(group.items)">全选</button>
                    <button class="fg-act" @click="blockGroup(group.items)">全不选</button>
                  </div>
                </div>
                <label v-for="t in group.items" :key="t" class="fi" :class="{ 'fi--muted': blockedTypes.has(t) }">
                  <input type="checkbox" :checked="!blockedTypes.has(t)" @change="toggleBlock(t)" />
                  <span class="fi-label">{{ t }}</span>
                </label>
              </div>
            </div>
            <div v-else class="fm-empty">
              <div class="fm-empty-icon">
                <Icon icon="mdi:filter-off-outline" />
              </div>
              <div class="fm-empty-title">暂无可筛选的消息类型</div>
              <div class="fm-empty-desc">捕获或导入 PD 报文后可按类型筛选</div>
            </div>
          </div>
        </Transition>
      </div>

      <!-- 报文详情面板 -->
      <PacketDetailPanel :selected-packet="selectedPacket" :detail="selectedDetail" />
    </div>

    <!-- 粘贴导入弹窗 -->
    <Teleport to="body">
      <Transition name="pdo-import-modal">
        <div v-if="showImportModal" class="modal-bg" @click.self="showImportModal = false">
          <div class="modal">
            <div class="modal-head">
              <span class="modal-title">粘贴导入 PD 日志</span>
              <button class="modal-x" aria-label="关闭" @click="showImportModal = false"><Icon icon="mdi:close" /></button>
            </div>
            <div class="modal-body">
              <textarea
                v-model="importText"
                class="modal-textarea"
                placeholder="粘贴 PD 报文 CSV 内容…&#10;格式：序号,时间,Raw"
              ></textarea>
              <div class="modal-hint">
                <Icon icon="mdi:information-outline" class="modal-hint-icon" />
                <span>支持逗号分隔格式：序号,时间,Raw（十六进制报文）</span>
              </div>
            </div>
            <div class="modal-foot">
              <button class="mbtn mbtn--cancel" @click="showImportModal = false">取消</button>
              <button class="mbtn mbtn--ok" :disabled="!importText.trim()" @click="handleImportText">确认导入</button>
            </div>
          </div>
        </div>
      </Transition>
    </Teleport>
  </div>
</template>

<style scoped>
.pdo-view { display: flex; flex-direction: column; height: 100%; gap: var(--sp-3); position: relative; }
.pdo-view--dragover { outline: 2px dashed var(--primary); outline-offset: -4px; border-radius: var(--r-lg); }
.drop-overlay { position: absolute; inset: 0; z-index: 30; background: color-mix(in srgb, var(--surface-card) 88%, transparent); backdrop-filter: blur(2px); border-radius: var(--r-lg); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--sp-2); color: var(--primary); font-size: 13px; font-weight: 600; pointer-events: none; }
.drop-icon { font-size: 32px; }
.panel-header { display: flex; justify-content: space-between; align-items: center; flex-shrink: 0; }
.panel-title { font-size: 13px; font-weight: 600; color: var(--ink); }
.panel-actions { display: flex; gap: var(--sp-2); }

.abtn { font-size: 11px; font-weight: 500; padding: 3px 9px; border-radius: var(--r-xs); border: 1px solid var(--hairline); background: var(--surface-card); color: var(--body); cursor: pointer; transition: all 0.12s; }
.abtn:hover { border-color: var(--primary); color: var(--primary); background: var(--primary-soft); }
.abtn--clear { border-color: var(--hairline); background: var(--surface-card); color: var(--body); }
.abtn--clear:hover:not(:disabled) { border-color: color-mix(in srgb, var(--semantic-error) 50%, transparent); background: var(--semantic-error-soft); color: var(--semantic-error); }

.identity-strip { display: flex; flex-wrap: wrap; gap: var(--sp-2); flex-shrink: 0; }
.id-card {
  display: inline-flex; align-items: center; gap: 7px; min-width: 0; max-width: 100%;
  background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-md);
  padding: 5px 10px; box-shadow: var(--shadow-card); font-size: 11px;
}
.id-role { font-size: 9px; font-weight: 700; padding: 1px 6px; border-radius: var(--r-pill); flex-shrink: 0; }
.id-role--src { background: var(--pdo-epr-fixed-bg); color: var(--pdo-epr-fixed-fg); }
.id-role--dp { background: var(--pdo-avs-bg); color: var(--pdo-avs-fg); }
.id-main { font-weight: 600; color: var(--ink); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.id-meta { font-size: 10px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

.pdo-body { display: grid; grid-template-columns: 1fr 1fr; gap: var(--sp-3); flex: 1; overflow: hidden; }

.log-panel { background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg); padding: var(--sp-3); overflow: hidden; display: flex; flex-direction: column; min-width: 0; position: relative; }

/* 过滤菜单遮罩 */
.filter-backdrop { position: fixed; inset: 0; z-index: 9; }

/* 过滤菜单 */
.filter-menu {
  position: absolute; top: 44px; left: 12px; right: 12px; z-index: 10;
  display: flex; flex-direction: column;
  max-height: 320px; overflow: hidden;
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-md);
  box-shadow: var(--shadow-hover);
  transform-origin: top center;
}
.filter-menu-enter-active {
  transition: opacity 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.filter-menu-leave-active {
  transition: opacity 0.13s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.13s cubic-bezier(0.22, 1, 0.36, 1);
}
.filter-menu-enter-from,
.filter-menu-leave-to {
  opacity: 0;
  transform: translateY(-6px) scale(0.98);
}

.fm-head {
  position: sticky; top: 0; z-index: 2; flex-shrink: 0;
  display: flex; justify-content: space-between; align-items: center; gap: var(--sp-2);
  padding: 8px 12px;
  background: var(--canvas-soft);
  border-bottom: 1px solid var(--hairline);
}
.fm-head-left { display: flex; align-items: center; gap: 8px; min-width: 0; }
.fm-title { font-size: 11px; font-weight: 600; color: var(--ink); white-space: nowrap; }
.fm-status {
  font-size: 10px; font-weight: 500; color: var(--muted);
  padding: 1px 6px; border-radius: var(--r-pill);
  background: var(--surface-strong); white-space: nowrap;
}
.fm-head-acts { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }
.fm-btn {
  font-size: 10px; font-weight: 500; padding: 2px 7px;
  border-radius: var(--r-xs); border: 1px solid transparent;
  background: transparent; color: var(--muted); cursor: pointer;
  transition: background 0.12s ease, color 0.12s ease, border-color 0.12s ease;
}
.fm-btn:hover:not(:disabled) { background: var(--surface-hover); color: var(--ink); border-color: var(--hairline); }
.fm-btn:active:not(:disabled) { transform: scale(0.96); }
.fm-btn:disabled { opacity: 0.4; cursor: not-allowed; }
.fm-btn--close { color: var(--body); border-color: var(--hairline); background: var(--surface-card); }
.fm-btn--close:hover { border-color: var(--hairline-strong); color: var(--ink); }

.fm-body { flex: 1; overflow-y: auto; }
.fg { border-bottom: 1px solid var(--hairline); padding-bottom: 4px; }
.fg:last-child { border-bottom: none; }
.fg-head {
  display: flex; justify-content: space-between; align-items: center;
  padding: 8px 12px 4px;
}
.fg-title-wrap { display: flex; align-items: center; gap: 6px; }
.fg-title { font-size: 10px; font-weight: 600; color: var(--muted); letter-spacing: 0.3px; }
.fg-count {
  font-size: 9px; font-weight: 600; font-family: var(--font-mono);
  color: var(--muted-soft); background: var(--surface-strong);
  padding: 1px 5px; border-radius: var(--r-pill); line-height: 1.3;
}
.fg-acts { display: flex; gap: 8px; }
.fg-act {
  font-size: 10px; font-weight: 500; color: var(--muted);
  cursor: pointer; background: none; border: none; padding: 1px 3px;
  border-radius: var(--r-xs);
  transition: color 0.12s ease, background 0.12s ease;
}
.fg-act:hover { color: var(--ink); background: var(--surface-hover); }

.fi {
  display: flex; align-items: center; gap: 8px;
  font-size: 11px; padding: 5px 12px 5px 14px;
  cursor: pointer; color: var(--body);
  border-top: 1px solid var(--hairline-soft);
  transition: background-color 0.12s ease, color 0.12s ease;
}
.fg-head + .fi { border-top-color: transparent; }
.fi:hover { background: var(--surface-hover); color: var(--ink); }
.fi--muted { color: var(--muted-soft); }
.fi input[type='checkbox'] {
  width: 13px; height: 13px; margin: 0;
  cursor: pointer; accent-color: var(--primary); flex-shrink: 0;
}
.fi-label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

.fm-empty {
  display: flex; flex-direction: column; align-items: center; justify-content: center;
  gap: 6px; padding: 32px 20px; text-align: center;
}
.fm-empty-icon {
  width: 36px; height: 36px; border-radius: var(--r-md);
  display: flex; align-items: center; justify-content: center;
  background: var(--canvas-soft); border: 1px solid var(--hairline-soft);
  color: var(--muted-soft); font-size: 18px; margin-bottom: 2px;
}
.fm-empty-title { font-size: 12px; font-weight: 600; color: var(--body); }
.fm-empty-desc { font-size: 11px; color: var(--muted-soft); line-height: 1.4; }

/* 粘贴导入弹窗 */
.modal-bg {
  position: fixed; inset: 0; z-index: 1000;
  background: rgba(9, 9, 11, 0.38);
  backdrop-filter: blur(2px);
  display: flex; align-items: center; justify-content: center;
}
.modal {
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-xl);
  width: 500px; max-width: 90vw;
  overflow: hidden;
  box-shadow: 0 24px 64px rgba(0, 0, 0, 0.16);
}
[data-theme='dark'] .modal-bg { background: rgba(0, 0, 0, 0.62); }
[data-theme='dark'] .modal { box-shadow: 0 24px 64px rgba(0, 0, 0, 0.45); }

.pdo-import-modal-enter-active,
.pdo-import-modal-leave-active {
  transition: opacity 0.17s cubic-bezier(0.22, 1, 0.36, 1);
}
.pdo-import-modal-enter-active .modal,
.pdo-import-modal-leave-active .modal {
  transition: transform 0.17s cubic-bezier(0.22, 1, 0.36, 1),
              opacity 0.17s cubic-bezier(0.22, 1, 0.36, 1);
}
.pdo-import-modal-leave-active,
.pdo-import-modal-leave-active .modal {
  transition-duration: 0.14s;
}
.pdo-import-modal-enter-from,
.pdo-import-modal-leave-to {
  opacity: 0;
}
.pdo-import-modal-enter-from .modal,
.pdo-import-modal-leave-to .modal {
  opacity: 0;
  transform: translateY(6px) scale(0.97);
}

.modal-head { display: flex; justify-content: space-between; align-items: center; padding: var(--sp-4) var(--sp-5); border-bottom: 1px solid var(--hairline); }
.modal-title { font-size: 15px; font-weight: 600; color: var(--ink); }
.modal-x {
  width: 28px; height: 28px; border-radius: var(--r-sm);
  display: flex; align-items: center; justify-content: center;
  color: var(--muted); cursor: pointer;
  transition: background 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.modal-x:hover { background: var(--surface-hover); color: var(--ink); }
.modal-x:active { transform: scale(0.92); }
.modal-body { padding: var(--sp-4) var(--sp-5); display: flex; flex-direction: column; gap: var(--sp-2); }
.modal-textarea {
  width: 100%; min-height: 200px; resize: vertical;
  font-family: var(--font-mono); font-size: 12px; color: var(--ink);
  background: var(--canvas-soft); border: 1px solid var(--hairline);
  border-radius: var(--r-sm); padding: var(--sp-3);
  outline: none; line-height: 1.6;
  transition: border-color 0.15s ease, box-shadow 0.15s ease;
}
.modal-textarea::placeholder { color: var(--muted-soft); }
.modal-textarea:focus { border-color: var(--primary); box-shadow: 0 0 0 2px var(--primary-soft); }
.modal-hint {
  display: flex; align-items: center; gap: 5px;
  font-size: 11px; color: var(--muted-soft); line-height: 1.4;
}
.modal-hint-icon { font-size: 13px; flex-shrink: 0; }
.modal-foot { display: flex; justify-content: flex-end; gap: var(--sp-2); padding: var(--sp-3) var(--sp-5); border-top: 1px solid var(--hairline); background: var(--canvas-soft); }
.mbtn {
  font-size: 13px; font-weight: 500; padding: 6px 16px;
  border-radius: var(--r-pill); cursor: pointer;
  transition: background 0.14s ease, border-color 0.14s ease, color 0.14s ease, opacity 0.14s ease, transform 0.12s ease;
}
.mbtn:active:not(:disabled) { transform: scale(0.97); }
.mbtn:disabled { opacity: 0.42; cursor: not-allowed; }
.mbtn--cancel { border: 1px solid var(--hairline); background: var(--surface-card); color: var(--body); }
.mbtn--cancel:hover:not(:disabled) { border-color: var(--hairline-strong); background: var(--surface-hover); color: var(--ink); }
.mbtn--ok { border: 1px solid var(--primary); background: var(--primary); color: var(--on-primary); }
.mbtn--ok:hover:not(:disabled) { background: var(--primary-active); border-color: var(--primary-active); }

@media (max-width: 768px) { .pdo-body { grid-template-columns: 1fr; } }
</style>
