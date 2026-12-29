import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useExport } from './useExport'
import { useToast } from './useToast'
import { useSessionActions } from './useSessionActions'
import { useDataStore, useDeviceStore } from '@/stores'
import type { ParsedPdPacket, PacketItem, CableInfo, SourceInfo, VdmDetail } from '@/types'

/** 控制消息类型 */
const CTRL_MSGS = ['GoodCRC','GotoMin','Accept','Reject','Ping','PS_RDY','Get_Source_Cap','Get_Sink_Cap','Get_Status','Get_PPS_Status','Get_Source_Cap_Extended','Get_Sink_Cap_Extended','Get_Country_Codes','Get_Source_Info','Get_Revision','DR_Swap','PR_Swap','VCONN_Swap','FR_Swap','Data_Reset','Data_Reset_Complete','Wait','Soft_Reset','Hard_Reset','Not_Supported']

/** 数据消息类型 */
const DATA_MSGS = ['Source_Capabilities','Sink_Capabilities','Request','BIST','Battery_Status','Alert','Get_Country_Info','Enter_USB','Vendor_Defined','EPR_Request','EPR_Mode','Source_Info','Revision']

/** 扩展消息类型 */
const EXT_MSGS = ['Source_Capabilities_Extended','Sink_Capabilities_Extended','Status','PPS_Status','Battery_Capabilities','Get_Manufacturer_Info','Manufacturer_Info','Get_Battery_Cap','Get_Battery_Status','Country_Info','Country_Codes','Extended_Control','Security_Request','Security_Response','Firmware_Update_Request','Firmware_Update_Response','EPR_Source_Capabilities','EPR_Sink_Capabilities','Vendor_Defined_Extended']

/** 消息类型 → 电源角色映射 */
const ROLE_MAP: Record<string, string> = {
  'Source_Capabilities': 'src', 'EPR_Source_Capabilities': 'src', 'Source_Capabilities_Extended': 'src',
  'Source_Info': 'src', 'PS_RDY': 'src', 'Accept': 'src',
  'Sink_Capabilities': 'snk', 'EPR_Sink_Capabilities': 'snk', 'Sink_Capabilities_Extended': 'snk',
  'Request': 'snk', 'EPR_Request': 'snk', 'Battery_Status': 'snk',
}

/** 持久化筛选状态 — 模块级变量，页面切换不丢失 */
const sortOrder = ref<'asc' | 'desc'>('desc')
const showFilterMenu = ref(false)
const roleFilter = ref<'all' | 'src' | 'snk'>('all')
const blockedTypes = ref<Set<string>>(new Set(['GoodCRC']))

/**
 * PD 报文管理
 * 负责：报文解析、过滤、排序、导入导出
 */
