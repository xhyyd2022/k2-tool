import { onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useDeviceStore, useDataStore, useSettingsStore } from '@/stores'
import type { DeviceInfo, ElectricalData, ProcessedPacket, ParsedPdo, CableInfo, SourceInfo, DbInfo, ElectricalSampleRow } from '@/types'

// 模块级共享状态 — 多个组件调用 useHid() 时共享同一组定时器和标志
let readTimer: ReturnType<typeof setTimeout> | null = null
let readActive = false
let displayTimer: ReturnType<typeof setInterval> | null = null
let streamTimer: ReturnType<typeof setInterval> | null = null
let autoConnectTimer: ReturnType<typeof setInterval> | null = null
let consumerCount = 0
let errorCount = 0
const MAX_ERRORS = 50

const DISPLAY_INTERVAL = 100
const STREAM_INTERVAL = 300
const READ_INTERVAL = 20
let lastPacketVersion = -1
let lastPacketIndex = 0
let electricalBusy = false
let streamBusy = false
let autoStartingSession = false
let pendingAutoStart: Promise<void> | null = null
let sessionEpoch = 0
let sessionTransitionDepth = 0
let autoConnecting = false

export function bumpSessionEpoch() {
  sessionEpoch++
}

export function beginSessionTransition() {
  sessionEpoch++
  sessionTransitionDepth++
}

export function endSessionTransition() {
  sessionTransitionDepth = Math.max(0, sessionTransitionDepth - 1)
}

export async function waitForPendingSessionStart() {
  if (pendingAutoStart) {
    await pendingAutoStart
  }
}

export function resetPacketCursor() {
  lastPacketVersion = -1
  lastPacketIndex = 0
}

