<script setup lang="ts">
import { ref, watch, onMounted, onUnmounted } from 'vue'
import { useRoute } from 'vue-router'
import { Icon } from '@iconify/vue'
import PacketTable from '@/components/sections/PacketTable.vue'
import PacketDetailPanel from '@/components/sections/PacketDetailPanel.vue'
import { usePdPackets } from '@/composables/usePdPackets'
import { useExport } from '@/composables/useExport'
import { useToast } from '@/composables/useToast'
import { useDataStore } from '@/stores'

const route = useRoute()
const toast = useToast()

const {
  sortOrder, selectedPacket, showImportModal, showFilterMenu,
  importText, blockedTypes, selectedDetail,
  seenCtrl, seenData, seenExt, seenOther, displayPackets,
  selectPacket, toggleBlock, blockGroup, unblockGroup, cycleRole,
  handleImportFile, handleImportText, handleExport, clearPackets,
  parseImportedPackets, syncImportState,
} = usePdPackets()

// 切换路由时关闭过滤菜单
watch(() => route.path, () => { showFilterMenu.value = false })

const { importFromText } = useExport()
const dataStore = useDataStore()

// 拖放导入
const isDragOver = ref(false)
function onDragOver(e: DragEvent) { e.preventDefault(); isDragOver.value = true }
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
      toast.warning('未能识别的 PD CSV 格式')
      return
    }
    const newPackets = await parseImportedPackets(imported)
    dataStore.setPackets(newPackets)
    syncImportState()
    toast.success(`已导入 ${newPackets.length} 条记录`)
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
      <span class="panel-title">PDO 协议日志</span>
      <div class="panel-actions">
        <button class="abtn" @click="handleImportFile">导入</button>
        <button class="abtn" @click="showImportModal = true">粘贴</button>
        <button class="abtn" @click="handleExport">导出</button>
        <button class="abtn abtn--clear" @click="clearPackets">清除</button>
      </div>
    </div>

    <!-- 主体：左侧报文列表 + 右侧详情 -->
    <div class="pdo-body">
      <div class="log-panel">
        <PacketTable
          :packets="displayPackets" :selected="selectedPacket" :sort-order="sortOrder"
          @select="selectPacket($event)"
          @toggle-sort="sortOrder = sortOrder === 'asc' ? 'desc' : 'asc'"
          @toggle-filter="showFilterMenu = !showFilterMenu"
          @toggle-role="cycleRole()"
        />
        <!-- 过滤菜单遮罩（点击空白处关闭） -->
        <div v-if="showFilterMenu" class="filter-backdrop" @click="showFilterMenu = false"></div>
        <!-- 过滤菜单 -->
        <div v-if="showFilterMenu" class="filter-menu" @click.stop>
          <div v-if="seenCtrl.length" class="fg">
            <div class="fg-head"><span class="fg-title">控制消息</span><div class="fg-acts"><button class="fg-act" @click="unblockGroup(seenCtrl)">全选</button><button class="fg-act" @click="blockGroup(seenCtrl)">全不选</button></div></div>
            <label v-for="t in seenCtrl" :key="t" class="fi"><input type="checkbox" :checked="!blockedTypes.has(t)" @change="toggleBlock(t)" /><span>{{ t }}</span></label>
          </div>
          <div v-if="seenData.length" class="fg">
            <div class="fg-head"><span class="fg-title">数据消息</span><div class="fg-acts"><button class="fg-act" @click="unblockGroup(seenData)">全选</button><button class="fg-act" @click="blockGroup(seenData)">全不选</button></div></div>
            <label v-for="t in seenData" :key="t" class="fi"><input type="checkbox" :checked="!blockedTypes.has(t)" @change="toggleBlock(t)" /><span>{{ t }}</span></label>
          </div>
          <div v-if="seenExt.length" class="fg">
            <div class="fg-head"><span class="fg-title">扩展消息</span><div class="fg-acts"><button class="fg-act" @click="unblockGroup(seenExt)">全选</button><button class="fg-act" @click="blockGroup(seenExt)">全不选</button></div></div>
            <label v-for="t in seenExt" :key="t" class="fi"><input type="checkbox" :checked="!blockedTypes.has(t)" @change="toggleBlock(t)" /><span>{{ t }}</span></label>
          </div>
          <div v-if="seenOther.length" class="fg">
            <div class="fg-head"><span class="fg-title">其他</span><div class="fg-acts"><button class="fg-act" @click="unblockGroup(seenOther)">全选</button><button class="fg-act" @click="blockGroup(seenOther)">全不选</button></div></div>
            <label v-for="t in seenOther" :key="t" class="fi"><input type="checkbox" :checked="!blockedTypes.has(t)" @change="toggleBlock(t)" /><span>{{ t }}</span></label>
          </div>
        </div>
      </div>

      <!-- 报文详情面板 -->
      <PacketDetailPanel :selected-packet="selectedPacket" :detail="selectedDetail" />
    </div>

    <!-- 粘贴导入弹窗 -->
    <Teleport to="body">
      <div v-if="showImportModal" class="modal-bg" @click.self="showImportModal = false">
        <div class="modal">
          <div class="modal-head">
            <span class="modal-title">导入 CSV 数据</span>
            <button class="modal-x" @click="showImportModal = false"><Icon icon="mdi:close" /></button>
          </div>
          <div class="modal-body">
            <textarea v-model="importText" class="modal-textarea" placeholder="粘贴 CSV 内容...&#10;格式: 序号,时间,Raw"></textarea>
          </div>
          <div class="modal-foot">
            <button class="mbtn mbtn--cancel" @click="showImportModal = false">取消</button>
            <button class="mbtn mbtn--ok" @click="handleImportText">确认导入</button>
          </div>
        </div>
      </div>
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

