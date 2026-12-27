import { open } from '@tauri-apps/plugin-dialog'
import { readTextFile } from '@tauri-apps/plugin-fs'
import { useDataStore } from '@/stores'
import { useExport } from './useExport'

/**
 * 电气数据导入
 * 复用 useExport.parseElectricalCsv，支持 CSV 格式：Time(D.hh:mm:ss.ms),Voltage(V),Current(A),Power(W)
 */
export function useElectricalImport() {
  const dataStore = useDataStore()
  const { parseElectricalCsv } = useExport()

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
      if (data.length === 0) return

      dataStore.resetChart()
      dataStore.chartVoltage = data.map(d => d.voltage)
      dataStore.chartCurrent = data.map(d => d.current)
      dataStore.chartPower = data.map(d => d.power)
      dataStore.chartLabels = data.map(d => d.time)
    } catch { /* ignore read errors */ }
  }

  return { parseElectricalCsv, importElectrical }
}
