import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import type { DeviceInfo } from '@/types'

/**
 * 设备连接状态管理
 * 负责：设备信息、连接状态、错误处理
 */
export const useDeviceStore = defineStore('device', () => {
  const deviceInfo = ref<DeviceInfo | null>(null)
  const isConnected = ref(false)
  const isConnecting = ref(false)
  const showDeviceList = ref(false)
  const availableDevices = ref<DeviceInfo[]>([])
  const error = ref<string | null>(null)
  const connectedAt = ref<number | null>(null)

  /** 设备产品名称，默认 'K2' */
  const deviceName = computed(() => deviceInfo.value?.product_name || 'K2')

  /** 设置已连接设备，更新状态并关闭设备列表 */
  function setDevice(info: DeviceInfo) {
    deviceInfo.value = info
    isConnected.value = true
    isConnecting.value = false
    error.value = null
    showDeviceList.value = false
    connectedAt.value = Date.now()
  }

  /** 断开连接，重置所有状态 */
  function disconnect() {
    deviceInfo.value = null
    isConnected.value = false
    isConnecting.value = false
    error.value = null
    connectedAt.value = null
  }

  /** 设置错误信息 */
  function setError(msg: string) {
    error.value = msg
    isConnecting.value = false
  }

  return {
    deviceInfo, isConnected, isConnecting,
    showDeviceList, availableDevices, error, connectedAt, deviceName,
    setDevice, disconnect, setError,
  }
})
