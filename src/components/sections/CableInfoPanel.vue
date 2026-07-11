<script setup lang="ts">
import { computed } from 'vue'
import { Icon } from '@iconify/vue'
import { useDataStore } from '@/stores'
import { lookupVendor } from '@/utils/vendorDb'
import { parseHandshake } from '@/utils/handshakeParser'

const dataStore = useDataStore()
const vendorName = computed(() => lookupVendor(dataStore.cableInfo.vid))

/** 一次解析 handshake 字符串，提取协商电压和功率 */
const negotiated = computed(() => parseHandshake(dataStore.handshakeMode))

/** 数据线功率展示：
 *  - 有 VDM 数据 → 直接显示 cableInfo.power
 *  - 无 VDM 但协商电压 > 5V 且功率 ≤ 60W → 60W 是标准非 e-marker 线缆最大功率
 *  - 5V 以下不显示：可能是无 PD 协议的默认 VBUS */
const displayPower = computed(() => {
  if (dataStore.cableInfo.power !== '--') return dataStore.cableInfo.power
  if (negotiated.value.voltage > 5 && negotiated.value.power > 0 && negotiated.value.power <= 60) return '60W'
  return '--'
})

/** 无芯片数据，且协议电压 >5V 表明已进行真正的 PD 协商 */
const isStandardFallback = computed(() =>
  dataStore.cableInfo.power === '--' && negotiated.value.voltage > 5 && negotiated.value.power > 0 && negotiated.value.power <= 60
)
</script>

<template>
  <div class="info-box">
    <div class="box-title">数据线</div>
    <div class="cable-spec">
      <div class="cable-line">
        <span class="cable-speed" :class="{ 'text-muted': dataStore.cableInfo.speed === '--' }">{{ dataStore.cableInfo.speed }}</span>
        <span class="cable-sep" v-if="dataStore.cableInfo.speed !== '--' && displayPower !== '--'">/</span>
        <span class="cable-power" :class="{ 'text-muted': displayPower === '--', 'text-standard': isStandardFallback }">{{ displayPower }}</span>
      </div>
      <div class="cable-hint" v-if="isStandardFallback">无芯片标准</div>
    </div>
    <div class="info-row">
      <span class="info-key">VID</span>
      <span class="info-val mono" :class="{ 'text-muted': dataStore.cableInfo.vid === '--' }">{{ dataStore.cableInfo.vid }}</span>
    </div>
    <div class="cable-vendor" v-if="vendorName !== '--'">
      <Icon icon="mdi:domain" class="vendor-icon" />
      {{ vendorName }}
    </div>
    <div class="cable-ver-row">
      <span class="cable-ver">
        <span class="cable-ver-label">HW</span>
        <span class="cable-ver-val mono" :class="{ 'text-muted': dataStore.cableInfo.hw_version === '--' }">{{ dataStore.cableInfo.hw_version }}</span>
      </span>
      <span class="cable-ver">
        <span class="cable-ver-label">FW</span>
        <span class="cable-ver-val mono" :class="{ 'text-muted': dataStore.cableInfo.fw_version === '--' }">{{ dataStore.cableInfo.fw_version }}</span>
      </span>
    </div>
  </div>
</template>

<style scoped>
.box-title { font-size: 11px; font-weight: 600; color: var(--muted); letter-spacing: 0.5px; text-transform: uppercase; margin-bottom: var(--sp-2); }
.info-box { background: var(--surface-card); border: 1px solid var(--hairline); border-radius: var(--r-lg); padding: var(--sp-3); }
.info-row { display: flex; justify-content: space-between; align-items: center; padding: 3px 0; border-bottom: 1px solid var(--hairline-soft); }
.info-row:last-child { border-bottom: none; }
.info-key { font-size: 12px; color: var(--muted); }
.info-val { font-size: 12px; color: var(--ink); font-weight: 500; display: flex; align-items: center; gap: 4px; }

.cable-spec { margin-bottom: var(--sp-2); }
.cable-line { font-size: 15px; font-weight: 700; color: var(--ink); font-family: var(--font-mono); display: flex; align-items: baseline; flex-wrap: wrap; gap: 2px; }
.cable-speed { color: var(--color-voltage); display: flex; align-items: baseline; gap: 4px; }
.cable-bw { font-size: 10px; font-weight: 500; color: var(--muted); font-family: var(--font-mono); }
.cable-power { color: var(--color-power); }
.cable-sep { color: var(--muted-soft); margin: 0 4px; }
.text-muted { color: var(--muted-soft) !important; }
.text-standard { opacity: 0.7; }
.cable-hint { font-size: 10px; color: var(--muted-soft); margin-top: 2px; }

.cable-ver-row { display: flex; gap: var(--sp-4); margin-bottom: var(--sp-2); }
.cable-ver { display: flex; align-items: center; gap: 4px; }
.cable-ver-label { font-size: 10px; font-weight: 600; color: var(--muted-soft); text-transform: uppercase; }
.cable-ver-val { font-size: 12px; color: var(--ink); }

.cable-vendor { font-size: 11px; color: var(--muted); display: flex; align-items: center; gap: 4px; margin-top: var(--sp-1); }
.vendor-icon { font-size: 12px; }
</style>
