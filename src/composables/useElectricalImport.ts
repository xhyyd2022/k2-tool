import { open } from '@tauri-apps/plugin-dialog'
import { readTextFile } from '@tauri-apps/plugin-fs'
import { useDataStore } from '@/stores'

/**
 * 电气数据导入
 * 支持 CSV 格式：Time(D.hh:mm:ss.ms),Voltage(V),Current(A),Power(W)
 */
export function useElectricalImport() {
  const dataStore = useDataStore()

  /**
   * 解析电气数据 CSV
   * 跳过头部元数据行（SUM、TotalTime、SampTime、DateTime），
   * 从 Time(Voltage(... 行开始解析数据
   */
  function parseElectricalCsv(content: string): { time: string; voltage: number; current: number; power: number }[] {
    const lines = content.trim().split('\n')
    const data: { time: string; voltage: number; current: number; power: number }[] = []

    // 找到数据起始行（以 Time( 开头的下一行）
    let dataStart = 0
    for (let i = 0; i < lines.length; i++) {
      const line = lines[i].trim()
      if (line.startsWith('Time(') || line.startsWith('时间')) {
        dataStart = i + 1
        break
      }
    }

    for (let i = dataStart; i < lines.length; i++) {
      const line = lines[i].trim()
      if (!line) continue

      const parts = line.split(',')
      if (parts.length >= 4) {
        // 时间格式: ="00:00:00.000" → 去除 =" 和 "
        const time = parts[0].replace(/[="]/g, '').trim()
        const voltage = parseFloat(parts[1])
        // 官方格式电流带负号，实际值为正数，取绝对值
        const current = Math.abs(parseFloat(parts[2]))
        const power = Math.abs(parseFloat(parts[3]))

        if (!isNaN(voltage) && !isNaN(current) && !isNaN(power)) {
          data.push({ time, voltage, current, power })
        }
      }
    }
    return data
  }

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

      // 重置图表后加载数据
      dataStore.resetChart()
      dataStore.chartVoltage = data.map(d => d.voltage)
      dataStore.chartCurrent = data.map(d => d.current)
      dataStore.chartPower = data.map(d => d.power)
      dataStore.chartLabels = data.map(d => d.time)
    } catch { /* ignore read errors */ }
  }

  return { parseElectricalCsv, importElectrical }
}
