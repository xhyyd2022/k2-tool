import { open } from '@tauri-apps/plugin-dialog'
import { readTextFile } from '@tauri-apps/plugin-fs'
import { useDataStore } from '@/stores'
import { useExport } from './useExport'
import { useToast } from './useToast'

/**
 * 电气数据导入
 * 复用 useExport.parseElectricalCsv，支持 CSV 格式：Time(D.hh:mm:ss.ms),Voltage(V),Current(A),Power(W)
 */
export function useElectricalImport() {
  const dataStore = useDataStore()
  const { parseElectricalCsv } = useExport()
  const toast = useToast()

  /** 打开文件选择器，导入电气数据到图表（不影响卡片） */
  async function importElectrical() {
    const selected = await open({
      multiple: false,
      filters: [{ name: 'CSV 文件', extensions: ['csv'] }],
      title: '导入电气数据',
    })
    if (!selected) return

    try {
      const content = await readTextFile(selected)
      const data = parseElectricalCsv(content)
      if (data.length === 0) {
        toast.warning('无法识别的电气 CSV 格式')
        return
      }

      dataStore.resetChart()
      dataStore.chartVoltage = data.map(d => d.voltage)
      dataStore.chartCurrent = data.map(d => d.current)
      dataStore.chartPower = data.map(d => d.power)
      dataStore.chartLabels = data.map(d => d.time)
      toast.success(`已导入 ${data.length} 个电气样本`)
    } catch (e) {
      toast.error(`导入失败：${String(e)}`)
    }
  }

  return { importElectrical }
}
