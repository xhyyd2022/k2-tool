import { invoke } from '@tauri-apps/api/core'
import { save, open } from '@tauri-apps/plugin-dialog'
import { readTextFile } from '@tauri-apps/plugin-fs'
import { useSettingsStore, useDataStore } from '@/stores'

export function useExport() {
  const settingsStore = useSettingsStore()
  const dataStore = useDataStore()

  function formatTimestamp(): string {
    return new Date().toISOString().replace(/[:.]/g, '-').slice(0, 19)
  }

  async function chooseExportPath() {
    const selected = await open({ directory: true, title: '选择默认导出目录' })
    if (selected) settingsStore.exportPath = selected
  }

  function buildPdLogCsv(packets: { index: number; time: string; raw: string }[]): string {
    const lines = ['序号,时间,Raw']
    for (const p of packets) {
      lines.push(`${p.index},${p.time},${p.raw.replace(/\s/g, '')}`)
    }
    return lines.join('\n')
  }

  function buildElectricalCsv(data: { time: string; voltage: number; current: number; power: number; cc1: number; cc2: number; d_plus: number; d_minus: number }[]): string {
    const lines = ['Time,Voltage,Current,Power,CC1,CC2,D+,D-']
    for (const d of data) {
      // 官方格式电流带负号，兼容 K2 上位机
      lines.push(`${d.time},${d.voltage.toFixed(4)},${(-d.current).toFixed(4)},${d.power.toFixed(4)},${d.cc1.toFixed(1)},${d.cc2.toFixed(1)},${d.d_plus.toFixed(4)},${d.d_minus.toFixed(4)}`)
    }
    return lines.join('\n')
  }

  async function exportData(content: string, defaultName: string) {
    const filename = `${defaultName}-${formatTimestamp()}.${settingsStore.exportFormat}`
    let path: string | null = null
    if (settingsStore.exportPath) {
      path = settingsStore.exportPath + '/' + filename
    } else {
      path = await save({
        defaultPath: filename,
        filters: [{ name: settingsStore.exportFormat.toUpperCase(), extensions: [settingsStore.exportFormat] }],
      })
    }
    if (path) {
      await invoke('export_csv', { data: content, path })
    }
  }

  async function exportPdLog(packets: { index: number; time: string; raw: string }[]) {
    await exportData(buildPdLogCsv(packets), 'pd_logs')
  }

  async function exportElectrical() {
    const e = dataStore.electrical
    const now = new Date()
    const time = `${now.getHours().toString().padStart(2, '0')}:${now.getMinutes().toString().padStart(2, '0')}:${now.getSeconds().toString().padStart(2, '0')}.${now.getMilliseconds().toString().padStart(3, '0')}`
    await exportData(buildElectricalCsv([{ time, ...e }]), 'k2-data')
  }

  async function importFromFile(): Promise<string | null> {
    const selected = await open({
      multiple: false,
      filters: [{ name: '数据文件', extensions: ['csv', 'json', 'txt', 'sqlite'] }],
      title: '导入数据文件',
    })
    if (!selected) return null
    try {
      return await readTextFile(selected)
    } catch (_) {
      return null
    }
  }

  function parsePdLogCsv(content: string): { index: number; time: string; raw: string }[] {
    const lines = content.trim().split('\n')
    const packets: { index: number; time: string; raw: string }[] = []

    for (let i = 0; i < lines.length; i++) {
      const line = lines[i].trim()
      if (!line) continue
      if (i === 0 && line.startsWith('序号')) continue

      const parts = line.split(',')
      if (parts.length >= 3) {
        packets.push({
          index: parseInt(parts[0]) || i,
          time: parts[1] || '',
          raw: parts[2] || '',
        })
      }
    }
    return packets
  }

  // 解析电气数据 CSV (电压/电流/功率)
  function parseElectricalCsv(content: string): { time: string; voltage: number; current: number; power: number }[] {
    const lines = content.trim().split('\n')
    const data: { time: string; voltage: number; current: number; power: number }[] = []

    // 跳过头部元数据行，找到数据起始行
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
        // 时间格式: ="00:00:00.000" 或 00:00:00.000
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

  function importFromText(text: string): { index: number; time: string; raw: string }[] | null {
    const packets = parsePdLogCsv(text)
    if (packets.length > 0) {
      return packets
    }
    return null
  }

  return {
    chooseExportPath,
    exportPdLog,
    exportElectrical,
    importFromFile,
    importFromText,
    parsePdLogCsv,
    parseElectricalCsv,
    buildPdLogCsv,
    buildElectricalCsv,
  }
}
