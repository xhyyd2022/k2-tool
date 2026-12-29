import { invoke } from '@tauri-apps/api/core'
import { useDataStore, useDeviceStore, useSettingsStore } from '@/stores'
import {
  resetPacketCursor,
  beginSessionTransition,
  endSessionTransition,
  waitForPendingSessionStart,
} from './useHid'
import { useToast } from './useToast'

/**
 * 统一的「清除并归档」操作（主页与 PDO 页面共用，状态完全联动）：
 * 1. 若有活动会话则立即刷盘归档为已完成
 * 2. 清空后端与前端的图表、卡片、PDO 档位及报文列表
 * 3. 若点击时仍在录制且设备在线：自动重新开启一份新记录继续采集
 *    若点击时本身已暂停/未录制：仅结束并清除录制状态
 */
export function useSessionActions() {
  const dataStore = useDataStore()
  const deviceStore = useDeviceStore()
  const settingsStore = useSettingsStore()
  const toast = useToast()

  /**
   * 结束当前录制并归档（保留图表和卡片供查看，状态回到待机）
   */
  async function endAndArchive(reason = 'manual_end') {
    beginSessionTransition()
    try {
      await waitForPendingSessionStart()
      const hadSession = dataStore.activeSessionId !== null
      if (hadSession) {
        dataStore.setActiveSession(null, null)
        try {
          await invoke('db_end_session', { reason })
        } catch (e) {
          console.error('Failed to end database session', e)
        }
      }
      dataStore.endRecording()
      toast.success(hadSession ? '已归档并结束录制' : '已结束录制')
    } finally {
      endSessionTransition()
    }
  }

  async function clearAndArchive() {
    const wasRecording = dataStore.isRecording
    beginSessionTransition()
    try {
      await waitForPendingSessionStart()
      const hadSession = dataStore.activeSessionId !== null

      if (hadSession) {
        dataStore.setActiveSession(null, null)
        try {
          await invoke('db_end_session', { reason: 'cleared' })
        } catch (e) {
          console.error('Failed to end database session on clear', e)
        }
      }

      try {
        await invoke('clear_packets')
      } catch (e) {
        console.error('Failed to clear packets', e)
      }
      resetPacketCursor()

      dataStore.resetHome()
      dataStore.resetPdos()
      dataStore.setPackets([])

      if (wasRecording && deviceStore.isConnected) {
        if (settingsStore.recordingMode === 'manual') {
          if (settingsStore.autoSaveDb) {
            try {
              const [id, uid] = await invoke<[number, string]>('db_start_session', {
                recordingMode: settingsStore.recordingMode,
              })
              dataStore.setActiveSession(id, uid)
            } catch (e) {
              console.error('Failed to restart database session after clear', e)
            }
          }
          dataStore.startRecording()
          toast.success('已归档并开启新记录')
        } else {
          dataStore.resumeRecording()
          toast.success('已归档，等待负载自动开始')
        }
      } else if (settingsStore.recordingMode === 'auto') {
        // 自动模式下清除后回到「等待电流」，确保后续或下次连接时负载接入能自动开始录制（避免误留「已暂停」/「待机」导致自动开始失效）
        dataStore.resumeRecording()
        toast.success(hadSession ? '已归档，等待负载自动开始' : '已清除，等待负载自动开始')
      } else {
        dataStore.endRecording()
        toast.success(hadSession ? '已归档并结束录制' : '已清除数据')
      }
    } finally {
      endSessionTransition()
    }
  }

  return { clearAndArchive, endAndArchive }
}
