import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import type { ElectricalData, ParsedPdo, CableInfo, SourceInfo, PacketItem } from '@/types'

/** 电气数据零值 */
const ZERO_ELECTRICAL: ElectricalData = { voltage: 0, current: 0, power: 0, cc1: 0, cc2: 0, d_plus: 0, d_minus: 0 }

/** 数据线信息默认值 */
const DEFAULT_CABLE_INFO: CableInfo = {
  vid: '--', pid: '--', hw_version: '--', fw_version: '--',
  cable_type: '--', latency: '--', max_voltage: '--', resistance: '--',
  input_current: '--', speed: '--', power: '--', length: '--',
}

/** 充电头信息默认值 */
const DEFAULT_SOURCE_INFO: SourceInfo = {
  vid: '--', pid: '--', hw_version: '--', fw_version: '--',
  product_type: '--', speed: '--', power: '--',
}

/**
 * 核心数据存储
 * 负责：电气数据、图表数据、录制状态、PDO 信息、数据线/充电头信息
 */
export const useDataStore = defineStore('data', () => {
  // ===== 电气数据 =====
  const electrical = ref<ElectricalData>({
    voltage: 0, current: 0, power: 0,
    cc1: 0, cc2: 0, d_plus: 0, d_minus: 0,
  })

  // ===== 协议信息 =====
  const handshakeMode = ref<string>('--')
  const specRev = ref<string>('--')
  const packetCount = ref(0)
  const pdos = ref<ParsedPdo[]>([])
  const activePdo = ref<string>('--')
  const activePdoIndex = ref<number | null>(null)
  const packets = ref<PacketItem[]>([])

  // ===== 设备信息 =====
  const cableInfo = ref<CableInfo>({ ...DEFAULT_CABLE_INFO })
  const sourceInfo = ref<SourceInfo>({ ...DEFAULT_SOURCE_INFO })

  // ===== 图表数据 =====
  const chartVoltage = ref<number[]>([])
  const chartCurrent = ref<number[]>([])
  const chartPower = ref<number[]>([])
  const chartLabels = ref<string[]>([])
  const chartStartTime = ref<number | null>(null)
  const chartEpoch = ref(0)

  // 原始值（后端最新一帧，仅用于平滑输入，不直接显示）
  const rawElectrical = ref<ElectricalData>({ ...ZERO_ELECTRICAL })

  // 平滑值（用于实时数据显示）
  const smoothedVoltage = ref<number | null>(null)
  const smoothedCurrent = ref<number | null>(null)
  const smoothedPower = ref<number | null>(null)
  const recordingPaused = ref(false)

  // ===== 图表系列显隐 =====
  const showVoltage = ref(true)
  const showCurrent = ref(true)
  const showPower = ref(true)

  // ===== 录制状态 =====
  const isRecording = ref(false)
  const manualRecording = ref(false)
  const userPaused = ref(false)
  const userStopped = ref(false)
  const pauseCountdown = ref(0)
  let pauseCountdownTimer: ReturnType<typeof setInterval> | null = null

  /** 统一的录制状态：idle(待机) / recording(录制中) / countdown(暂停倒计时) / paused(已暂停) */
  const recordingStatus = computed<'idle' | 'recording' | 'countdown' | 'paused'>(() => {
    if (isRecording.value) {
      return pauseCountdown.value > 0 ? 'countdown' : 'recording'
    }
    if (userStopped.value) return 'idle'
    if (userPaused.value || recordingPaused.value) return 'paused'
    return 'idle'
  })

  // ===== SQLite 会话追踪 =====
  const activeSessionId = ref<number | null>(null)
  const activeSessionUid = ref<string | null>(null)

  function setActiveSession(id: number | null, uid: string | null) {
    activeSessionId.value = id
    activeSessionUid.value = uid
  }

  // ----- 录制控制 -----

  /** 确保图表时钟已启动（用于手动模式开始或模式切换时保持时间戳有效） */
  function ensureChartClock() {
    chartStarted = true
    if (chartStartTime.value === null) {
      chartStartTime.value = Date.now()
    }
  }

  /** 开始或继续手动录制 */
  function startRecording() {
    isRecording.value = true
    manualRecording.value = true
    userPaused.value = false
    userStopped.value = false
    recordingPaused.value = false
    ensureChartClock()
  }

  /** 暂停当前录制（保留当前会话，可继续或结束） */
  function pauseRecording() {
    isRecording.value = false
    manualRecording.value = false
    userPaused.value = true
    userStopped.value = false
    clearPauseCountdown()
  }

  /** 结束录制并回到待机状态（不触发自动重开，也不显示为已暂停） */
  function endRecording() {
    isRecording.value = false
    manualRecording.value = false
    userPaused.value = false
    userStopped.value = true
    recordingPaused.value = false
    clearPauseCountdown()
  }

  /** 恢复自动录制逻辑 */
  function resumeRecording() {
    userPaused.value = false
    userStopped.value = false
    recordingPaused.value = false
  }

  // ----- 电气数据更新 -----

  /** 更新当前电气数据 */
  function updateElectrical(data: ElectricalData) {
    electrical.value = data
  }

  // ----- 图表数据管理 -----

  /**
   * 指数移动平均平滑
   * @param prev 上一次平滑值
   * @param next 新的原始值
   * @param alpha 平滑系数（0~1，越大越跟手）
   * @returns 平滑后的值
   */
  function smoothValue(prev: number | null, next: number, alpha = 0.35): number {
    if (prev === null) return next
    return prev + (next - prev) * alpha
  }

  /** 清除暂停倒计时 */
  function clearPauseCountdown() {
    if (pauseCountdownTimer) {
      clearInterval(pauseCountdownTimer)
      pauseCountdownTimer = null
    }
    pauseCountdown.value = 0
  }

  /**
   * 根据电流阈值更新录制状态
   * @returns true=可录制, false=应暂停
   */
  function updateRecordingState(
    data: ElectricalData | null = null,
    pauseThreshold = 0,
    startThreshold = 0,
    delaySeconds = 0
  ): boolean {
    const source = data ?? electrical.value

    // 电流高于恢复阈值 → 取消暂停，恢复录制
    if (startThreshold > 0 && source.current >= startThreshold) {
      recordingPaused.value = false
      clearPauseCountdown()
      return true
    }

    // 电流低于暂停阈值
    if (pauseThreshold > 0 && source.current < pauseThreshold) {
      // 首次触发时启动延迟倒计时
      if (delaySeconds > 0 && pauseCountdown.value === 0 && !recordingPaused.value && isRecording.value) {
        pauseCountdown.value = delaySeconds
        if (pauseCountdownTimer) clearInterval(pauseCountdownTimer)
        pauseCountdownTimer = setInterval(() => {
          pauseCountdown.value--
          if (pauseCountdown.value <= 0) {
            clearPauseCountdown()
            recordingPaused.value = true
            isRecording.value = false
          }
        }, 1000)
        return true
      }
      // 倒计时结束或无延迟 → 暂停
      if (delaySeconds === 0 || pauseCountdown.value <= 0) {
        recordingPaused.value = true
        return false
      }
      // 倒计时中 → 继续录制
      return true
    }

    // 介于两个阈值之间 → 保持当前状态
    return !recordingPaused.value
  }

  // ----- 平滑值（持续更新）-----
  let lastCommitTime = 0
  let chartStarted = false
  let lastSmoothAt = 0
  // 平滑时间常数（秒）：越大越平滑、越滞后
  const SMOOTH_TAU = 0.35

  /**
   * 记录一帧原始电参数并更新 EMA
   * 平滑系数按真实时间间隔计算，因此刷新频率变化不会改变手感
   * 原始值单独保存，显示时由 publishElectrical 统一发布平滑结果
   */
  function smoothData(data: ElectricalData) {
    rawElectrical.value = data
    const now = performance.now()
    const dt = lastSmoothAt > 0 ? Math.min((now - lastSmoothAt) / 1000, 0.5) : 0.1
    lastSmoothAt = now
    const alpha = 1 - Math.exp(-dt / SMOOTH_TAU)
    smoothedVoltage.value = smoothValue(smoothedVoltage.value, data.voltage, alpha)
    smoothedCurrent.value = smoothValue(smoothedCurrent.value, data.current, alpha)
    smoothedPower.value = smoothedVoltage.value * smoothedCurrent.value
  }

  /**
   * 将当前平滑值发布到实时显示用 electrical
   * 与数据读取频率解耦：读取可以很高频，显示只按固定节拍调用本方法
   */
  function publishElectrical() {
    const raw = rawElectrical.value
    electrical.value = {
      voltage: smoothedVoltage.value ?? raw.voltage,
      current: smoothedCurrent.value ?? raw.current,
      power: smoothedPower.value ?? raw.power,
      cc1: raw.cc1,
      cc2: raw.cc2,
      d_plus: raw.d_plus,
      d_minus: raw.d_minus,
    }
  }

  /** 每秒提交一次图表点：使用漂移补偿对齐整数秒节拍，避免 0:25.3 / 0:31.6 这类抖动 */
  function shouldCommitChart(): boolean {
    const now = Date.now()
    if (lastCommitTime === 0) {
      lastCommitTime = now
      return true
    }
    if (now - lastCommitTime >= 1000) {
      lastCommitTime = now - lastCommitTime < 1500 ? lastCommitTime + 1000 : now
      return true
    }
    return false
  }

  /**
   * 提交一个图表数据点（每秒一次），使用当前平滑值
   */
  function addChartPoint(
    data: ElectricalData | null = null,
    pauseThreshold = 0,
    startThreshold = 0,
    mode: 'auto' | 'manual' = 'auto',
    delaySeconds = 0
  ) {
    const source = data ?? electrical.value

    // 手动模式：仅在手动录制时记录
    if (mode === 'manual') {
      if (!manualRecording.value) { isRecording.value = false; return }
      isRecording.value = true
    }

    // 自动模式
    if (mode === 'auto') {
      if (userPaused.value || userStopped.value) { isRecording.value = false; return }

      // 尚未开始录制：等待电流首次超过启动阈值
      if (!chartStarted) {
        if (startThreshold > 0 && source.current < startThreshold) {
          isRecording.value = false
          return
        }
        // 达到启动条件 → 0 秒标记
        chartStarted = true
        chartStartTime.value = Date.now()
        recordingPaused.value = false
        clearPauseCountdown()
      } else {
        // 已开始：按阈值判断暂停/恢复
        const canRecord = updateRecordingState(source, pauseThreshold, startThreshold, delaySeconds)
        if (!canRecord) {
          isRecording.value = false
          clearPauseCountdown()
          return
        }
      }
    }
    isRecording.value = true

    // 取当前已平滑的值直接推入图表（平滑由 smoothData 持续负责）
    const totalSec = chartStartTime.value !== null
      ? (Date.now() - chartStartTime.value) / 1000
      : 0
    const elapsed = formatElapsed(totalSec)

    chartVoltage.value.push(smoothedVoltage.value ?? source.voltage)
    chartCurrent.value.push(smoothedCurrent.value ?? source.current)
    chartPower.value.push(smoothedPower.value ?? source.voltage * source.current)
    chartLabels.value.push(elapsed)
  }

  /** 秒数 → MM:SS（超过 1 小时显示 H:MM:SS，整数秒无小数避免 0:60.0 溢出） */
  function formatElapsed(totalSec: number): string {
    const sec = Math.max(0, Math.round(totalSec))
    const h = Math.floor(sec / 3600)
    const m = Math.floor((sec % 3600) / 60)
    const s = sec % 60
    if (h > 0) {
      return `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
    }
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
  }

  // ----- 信息设置器 -----

  function setHandshake(mode: string) { handshakeMode.value = mode }
  function setSpecRev(rev: string) { specRev.value = rev }
  function setPdos(list: ParsedPdo[]) { pdos.value = list }
  function setActivePdo(value: string) { activePdo.value = value }
  function setActivePdoIndex(value: number | null) { activePdoIndex.value = value }
  function setCableInfo(info: CableInfo) { cableInfo.value = info }
  function setSourceInfo(info: SourceInfo) { sourceInfo.value = info }
  function setPackets(list: PacketItem[]) { packets.value = list; packetCount.value = list.length }
  function appendPackets(list: PacketItem[]) {
    if (list.length === 0) return
    const next = [...packets.value, ...list]
    if (next.length > 20000) {
      next.splice(0, next.length - 20000)
    }
    packets.value = next
    packetCount.value = next.length
  }

  // ----- 重置方法 -----

  /** 恢复图表时钟（F5 刷新时依据已载入样本末尾 elapsed_ms 续接时间轴） */
  function restoreChartClock(lastElapsedMs: number) {
    chartStarted = true
    chartStartTime.value = Date.now() - Math.max(0, lastElapsedMs)
    lastCommitTime = Date.now()
  }

  /** 重置图表数据（保留其他数据） */
  function resetChart() {
    chartVoltage.value = []
    chartCurrent.value = []
    chartPower.value = []
    chartLabels.value = []
    chartStartTime.value = null
    chartEpoch.value++
    smoothedVoltage.value = null
    smoothedCurrent.value = null
    smoothedPower.value = null
    rawElectrical.value = { ...ZERO_ELECTRICAL }
    recordingPaused.value = false
    lastCommitTime = 0
    lastSmoothAt = 0
    chartStarted = false
    clearPauseCountdown()
  }

  /** 重置所有卡片信息（保留图表和 PDO 包数据） */
  function resetCards() {
    electrical.value = { ...ZERO_ELECTRICAL }
    handshakeMode.value = '--'
    specRev.value = '--'
    packetCount.value = 0
    pdos.value = []
    activePdo.value = '--'
    activePdoIndex.value = null
    packets.value = []
    cableInfo.value = { ...DEFAULT_CABLE_INFO }
    sourceInfo.value = { ...DEFAULT_SOURCE_INFO }
  }

  // ----- 图表系列切换 -----

  function toggleVoltage() { showVoltage.value = !showVoltage.value }
  function toggleCurrent() { showCurrent.value = !showCurrent.value }
  function togglePower() { showPower.value = !showPower.value }

  /** 主页清除：重置图表和所有卡片，保留 PDO 页面数据 */
  function resetHome() {
    resetChart()
    electrical.value = { ...ZERO_ELECTRICAL }
    handshakeMode.value = '--'
    specRev.value = '--'
    packetCount.value = 0
    cableInfo.value = { ...DEFAULT_CABLE_INFO }
    sourceInfo.value = { ...DEFAULT_SOURCE_INFO }
    showVoltage.value = true
    showCurrent.value = true
    showPower.value = true
  }

  /** 断开连接时重置：仅清电气数据和录制状态，保留 PDO/数据线/充电头信息 */
  function resetLive() {
    electrical.value = { ...ZERO_ELECTRICAL }
    rawElectrical.value = { ...ZERO_ELECTRICAL }
    smoothedVoltage.value = null
    smoothedCurrent.value = null
    smoothedPower.value = null
    lastSmoothAt = 0
    isRecording.value = false
    manualRecording.value = false
    userPaused.value = false
    userStopped.value = false
    clearPauseCountdown()
    recordingPaused.value = false
  }

  /** 重置 PDO 数据（PDO 页面清除使用，不影响主页图表和电气数据） */
  function resetPdos() {
    pdos.value = []
    activePdo.value = '--'
    activePdoIndex.value = null
  }

  /** 完全重置所有数据 */
  function reset() {
    electrical.value = { ...ZERO_ELECTRICAL }
    handshakeMode.value = '--'
    specRev.value = '--'
    packetCount.value = 0
    pdos.value = []
    activePdo.value = '--'
    activePdoIndex.value = null
    packets.value = []
    cableInfo.value = { ...DEFAULT_CABLE_INFO }
    sourceInfo.value = { ...DEFAULT_SOURCE_INFO }
    isRecording.value = false
    manualRecording.value = false
    userPaused.value = false
    userStopped.value = false
    clearPauseCountdown()
    resetChart()
  }

  return {
    // 状态
    electrical, rawElectrical, handshakeMode, specRev, packetCount, pdos, activePdo, activePdoIndex, packets, cableInfo, sourceInfo,
    chartVoltage, chartCurrent, chartPower, chartLabels, chartEpoch, recordingPaused, isRecording, manualRecording, userPaused, userStopped, pauseCountdown, recordingStatus,
    showVoltage, showCurrent, showPower,
    activeSessionId, activeSessionUid,
    // 方法
    updateElectrical, smoothData, publishElectrical, shouldCommitChart, addChartPoint, setHandshake, setSpecRev, setPdos, setActivePdo, setActivePdoIndex, setPackets, appendPackets, setCableInfo, setSourceInfo,
    setActiveSession, restoreChartClock, ensureChartClock,
    resetChart, resetCards, resetHome, resetLive, resetPdos, reset,
    startRecording, pauseRecording, endRecording, resumeRecording,
    toggleVoltage, toggleCurrent, togglePower,
  }
})
