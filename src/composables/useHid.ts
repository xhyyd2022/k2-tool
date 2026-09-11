import { onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useDeviceStore, useDataStore, useSettingsStore } from '@/stores'
import type { DeviceInfo, ElectricalData, ProcessedPacket, ParsedPdo, CableInfo, SourceInfo } from '@/types'

// 模块级共享状态 — 多个组件调用 useHid() 时共享同一组定时器和标志
let readTimer: ReturnType<typeof setTimeout> | null = null
let readActive = false
let displayTimer: ReturnType<typeof setInterval> | null = null
let streamTimer: ReturnType<typeof setInterval> | null = null
let autoConnectTimer: ReturnType<typeof setInterval> | null = null
let errorCount = 0
const MAX_ERRORS = 50

// 数据读取与 UI 刷新解耦：
//  - 读取循环（~20ms）只负责让后端解码/缓存，不触碰 Vue 状态
//  - 显示定时器按固定节拍拉取缓存 → 平滑 → 发布，与真实读取频率无关
const DISPLAY_INTERVAL = 100
const STREAM_INTERVAL = 300
const READ_INTERVAL = 20
let lastPacketVersion = -1
// 防止单次 IPC 较慢时定时器重入、堆积重复请求
let electricalBusy = false
let streamBusy = false

export function useHid() {
  const deviceStore = useDeviceStore()
  const dataStore = useDataStore()
  const settingsStore = useSettingsStore()

  async function scanDevices() {
    try {
      const devices = await invoke<DeviceInfo[]>('hid_list_devices')
      deviceStore.availableDevices = devices
      if (devices.length === 1) {
        await connectDevice()
      } else {
        deviceStore.showDeviceList = true
      }
    } catch (e) {
      deviceStore.setError(String(e))
    }
  }

  async function connectDevice() {
    deviceStore.isConnecting = true
    try {
      const info = await invoke<DeviceInfo>('hid_connect')
      deviceStore.setDevice(info)
      errorCount = 0
      lastPacketVersion = -1
      startReadLoop()
      startPoll()
    } catch (e) {
      deviceStore.setError(String(e))
    } finally {
      deviceStore.isConnecting = false
    }
  }

  async function disconnect() {
    stopReadLoop()
    stopPoll()
    try { await invoke('hid_disconnect') } catch (_) {}
    deviceStore.disconnect()
    dataStore.resetLive()
  }

  // HID 读取循环 - 连接后一直运行，后端负责解码
  // 使用 setTimeout 自调度，避免多个 invoke 排队堆积
  function startReadLoop() {
    stopReadLoop()
    errorCount = 0
    readActive = true

    async function tick() {
      if (!readActive || !deviceStore.isConnected) { stopReadLoop(); return }
      try {
        const threshold = settingsStore.currentThreshold || 0
        await invoke('hid_read_decode', {
          currentThreshold: threshold,
          debugEnabled: settingsStore.debugMode,
        })
        errorCount = 0
      } catch (e) {
        errorCount++
        if (errorCount >= MAX_ERRORS) {
          stopReadLoop()
          stopPoll()
          deviceStore.disconnect()
          dataStore.resetLive()
          return
        }
      }
      if (readActive) {
        readTimer = setTimeout(tick, READ_INTERVAL)
      }
    }

    tick()
  }

  function stopReadLoop() {
    readActive = false
    if (readTimer) { clearTimeout(readTimer); readTimer = null }
  }

  async function refreshElectrical() {
    if (!deviceStore.isConnected || electricalBusy) return
    electricalBusy = true
    try {
      const elec = await invoke<ElectricalData>('get_electrical')
      if (!elec) return
      // 原始帧进入 EMA，再把平滑结果发布给实时显示
      dataStore.smoothData(elec)
      dataStore.publishElectrical()
      // 每秒提交一个图表点（使用发布后的平滑值）
      if (dataStore.shouldCommitChart()) {
        const pauseThreshold = settingsStore.currentThreshold || 0
        const startThreshold = settingsStore.startThreshold || 0
        const delaySeconds = settingsStore.delayPause || 0
        dataStore.addChartPoint(elec, pauseThreshold, startThreshold, settingsStore.recordingMode, delaySeconds)
      }
    } catch (_) {
    } finally {
      electricalBusy = false
    }
  }

  async function refreshStream() {
    if (!deviceStore.isConnected || streamBusy) return
    streamBusy = true
    try {
      const pdos = await invoke<ParsedPdo[]>('get_pdos')
      if (pdos && pdos.length > 0) {
        dataStore.setPdos(pdos)
      }

      const cable = await invoke<CableInfo>('get_cable_info')
      if (cable) dataStore.setCableInfo(cable)

      const active = await invoke<string>('get_active_pdo')
      if (active && active !== '--') {
        dataStore.setActivePdo(active)
        dataStore.setHandshake(active) // 后端已格式化: "FIX 12V 3A"
      }
      const pdoIdx = await invoke<number | null>('get_active_pdo_index')
      if (pdoIdx !== null) {
        dataStore.setActivePdoIndex(pdoIdx)
      }

      const source = await invoke<SourceInfo>('get_source_info')
      if (source) dataStore.setSourceInfo(source)

      const rev = await invoke<string>('get_spec_rev')
      if (rev && rev !== '--') dataStore.setSpecRev(rev)

      // 报文列表可能很大：仅在后端版本号变化时才拉取，避免周期性重复序列化
      const packetVersion = await invoke<number>('get_packet_version')
      if (packetVersion !== lastPacketVersion) {
        lastPacketVersion = packetVersion
        const pkts = await invoke<ProcessedPacket[]>('get_packets')
        if (pkts && pkts.length > 0) {
          dataStore.setPackets(pkts.map(p => ({
            index: p.index, time: p.time, name: p.name, raw: p.raw, sop: p.sop, detail: p.detail,
          })))
        }
      }
    } catch (_) {
    } finally {
      streamBusy = false
    }
  }

  // 数据轮询 - 统一读取后端状态，并按显示频率分流
  // 显示刷新与读取频率解耦：显示固定 10Hz，PD 状态 3Hz
  function startPoll() {
    stopPoll()
    displayTimer = setInterval(() => {
      void refreshElectrical()
    }, DISPLAY_INTERVAL)
    streamTimer = setInterval(() => {
      void refreshStream()
    }, STREAM_INTERVAL)
    void refreshElectrical()
    void refreshStream()
  }

  function stopPoll() {
    if (displayTimer) { clearInterval(displayTimer); displayTimer = null }
    if (streamTimer) { clearInterval(streamTimer); streamTimer = null }
  }

  /** 启动自动连接轮询 — 未连接时每秒检测设备，单设备自动连接 */
  function startAutoConnect() {
    stopAutoConnect()
    autoConnectTimer = setInterval(async () => {
      if (deviceStore.isConnected || deviceStore.isConnecting) return
      try {
        const devices = await invoke<DeviceInfo[]>('hid_list_devices')
        if (devices.length === 1) {
          // 单设备，自动连接
          deviceStore.availableDevices = devices
          await connectDevice()
        } else if (devices.length > 1) {
          // 多设备，显示选择面板
          deviceStore.availableDevices = devices
          deviceStore.showDeviceList = true
        }
      } catch (_) {}
    }, 1000)
  }

  function stopAutoConnect() {
    if (autoConnectTimer) { clearInterval(autoConnectTimer); autoConnectTimer = null }
  }

  onUnmounted(() => {
    stopReadLoop()
    stopPoll()
    stopAutoConnect()
  })

  return { scanDevices, connectDevice, disconnect, startAutoConnect, stopAutoConnect }
}