export function useHid() {
  const deviceStore = useDeviceStore()
  const dataStore = useDataStore()
  const settingsStore = useSettingsStore()

  consumerCount++

  async function scanDevices() {
    try {
      const devices = await invoke<DeviceInfo[]>('hid_list_devices')
      deviceStore.availableDevices = devices
      if (devices.length === 1) {
        await connectDevice(devices[0].path)
      } else {
        deviceStore.showDeviceList = true
      }
    } catch (e) {
      deviceStore.setError(String(e))
    }
  }

  async function connectDevice(path?: string) {
    deviceStore.isConnecting = true
    try {
      const info = await invoke<DeviceInfo>('hid_connect', {
        path: path ?? null,
      })
      deviceStore.setDevice(info)
      deviceStore.showDeviceList = false
      errorCount = 0
      lastPacketVersion = -1
      lastPacketIndex = 0
      // 连接时暂不创建空会话；仅在真正开始录制（自动模式到达电流阈值或手动点击开始）或自动模式收到新 PD 报文时创建
      bumpSessionEpoch()
      dataStore.setActiveSession(null, null)
      if (settingsStore.recordingMode === 'auto') {
        dataStore.resumeRecording()
      }
      startReadLoop()
      startPoll()
    } catch (e) {
      deviceStore.setError(String(e))
    } finally {
      deviceStore.isConnecting = false
    }
  }

  async function disconnect(reason = 'device_disconnect') {
    stopReadLoop()
    stopPoll()
    beginSessionTransition()
    try {
      await waitForPendingSessionStart()
      try { await invoke('hid_disconnect', { reason }) } catch (_) {}
      deviceStore.disconnect()
      dataStore.resetLive()
      dataStore.setActiveSession(null, null)
      lastPacketVersion = -1
      lastPacketIndex = 0
    } finally {
      endSessionTransition()
    }
  }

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
      } catch {
        errorCount++
        if (errorCount >= MAX_ERRORS) {
          stopReadLoop()
          stopPoll()
          void invoke('hid_disconnect', { reason: 'read_error' }).catch(() => {})
          deviceStore.disconnect()
          dataStore.resetLive()
          dataStore.setActiveSession(null, null)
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

  function ensureActiveSession(trigger: 'recording' | 'pd' = 'recording'): Promise<void> {
    if (
      !deviceStore.isConnected
      || !settingsStore.autoSaveDb
      || dataStore.activeSessionId !== null
      || autoStartingSession
      || sessionTransitionDepth > 0
    ) {
      return pendingAutoStart ?? Promise.resolve()
    }

    autoStartingSession = true
    const epoch = sessionEpoch
    const task = (async () => {
      try {
        const [id, uid] = await invoke<[number, string]>('db_start_session', {
          recordingMode: settingsStore.recordingMode,
        })
        const aborted =
          epoch !== sessionEpoch
          || !deviceStore.isConnected
          || !settingsStore.autoSaveDb
          || dataStore.activeSessionId !== null
          || (trigger === 'recording' && !dataStore.isRecording && dataStore.packets.length === 0)
          || (trigger === 'pd' && (dataStore.userPaused || dataStore.userStopped || settingsStore.recordingMode !== 'auto'))
        if (aborted) {
          await invoke('db_end_session', { reason: 'aborted' }).catch(() => {})
          return
        }
        dataStore.setActiveSession(id, uid)
      } catch (e) {
        console.error('Failed to start database session', e)
      } finally {
        autoStartingSession = false
        pendingAutoStart = null
      }
    })()

    pendingAutoStart = task
    return task
  }

  async function refreshElectrical() {
    if (!deviceStore.isConnected || electricalBusy) return
    electricalBusy = true
    try {
      const elec = await invoke<ElectricalData>('get_electrical')
      if (!elec) return
      dataStore.smoothData(elec)
      dataStore.publishElectrical()
      if (dataStore.shouldCommitChart()) {
        const pauseThreshold = settingsStore.currentThreshold || 0
        const startThreshold = settingsStore.startThreshold || 0
        const delaySeconds = settingsStore.delayPause || 0
        dataStore.addChartPoint(elec, pauseThreshold, startThreshold, settingsStore.recordingMode, delaySeconds)
        // 若录制已开始但当前没有活动会话（如自动模式在清除/结束后重新触发电流阈值），自动新建会话
        if (settingsStore.autoSaveDb && dataStore.isRecording && dataStore.activeSessionId === null) {
          void ensureActiveSession('recording')
        }
        // 默认将每秒采样写入数据库（含平滑值、原始值、CC/D+/D-、当前协商档位与录制状态）
        if (settingsStore.autoSaveDb && dataStore.activeSessionId !== null) {
          const disp = dataStore.electrical
          void invoke('db_record_electrical_sample', {
            sample: {
              voltage: disp.voltage,
              current: disp.current,
              power: disp.power,
              raw_voltage: elec.voltage,
              raw_current: elec.current,
              raw_power: elec.power,
              cc1: elec.cc1,
              cc2: elec.cc2,
              d_plus: elec.d_plus,
              d_minus: elec.d_minus,
              active_pdo: dataStore.activePdo || '--',
              recording_state: (dataStore.recordingStatus === 'recording' || dataStore.recordingStatus === 'countdown')
                ? 'recording'
                : (dataStore.recordingStatus === 'paused' ? 'paused' : 'idle'),
            },
          }).catch(() => {})
        }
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
        dataStore.setHandshake(active)
      }
      const pdoIdx = await invoke<number | null>('get_active_pdo_index')
      if (pdoIdx !== null) {
        dataStore.setActivePdoIndex(pdoIdx)
      }

      const source = await invoke<SourceInfo>('get_source_info')
      if (source) dataStore.setSourceInfo(source)

      const rev = await invoke<string>('get_spec_rev')
      if (rev && rev !== '--') dataStore.setSpecRev(rev)

      let hasNewPackets = false
      // 报文列表增量拉取：避免每次新包都全量序列化整个历史列表
      const packetVersion = await invoke<number>('get_packet_version')
      if (packetVersion !== lastPacketVersion) {
        const isFirstSync = lastPacketVersion === -1
        lastPacketVersion = packetVersion
        if (isFirstSync) {
          const pkts = await invoke<ProcessedPacket[]>('get_packets')
          if (pkts && pkts.length > 0) {
            dataStore.setPackets(pkts.map(p => ({
              index: p.index, time: p.time, name: p.name, raw: p.raw, sop: p.sop, detail: p.detail,
            })))
            lastPacketIndex = pkts[pkts.length - 1].index
            hasNewPackets = true
          } else {
            dataStore.setPackets([])
            lastPacketIndex = 0
          }
        } else {
          const newPkts = await invoke<ProcessedPacket[]>('get_packets_since', { sinceIndex: lastPacketIndex })
          if (newPkts && newPkts.length > 0) {
            dataStore.appendPackets(newPkts.map(p => ({
              index: p.index, time: p.time, name: p.name, raw: p.raw, sop: p.sop, detail: p.detail,
            })))
            lastPacketIndex = newPkts[newPkts.length - 1].index
            hasNewPackets = true
          } else if (dataStore.packets.length > 0) {
            // 后端可能执行了 clear_packets，检查是否为空
            const allPkts = await invoke<ProcessedPacket[]>('get_packets')
            if (!allPkts || allPkts.length === 0) {
              dataStore.setPackets([])
              lastPacketIndex = 0
            }
          } else if (lastPacketIndex > 0) {
            lastPacketIndex = 0
          }
        }
      }

      if (
        hasNewPackets
        && settingsStore.recordingMode === 'auto'
        && !dataStore.userPaused
        && !dataStore.userStopped
        && settingsStore.autoSaveDb
        && dataStore.activeSessionId === null
      ) {
        void ensureActiveSession('pd')
      }
    } catch (_) {
    } finally {
      streamBusy = false
    }
  }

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

  /** 启动自动连接轮询 — 未连接时每秒检测设备，自动连接第一台接入的设备 */
  function startAutoConnect() {
    stopAutoConnect()
    autoConnectTimer = setInterval(async () => {
      if (autoConnecting || deviceStore.isConnected || deviceStore.isConnecting) return
      autoConnecting = true
      try {
        const devices = await invoke<DeviceInfo[]>('hid_list_devices')
        if (devices.length >= 1) {
          deviceStore.availableDevices = devices
          await connectDevice(devices[0].path)
        }
      } catch (_) {
      } finally {
        autoConnecting = false
      }
    }, 1000)
  }

  function stopAutoConnect() {
    if (autoConnectTimer) { clearInterval(autoConnectTimer); autoConnectTimer = null }
  }

  // 仅当最后一个调用方卸载时才停止全局定时器，避免子组件卸载中断采集
  onUnmounted(() => {
    consumerCount = Math.max(0, consumerCount - 1)
    if (consumerCount === 0) {
      stopReadLoop()
      stopPoll()
      stopAutoConnect()
    }
  })

  /** 页面刷新 (F5) 后从 Rust 后端与 SQLite 恢复完整现场与采集循环 */
  async function hydrateFromBackend(): Promise<boolean> {
    let restoredChart = false
    try {
      const status = await invoke<DeviceInfo | null>('hid_get_status')
      if (status) {
        deviceStore.setDevice(status)
        try {
          const dbInfo = await invoke<DbInfo>('db_get_info')
          dataStore.setActiveSession(dbInfo.active_session_id, dbInfo.active_session_uid)
          if (dbInfo.active_session_id !== null) {
            const rows = await invoke<ElectricalSampleRow[]>('db_load_session_samples', {
              sessionId: dbInfo.active_session_id,
              limit: 50000,
              offset: 0,
            })
            if (rows && rows.length > 0) {
              const fmt = (ms: number) => {
                const sec = Math.max(0, Math.round(ms / 1000))
                const h = Math.floor(sec / 3600)
                const m = Math.floor((sec % 3600) / 60)
                const s = sec % 60
                return h > 0
                  ? `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
                  : `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
              }
              dataStore.chartVoltage = rows.map(r => r.voltage)
              dataStore.chartCurrent = rows.map(r => r.current)
              dataStore.chartPower = rows.map(r => r.power)
              dataStore.chartLabels = rows.map(r => fmt(r.elapsed_ms))
              dataStore.restoreChartClock(rows[rows.length - 1].elapsed_ms)
              const lastState = rows[rows.length - 1].recording_state
              if (settingsStore.recordingMode === 'manual' && lastState === 'recording') {
                dataStore.startRecording()
              } else if (settingsStore.recordingMode === 'auto' && lastState === 'paused') {
                dataStore.pauseRecording()
              }
              restoredChart = true
            }
          }
        } catch { /* ignore db errors */ }
      }

      // 无论当前是否连接，都从 Rust 内存中恢复保留的电参 / PDO / 线缆 / 充电头 / 报文
      const elec = await invoke<ElectricalData | null>('get_electrical')
      if (elec) {
        dataStore.smoothData(elec)
        dataStore.publishElectrical()
      }
      const pdos = await invoke<ParsedPdo[]>('get_pdos')
      if (pdos && pdos.length > 0) dataStore.setPdos(pdos)

      const cable = await invoke<CableInfo>('get_cable_info')
      if (cable) dataStore.setCableInfo(cable)

      const source = await invoke<SourceInfo>('get_source_info')
      if (source) dataStore.setSourceInfo(source)

      const active = await invoke<string>('get_active_pdo')
      if (active && active !== '--') {
        dataStore.setActivePdo(active)
        dataStore.setHandshake(active)
      }
      const pdoIdx = await invoke<number | null>('get_active_pdo_index')
      if (pdoIdx !== null) dataStore.setActivePdoIndex(pdoIdx)

      const rev = await invoke<string>('get_spec_rev')
      if (rev && rev !== '--') dataStore.setSpecRev(rev)

      const pktVer = await invoke<number>('get_packet_version')
      const pkts = await invoke<ProcessedPacket[]>('get_packets')
      if (pkts && pkts.length > 0) {
        dataStore.setPackets(pkts.map(p => ({
          index: p.index, time: p.time, name: p.name, raw: p.raw, sop: p.sop, detail: p.detail,
        })))
        lastPacketIndex = pkts[pkts.length - 1].index
      } else {
        lastPacketIndex = 0
      }
      lastPacketVersion = pktVer

      if (status) {
        startReadLoop()
        startPoll()
      }
    } catch { /* ignore outside Tauri */ }
    return restoredChart
  }

  return { scanDevices, connectDevice, disconnect, hydrateFromBackend, startAutoConnect, stopAutoConnect }
}
