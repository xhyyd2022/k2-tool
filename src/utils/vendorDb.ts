// USB Vendor ID Database
// Loaded from vendor_db.json

import vendorData from '@/vendor_db.json'

const VENDOR_DB: Record<string, string> = vendorData as unknown as Record<string, string>

// 多词与明确无歧义的公司法律后缀（不区分大小写，复合后缀优先）
const LEGAL_SUFFIX_CI_RE = /(?:[\s,;]+|\s+-\s+)(?:gmbh\s*&\s*co\.?\s*kg|ag\s*&\s*co\.?\s*kg|&\s*co\.?[,;]?\s*ltd\.?|&\s*co\.?[,;]?\s*limited|&\s*co\.?[,;]?\s*kg|&\s*co\.?[,;]?\s*inc\.?|&\s*co\.?[,;]?\s*ag|&\s*co\.?|co\.?[,;]?\s*ltd\.?|co\.?[,;]?\s*limited|co\.?[,;]?\s*inc\.?|co\.?[,;]?\s*ag|co\.?\s*kg|pte\.?\s*ltd\.?|pty\.?\s*ltd\.?|pvt\.?\s*ltd\.?|sdn\.?\s*bhd\.?|sp\.?\s*z\s*o\.o\.?|d\.o\.o\.?|s\.?a\.?\s+de\s+c\.?v\.?|ltd\.?|limited|inc\.?|incorporated|corp\.?|corporation|l\.?l\.?c\.?|gmbh|mbh|ohg|k\.k\.?|b\.v\.?|n\.v\.?|s\.a\.s\.?|s\.a\.?|s\.r\.l\.?|s\.r\.o\.?|s\.p\.a\.?|s\.l\.?|sarl|bvba|kft\.?|company|co\.|co;|plc|llp|asa|aps|oyj|a\/s|spa|srl|sas)[\s,.;]*$/i

// 仅大写的两字母法律后缀（区分大小写且必须前置空白或逗号，防止误伤普通词）
const LEGAL_SUFFIX_CS_RE = /[\s,]+(?:AB|AG|KG|Oy|BV|NV|SA|SL|LP|SE)[\s,.;]*$/

/** 去除厂商名称末尾常见的公司法律后缀，保留品牌/主体名 */
export function cleanVendorName(raw: string): string {
  let result = raw.trim()
  if (!result || result === '--') return result

  for (let pass = 0; pass < 5; pass++) {
    const match = LEGAL_SUFFIX_CI_RE.exec(result) ?? LEGAL_SUFFIX_CS_RE.exec(result)
    if (!match) break
    const trimmed = result.slice(0, match.index).replace(/[,.;\s\-&]+$/, '')
    if (!trimmed) break
    result = trimmed
  }

  return result
}

export function lookupVendor(vid: string): string {
  // 统一格式: 0xXXXX (小写 x, 大写十六进制)
  const hex = vid.replace(/^0x/i, '').toUpperCase().padStart(4, '0')
  const key = '0x' + hex
  const name = VENDOR_DB[key]
  return name ? cleanVendorName(name) : '--'
}
