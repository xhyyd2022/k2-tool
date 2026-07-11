// USB Vendor ID Database
// Loaded from vendor_db.json

import vendorData from '@/vendor_db.json'

const VENDOR_DB: Record<string, string> = vendorData as unknown as Record<string, string>

export function lookupVendor(vid: string): string {
  // 统一格式: 0xXXXX (小写 x, 大写十六进制)
  const hex = vid.replace(/^0x/i, '').toUpperCase()
  const key = '0x' + hex
  return VENDOR_DB[key] ?? '--'
}
