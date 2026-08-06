import { onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useDeviceStore, useDataStore, useSettingsStore } from '@/stores'
import { useDragState } from '@/composables/useDragState'
import type { DeviceInfo, ElectricalData, ProcessedPacket, ParsedPdo, CableInfo, SourceInfo } from '@/types'

// 模块级共享状态 — 多个组件调用 useHid() 时共享同一组定时器和标志
let readTimer: ReturnType<typeof setTimeout> | null = null
let readActive = false
let electricalTimer: ReturnType<typeof setInterval> | null = null
let streamTimer: ReturnType<typeof setInterval> | null = null
let autoConnectTimer: ReturnType<typeof setInterval> | null = null
let errorCount = 0
const MAX_ERRORS = 50

export function useHid() {
  const deviceStore = useDeviceStore()
  const dataStore = useDataStore()
  const settingsStore = useSettingsStore()
  const { dragging } = useDragState()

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
        const gotData: boolean = await invoke('hid_read_decode', {
          currentThreshold: threshold,
          debugEnabled: settingsStore.debugMode,
        })
        errorCount = 0
        // 拖动期间跳过电气刷新（Rust 端仍在采集缓存，不丢数据）
        if (gotData && !dragging.value) {
          void refreshElectrical()
        }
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
        // 拖动期间降频，减少 IPC 抢占拖动的系统模态循环
        const delay = dragging.value ? 200 : 20
        readTimer = setTimeout(tick, delay)
      }
    }

    tick()
  }

  function stopReadLoop() {
    readActive = false
    if (readTimer) { clearTimeout(readTimer); readTimer = null }
  }

  async function refreshElectrical() {
    if (!deviceStore.isConnected || dragging.value) return
    try {
      const elec = await invoke<ElectricalData>('get_electrical')
      if (!elec) return
      dataStore.updateElectrical({
        voltage: elec.voltage,
        current: elec.current,
        power: elec.power,
        cc1: elec.cc1,
        cc2: elec.cc2,
        d_plus: elec.d_plus,
        d_minus: elec.d_minus,
      })
      // 持续 EMA 平滑，每秒提交一个图表点
      dataStore.smoothData(elec)
      if (dataStore.shouldCommitChart()) {
        const pauseThreshold = settingsStore.currentThreshold || 0
        const startThreshold = settingsStore.startThreshold || 0
        const delaySeconds = settingsStore.delayPause || 0
        dataStore.addChartPoint(elec, pauseThreshold, startThreshold, settingsStore.recordingMode, delaySeconds)
      }
    } catch (_) {}
  }

  async function refreshStream() {
    if (!deviceStore.isConnected || dragging.value) return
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

      const pkts = await invoke<ProcessedPacket[]>('get_packets')
      if (pkts && pkts.length > 0) {
        dataStore.setPackets(pkts.map(p => ({
          index: p.index, time: p.time, name: p.name, raw: p.raw, sop: p.sop, detail: p.detail,
        })))
      }
    } catch (_) {}
  }

  // 数据轮询 - 统一读取后端状态，并按显示频率分流
  function startPoll() {
    stopPoll()
    electricalTimer = setInterval(() => {
      void refreshElectrical()
    }, 1000)
    streamTimer = setInterval(() => {
      void refreshStream()
    }, 200)
    void refreshElectrical()
    void refreshStream()
  }

  function stopPoll() {
    if (electricalTimer) { clearInterval(electricalTimer); electricalTimer = null }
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