.abtn { font-size: 11px; font-weight: 500; padding: 3px 8px; border-radius: var(--r-xs); border: 1px solid var(--hairline); background: var(--surface-card); color: var(--body); cursor: pointer; transition: all 0.12s; }
.abtn:hover { border-color: var(--primary); color: var(--primary); }
.abtn--clear { border-color: color-mix(in srgb, var(--semantic-error) 30%, transparent); background: color-mix(in srgb, var(--semantic-error) 5%, transparent); }
.abtn--clear:hover { border-color: var(--semantic-error); color: var(--semantic-error); }

.pdo-body { display: grid; grid-template-columns: 1fr 1fr; gap: var(--sp-3); flex: 1; overflow: hidden; }

.log-panel { background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg); padding: var(--sp-3); overflow: hidden; display: flex; flex-direction: column; min-width: 0; position: relative; }

/* 过滤菜单遮罩 */
.filter-backdrop { position: fixed; inset: 0; z-index: 9; }
/* 过滤菜单 */
.filter-menu { position: absolute; top: 40px; left: 10px; right: 10px; background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-md); box-shadow: var(--shadow-hover); max-height: 300px; overflow-y: auto; z-index: 10; }
.fg { border-bottom: 1px solid var(--hairline-soft); }
.fg:last-child { border-bottom: none; }
.fg-head { display: flex; justify-content: space-between; align-items: center; padding: 6px 10px 2px; }
.fg-title { font-size: 10px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.3px; }
.fg-acts { display: flex; gap: 8px; }
.fg-act { font-size: 10px; color: var(--primary); cursor: pointer; background: none; border: none; padding: 0; }
.fg-act:hover { text-decoration: underline; }
.fi { display: flex; align-items: center; gap: 6px; font-size: 11px; padding: 2px 10px 2px 14px; cursor: pointer; color: var(--body); }
.fi input { cursor: pointer; }

/* 粘贴导入弹窗 */
.modal-bg { position: fixed; inset: 0; background: rgba(12,10,9,0.4); display: flex; align-items: center; justify-content: center; z-index: 1000; }
.modal { background: var(--surface-card); border-radius: var(--r-xl); width: 500px; max-width: 90vw; box-shadow: 0 24px 64px rgba(0,0,0,0.16); }
	[data-theme='dark'] .modal-bg { background: rgba(0,0,0,0.6); }
	[data-theme='dark'] .modal { box-shadow: 0 24px 64px rgba(0,0,0,0.4); }
.modal-head { display: flex; justify-content: space-between; align-items: center; padding: var(--sp-4); border-bottom: 1px solid var(--hairline); }
.modal-title { font-size: 15px; font-weight: 600; color: var(--ink); }
.modal-x { width: 28px; height: 28px; border-radius: var(--r-sm); display: flex; align-items: center; justify-content: center; color: var(--muted); cursor: pointer; }
.modal-x:hover { background: var(--surface-hover); color: var(--ink); }
.modal-body { padding: var(--sp-4); }
.modal-textarea { width: 100%; min-height: 200px; resize: vertical; font-family: var(--font-mono); font-size: 12px; color: var(--ink); background: var(--canvas-soft); border: 1px solid var(--hairline); border-radius: var(--r-sm); padding: var(--sp-3); outline: none; line-height: 1.6; }
.modal-textarea:focus { border-color: var(--primary); }
.modal-foot { display: flex; justify-content: flex-end; gap: var(--sp-2); padding: var(--sp-3) var(--sp-4); border-top: 1px solid var(--hairline); }
.mbtn { font-size: 13px; font-weight: 500; padding: 6px 16px; border-radius: var(--r-pill); cursor: pointer; transition: all 0.1s; }
.mbtn--cancel { border: 1px solid var(--hairline); background: var(--surface-card); color: var(--body); }
.mbtn--cancel:hover { border-color: var(--hairline-strong); color: var(--ink); }
.mbtn--ok { border: 1px solid var(--primary); background: var(--primary); color: var(--on-primary); }
.mbtn--ok:hover { background: var(--primary-active); }

@media (max-width: 768px) { .pdo-body { grid-template-columns: 1fr; } }
</style>