export function usePdPackets() {
  const dataStore = useDataStore()
  const deviceStore = useDeviceStore()
  const { exportPdLog, importFromFile, importFromText } = useExport()
  const { clearAndArchive } = useSessionActions()
  const toast = useToast()

  const selectedPacket = ref<number | null>(null)
  const showImportModal = ref(false)
  const importText = ref('')
  const selectedDetail = ref<ParsedPdPacket | null>(null)

  // ----- 消息类型分组（基于实际接收到的包） -----

  const seenTypes = computed(() => new Set((dataStore.packets as PacketItem[]).map(p => p.name)))
  const seenCtrl = computed(() => CTRL_MSGS.filter(t => seenTypes.value.has(t)))
  const seenData = computed(() => DATA_MSGS.filter(t => seenTypes.value.has(t)))
  const seenExt = computed(() => EXT_MSGS.filter(t => seenTypes.value.has(t)))
  const seenOther = computed(() => {
    const all = new Set([...CTRL_MSGS, ...DATA_MSGS, ...EXT_MSGS])
    return [...seenTypes.value].filter(t => !all.has(t))
  })

  // ----- 过滤和排序 -----

  /** 过滤后的报文列表（排除被屏蔽的类型和角色过滤） */
  const filteredPackets = computed(() => {
    let list = (dataStore.packets as PacketItem[]).filter(p => !blockedTypes.value.has(p.name))
    if (roleFilter.value !== 'all') list = list.filter(p => ROLE_MAP[p.name] === roleFilter.value)
    return sortOrder.value === 'desc' ? [...list].reverse() : list
  })

  /** 传递给 PacketTable 的显示数据 */
  const displayPackets = computed(() => {
    return filteredPackets.value.map(p => ({
      index: p.index,
      time: p.time,
      name: p.name,
      raw: p.raw,
      sop: p.sop,
      power_role: p.detail?.header?.power_role ?? '',
      data_role: p.detail?.header?.data_role ?? '',
    }))
  })

  // ----- 操作 -----

  /** 选中一个报文，加载详情 */
  function selectPacket(index: number) {
    selectedPacket.value = index
    const pkt = (dataStore.packets as PacketItem[]).find(p => p.index === index)
    selectedDetail.value = pkt?.detail ?? null
  }

  /** 切换消息类型过滤 */
  function toggleBlock(type: string) {
    if (blockedTypes.value.has(type)) blockedTypes.value.delete(type)
    else blockedTypes.value.add(type)
  }

  /** 批量屏蔽/取消屏蔽 */
  function blockGroup(types: string[]) { types.forEach(t => blockedTypes.value.add(t)) }
  function unblockGroup(types: string[]) { types.forEach(t => blockedTypes.value.delete(t)) }

  /** 循环切换电源角色过滤 */
  function cycleRole() {
    const cycle = ['all', 'src', 'snk'] as const
    roleFilter.value = cycle[(cycle.indexOf(roleFilter.value) + 1) % cycle.length]
  }

  // ----- 导入导出 -----

  /** 批量从原始十六进制解析导入的报文（一次 IPC，自动携带 Source_Capabilities 上下文） */
  async function parseImportedPackets(imported: { index: number; time: string; raw: string }[]): Promise<PacketItem[]> {
    if (imported.length === 0) return []
    const details = await invoke<ParsedPdPacket[]>('parse_pd_packets', {
      rawHexList: imported.map(p => p.raw),
    })
    return imported.map((p, i) => {
      const detail = details[i]
      return {
        index: p.index,
        time: p.time,
        name: detail?.message_name ?? 'Unknown',
        raw: p.raw,
        sop: detail?.sop ?? 'SOP',
        detail,
      }
    })
  }

  /** 从文件导入 PD 日志 */
  async function handleImportFile() {
    const content = await importFromFile()
    if (!content) return
    const imported = importFromText(content)
    if (!imported) {
      toast.warning('无法识别的 PD 报文 CSV 格式')
      return
    }
    try {
      const newPackets = await parseImportedPackets(imported)
      dataStore.setPackets(newPackets)
      syncImportState()
      toast.success(`已导入 ${newPackets.length} 条报文`)
    } catch (e) {
      toast.error(`导入解析失败：${String(e)}`)
    }
  }

  /** 从粘贴文本导入 PD 日志 */
  async function handleImportText() {
    const imported = importFromText(importText.value)
    if (!imported) {
      toast.warning('无法识别的 PD 报文 CSV 格式')
      return
    }
    try {
      const newPackets = await parseImportedPackets(imported)
      dataStore.setPackets(newPackets)
      syncImportState()
      showImportModal.value = false
      importText.value = ''
      toast.success(`已导入 ${newPackets.length} 条报文`)
    } catch (e) {
      toast.error(`导入解析失败：${String(e)}`)
    }
  }

  /** 导出当前 PD 日志 */
  async function handleExport() {
    try {
      await exportPdLog(dataStore.packets.map(p => ({ index: p.index, time: p.time, raw: p.raw })))
    } catch (e) {
      toast.error(`导出失败：${String(e)}`)
    }
  }

  /** 清除：与主页共用统一的归档/重开逻辑 */
  async function clearPackets() {
    await clearAndArchive()
    selectedPacket.value = null
    selectedDetail.value = null
  }

  // ===== 导入数据 Hydration：从已导入报文提取状态信息 =====

  /** 从 VDM Discover Identity ACK 提取 CableInfo（TS 版 Rust extract_cable_info） */
  function extractCableInfo(vdm: VdmDetail): CableInfo {
    const info: CableInfo = {
      vid: '--', pid: '--', hw_version: '--', fw_version: '--',
      cable_type: '--', latency: '--', max_voltage: '--', resistance: '--',
      input_current: '--', speed: '--', power: '--', length: '--',
    }
    if (vdm.id_header) {
      info.vid = vdm.id_header.usb_vid
      info.pid = vdm.id_header.pid || '--'
      info.cable_type = vdm.id_header.product_type
    }
    if (vdm.product) {
      info.hw_version = vdm.product.hw_version
      info.fw_version = vdm.product.fw_version
    }
    if (vdm.cable_vdo) {
      const cv = vdm.cable_vdo
      info.hw_version = cv.hw_version
      info.fw_version = cv.fw_version
      info.cable_type = cv.cable_type
      info.latency = cv.latency
      info.max_voltage = cv.max_voltage
      info.length = cv.length
      info.input_current = cv.input_current
      // 速度格式化
      info.speed = (() => {
        switch (cv.speed) {
          case 'USB 2.0': return 'USB 2.0'
          case 'USB 3.2 Gen1': return '5Gbps'
          case 'USB 3.2/USB4 Gen2': return '20Gbps'
          case 'USB4 Gen3': return '40Gbps'
          case 'USB4 Gen4': return '80Gbps'
          default: return cv.speed || '--'
        }
      })()
      // 只显示线缆支持的最大协议功率：EPR 按 48V × current（如 5A → 240W），SPR 按 min(V, 20V) × current
      const currentA = cv.input_current.startsWith('5A') ? 5 : cv.input_current.startsWith('3A') ? 3 : 0
      const voltageV = cv.max_voltage === '50V' ? 50 : cv.max_voltage === '40V' ? 40
        : cv.max_voltage === '30V' ? 30 : cv.max_voltage === '20V' ? 20 : 0
      if (currentA > 0 && voltageV > 0) {
        const maxPower = cv.epr_capable ? currentA * 48 : currentA * Math.min(voltageV, 20)
        info.power = `${maxPower}W`
      }
    }
    return info
  }

  /** 从 VDM Discover Identity ACK 提取 SourceInfo */
  function extractSourceInfo(vdm: VdmDetail): SourceInfo {
    const info: SourceInfo = {
      vid: '--', pid: '--', bcd_device: '--', hw_version: '--', fw_version: '--',
      product_type: '--', speed: '--', power: '--', manufacturer: '--',
    }
    if (vdm.id_header) {
      info.vid = vdm.id_header.usb_vid
      info.pid = vdm.id_header.pid || '--'
      info.bcd_device = vdm.id_header.bcd_device || '--'
      info.product_type = (vdm.id_header.dfp_product_type && vdm.id_header.dfp_product_type !== '--' && vdm.id_header.dfp_product_type !== 'Not a DFP')
        ? vdm.id_header.dfp_product_type
        : vdm.id_header.product_type
    }
    if (vdm.ama_vdo) {
      info.hw_version = vdm.ama_vdo.hw_version
      info.fw_version = vdm.ama_vdo.fw_version
      info.speed = vdm.ama_vdo.latency
    }
    return info
  }

  /**
   * 扫描已导入报文，提取状态信息并同步到 dataStore
   * 按时间顺序：最后一次出现的 VDM / Source_Capabilities / Request 决定当前状态
   */
  function syncImportState() {
    const pkts = dataStore.packets as PacketItem[]
    if (pkts.length === 0) return

    let cableInfo: CableInfo | null = null
    let sourceInfo: SourceInfo | null = null
    let pdos: Parameters<typeof dataStore.setPdos>[0] = []
    let handshake = '--'
    let specRev = '--'

    // 第一遍: 找最后的 VDM 和 Source_Capabilities
    for (let i = pkts.length - 1; i >= 0; i--) {
      const p = pkts[i]
      const d = p.detail
      if (!d) continue

      // VDM Discover Identity ACK
      if (d.vdm && d.vdm.command === 'Discover Identity' && d.vdm.vdm_type === 'ACK') {
        if ((p.sop === "SOP'" || p.sop === "SOP''") && !cableInfo) {
          cableInfo = extractCableInfo(d.vdm)
        } else if (p.sop === 'SOP' && !sourceInfo) {
          sourceInfo = extractSourceInfo(d.vdm)
        }
      }

      // SCEDB / Manufacturer_Info 补充充电头厂商信息
      if ((d.message_name === 'Source_Capabilities_Extended' || d.message_name === 'Manufacturer_Info') && d.fields?.length) {
        if (!sourceInfo) {
          sourceInfo = {
            vid: '--', pid: '--', bcd_device: '--', hw_version: '--', fw_version: '--',
            product_type: '--', speed: '--', power: '--', manufacturer: '--',
          }
        }
        for (const f of d.fields) {
          if (f.key === 'VID' && sourceInfo.vid === '--') sourceInfo.vid = f.value
          if (f.key === 'PID' && sourceInfo.pid === '--') sourceInfo.pid = f.value
          if (f.key === 'Source PDP' && sourceInfo.power === '--') sourceInfo.power = f.value
          if (f.key === 'Manufacturer' && (!sourceInfo.manufacturer || sourceInfo.manufacturer === '--')) sourceInfo.manufacturer = f.value
          if (f.key === 'HW / FW') {
            const [hw, fw] = f.value.split('/').map(s => s.trim())
            if (hw && sourceInfo.hw_version === '--') sourceInfo.hw_version = hw
            if (fw && sourceInfo.fw_version === '--') sourceInfo.fw_version = fw
          }
        }
      }

      // Source_Capabilities → PDO 列表（取最完整的，chunk 重组失败时可能是部分数据）
      if (d.message_name === 'Source_Capabilities' || d.message_name === 'EPR_Source_Capabilities') {
        if (d.pdos.length > pdos.length) {
          pdos = d.pdos
        }
      }

      // PD 版本
      if (d.header && d.header.spec_rev !== '1.0' && specRev === '--') {
        specRev = `PD ${d.header.spec_rev}`
      }

      if (cableInfo && sourceInfo && pdos.length && specRev !== '--') break
    }

    // 第二遍: 找最后一个 Request，用 ObjPos 匹配 PDO → handshake
    let activeObjPos: number | null = null
    for (let i = pkts.length - 1; i >= 0; i--) {
      const p = pkts[i]
      const d = p.detail
      if (!d || (d.message_name !== 'Request' && d.message_name !== 'EPR_Request')) continue

      const rdoPdo = d.pdos[0]
      if (!rdoPdo) continue
      const objPos = rdoPdo.index

      // 向前查找最近的 Source_Capabilities，匹配 RDO ObjPos
      // 如果最近的 caps 不含目标 PDO（chunk 重组失败导致部分数据），继续向前找更完整的
      let matchedVoltage = ''
      let matchedType = ''
      for (let j = i - 1; j >= 0; j--) {
        const prev = pkts[j]
        if (!prev.detail) continue
        if (prev.detail.message_name === 'Source_Capabilities' || prev.detail.message_name === 'EPR_Source_Capabilities') {
          const ref = prev.detail.pdos.find(pdo => pdo.index === objPos)
          if (ref) {
            matchedVoltage = ref.voltage
            matchedType = ref.pdo_type
            break // 找到匹配，退出
          }
          // 未找到 → 继续向前查找（chunk 消息可能只有部分 PDO）
        }
      }

      // 补全 Fixed RDO 电压（来自 Source Cap），避免原地修改 dataStore.packets
      const rawVolt = rdoPdo.voltage && rdoPdo.voltage !== '-' ? rdoPdo.voltage : ''
      const resolvedVolt = rawVolt || matchedVoltage

      // 格式化 handshake（与 Rust hid.rs 格式对齐: "TYPE VV A/AA"）
      // 保留 EPR 前缀用于颜色区分，只去掉 SPR
      const shortType = (matchedType || rdoPdo.pdo_type)
        .replace('SPR ', '').trim()
      const voltVal = resolvedVolt.replace(/\.00$/, '').replace('-', '~')
      const volt = voltVal ? `${voltVal}V` : '--'
      const rawCurr = rdoPdo.current && rdoPdo.current !== '-' ? rdoPdo.current : ''
      const currVal = rawCurr.replace(/\.00$/, '')
      const curr = currVal.includes('W') ? currVal : (currVal ? `${currVal}A` : '--')
      handshake = `${shortType} ${volt} ${curr}`
      activeObjPos = objPos
      break
    }

    // 回写 dataStore — 仅在设备未连接时写入，避免覆盖主页面的实时数据
    if (!deviceStore.isConnected) {
      if (cableInfo) dataStore.setCableInfo(cableInfo)
      if (sourceInfo) dataStore.setSourceInfo(sourceInfo)
      if (pdos.length) dataStore.setPdos(pdos)
      if (handshake !== '--') {
        dataStore.setActivePdo(handshake)
        dataStore.setHandshake(handshake)
        dataStore.setActivePdoIndex(activeObjPos)
      }
      if (specRev !== '--') dataStore.setSpecRev(specRev)
    }
  }

  return {
    // 状态
    sortOrder, selectedPacket, showImportModal, showFilterMenu, roleFilter,
    importText, blockedTypes, selectedDetail,
    // 计算属性
    seenCtrl, seenData, seenExt, seenOther, filteredPackets, displayPackets,
    // 方法
    selectPacket, toggleBlock, blockGroup, unblockGroup, cycleRole,
    handleImportFile, handleImportText, handleExport, clearPackets,
    parseImportedPackets, syncImportState,
  }
}
