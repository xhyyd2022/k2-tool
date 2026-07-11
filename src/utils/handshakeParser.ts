/**
 * Handshake 字符串解析
 * 格式: "TYPE VV A/V/W AA" → 提取类型、电压、电流、功率
 * 例如: "FIX 20V 3A" → { type: "FIX", voltage: 20, current: 3, power: 60 }
 *       "PPS 5~21V 3A" → { type: "PPS", voltage: 21, current: 3, power: 63 }
 */
export interface HandshakeParts {
  type: string
  voltage: number
  current: number
  power: number  // Math.round(voltage * current)
}

export function parseHandshake(handshake: string): HandshakeParts {
  const zero = { type: '', voltage: 0, current: 0, power: 0 }
  if (!handshake || handshake === '--') return zero

  const parts = handshake.split(' ')
  if (parts.length < 3) return zero

  const type = parts[0]
  const voltStr = parts[1].replace('V', '').replace('~', '-')
  const currStr = parts[2].replace('A', '').replace('W', '')

  // 取范围最大值
  const voltage = parseFloat(voltStr.includes('-') ? voltStr.split('-').pop()! : voltStr)
  const current = parseFloat(currStr)
  if (isNaN(voltage) || isNaN(current)) return zero

  return { type, voltage, current, power: Math.round(voltage * current) }
}
