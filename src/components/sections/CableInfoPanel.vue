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
 *  - 无 VDM 但协商电压 > 5V 且电流 ≤ 3A 且功率 ≤ 60W → 60W 是标准非 e-marker 线缆最大功率
 *  - 协商电流 > 3A 说明线缆本身支持 5A eMarker（只是未抓到 SOP' 握手包），不能误标无芯片 60W */
const isStandardFallback = computed(() =>
  dataStore.cableInfo.power === '--'
  && negotiated.value.voltage > 5
  && negotiated.value.current <= 3
  && negotiated.value.power > 0
  && negotiated.value.power <= 60
)

const displayPower = computed(() => {
  if (dataStore.cableInfo.power !== '--') return dataStore.cableInfo.power
  if (isStandardFallback.value) return '60W'
  return '--'
})
</script>

<template>
  <div class="info-box">
    <div class="box-head">
      <span class="box-title">数据线</span>
      <span v-if="isStandardFallback" class="cable-tag">标准线缆</span>
      <span v-else class="cable-vid mono" :class="{ 'text-muted': dataStore.cableInfo.vid === '--' }">
        VID {{ dataStore.cableInfo.vid }}
      </span>
    </div>

    <div class="cable-spec">
      <template v-if="dataStore.cableInfo.speed !== '--' || displayPower !== '--'">
        <span v-if="dataStore.cableInfo.speed !== '--'" class="cable-speed mono">{{ dataStore.cableInfo.speed }}</span>
        <span v-if="dataStore.cableInfo.speed !== '--' && displayPower !== '--'" class="cable-sep">·</span>
        <span v-if="displayPower !== '--'" class="cable-power mono" :class="{ 'text-standard': isStandardFallback }">{{ displayPower }}</span>
      </template>
      <span v-else class="cable-empty mono">--</span>
    </div>

    <div class="cable-footer">
      <div class="cable-vendor" :class="{ 'text-muted': vendorName === '--' }">
        <Icon v-if="vendorName !== '--'" icon="mdi:domain" class="vendor-icon" />
        <span class="vendor-name">{{ vendorName }}</span>
      </div>
      <div class="cable-ver-group mono">
        <span class="cable-ver">
          <span class="cable-ver-label">HW</span>
          <span class="cable-ver-val" :class="{ 'text-muted': dataStore.cableInfo.hw_version === '--' }">{{ dataStore.cableInfo.hw_version }}</span>
        </span>
        <span class="cable-ver">
          <span class="cable-ver-label">FW</span>
          <span class="cable-ver-val" :class="{ 'text-muted': dataStore.cableInfo.fw_version === '--' }">{{ dataStore.cableInfo.fw_version }}</span>
        </span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.info-box {
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-lg);
  padding: 10px 12px;
  box-shadow: var(--shadow-card);
  display: flex;
  flex-direction: column;
  gap: 8px;
  transition: border-color 0.16s ease, box-shadow 0.16s ease;
}
.info-box:hover {
  border-color: var(--hairline-strong);
  box-shadow: var(--shadow-hover);
}

.box-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.box-title {
  font-size: 10px;
  font-weight: 600;
  color: var(--muted);
  letter-spacing: 0.35px;
}
.cable-vid {
  font-size: 10px;
  font-weight: 500;
  color: var(--body);
  background: var(--canvas-soft);
  border: 1px solid var(--hairline-soft);
  padding: 1px 6px;
  border-radius: var(--r-pill);
  white-space: nowrap;
}
.cable-tag {
  font-size: 10px;
  font-weight: 500;
  color: var(--muted);
  background: var(--canvas-soft);
  border: 1px solid var(--hairline-soft);
  padding: 1px 6px;
  border-radius: var(--r-pill);
  white-space: nowrap;
}

.cable-spec {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 8px;
  min-height: 24px;
  font-size: 18px;
  font-weight: 700;
  line-height: 1.15;
  letter-spacing: -0.02em;
}
.cable-speed { color: var(--color-voltage); }
.cable-power { color: var(--color-power); }
.cable-sep { color: var(--hairline-strong); font-weight: 400; font-size: 14px; }
.cable-empty { color: var(--muted-soft); font-size: 15px; font-weight: 600; }
.text-muted { color: var(--muted-soft) !important; }
.text-standard { opacity: 0.78; }

.cable-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding-top: 7px;
  border-top: 1px solid var(--hairline-soft);
}
.cable-vendor {
  display: flex;
  align-items: center;
  gap: 4px;
  min-width: 0;
  flex: 1;
  font-size: 11px;
  font-weight: 500;
  color: var(--body);
}
.vendor-icon { font-size: 12px; color: var(--muted); flex-shrink: 0; }
.vendor-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.cable-ver-group {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}
.cable-ver { display: inline-flex; align-items: baseline; gap: 3px; }
.cable-ver-label { font-size: 10px; font-weight: 500; color: var(--muted); }
.cable-ver-val { font-size: 11px; font-weight: 600; color: var(--ink); }
</style>
