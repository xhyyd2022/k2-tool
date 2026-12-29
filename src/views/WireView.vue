<script setup lang="ts">
import { computed } from 'vue'
import { useDataStore } from '@/stores'

const dataStore = useDataStore()
const e = computed(() => dataStore.electrical)
const ready = computed(() => e.value.current >= 0.01)

const resistance = computed(() => {
  if (!ready.value) return null
  return Math.abs((e.value.d_plus - e.value.d_minus) / e.value.current * 1000)
})

const vbus = computed(() => {
  if (resistance.value === null) return null
  return resistance.value * 0.6
})

const gbus = computed(() => {
  if (resistance.value === null) return null
  return resistance.value * 0.4
})
</script>

<template>
  <div class="wire-page">
    <!-- 主线阻 - 大卡片 -->
    <div class="wire-hero">
      <div class="wire-label">线阻</div>
      <div class="wire-value mono" :class="{ 'wire-na': resistance === null }">
        {{ resistance !== null ? resistance.toFixed(1) : '--' }}
        <span class="wire-unit">mΩ</span>
      </div>
    </div>

    <!-- ≈ VBUS / ≈ GBUS - 并排小卡片 -->
    <div class="wire-grid">
      <div class="wire-card">
        <div class="wire-label">≈ VBUS</div>
        <div class="wire-value mono wire-value-sm" :class="{ 'wire-na': vbus === null }">
          {{ vbus !== null ? vbus.toFixed(1) : '--' }}
          <span class="wire-unit">mΩ</span>
        </div>
      </div>
      <div class="wire-card">
        <div class="wire-label">≈ GBUS</div>
        <div class="wire-value mono wire-value-sm" :class="{ 'wire-na': gbus === null }">
          {{ gbus !== null ? gbus.toFixed(1) : '--' }}
          <span class="wire-unit">mΩ</span>
        </div>
      </div>
    </div>

    <!-- 底部说明 -->
    <div class="wire-footer">
      <p>需搭配专用线阻测量套件使用</p>
      <p>VBUS / GBUS 读数为估算值，仅供参考</p>
    </div>
  </div>
</template>

<style scoped>
.wire-page {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--sp-3);
  height: 100%;
  padding: var(--sp-5);
  overflow-y: auto;
}

/* ---- 主卡片 ---- */
.wire-hero {
  position: relative;
  overflow: hidden;
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-xl);
  padding: var(--sp-6) var(--sp-8);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  max-width: 360px;
  width: 100%;
  box-shadow: var(--shadow-card);
  transition: border-color 0.16s ease, box-shadow 0.16s ease, transform 0.16s ease;
}
.wire-hero:hover {
  border-color: var(--hairline-strong);
  box-shadow: var(--shadow-hover);
}
.wire-hero::before {
  content: '';
  position: absolute;
  top: 0;
  left: 24px;
  right: 24px;
  height: 2px;
  border-radius: 0 0 2px 2px;
  background: var(--color-voltage);
  opacity: 0.7;
}

.wire-hero .wire-label {
  font-size: 11px;
  font-weight: 600;
  color: var(--muted);
  letter-spacing: 0.4px;
}

/* ---- 并排小卡片 ---- */
.wire-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: var(--sp-3);
  max-width: 360px;
  width: 100%;
}

.wire-card {
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-lg);
  padding: var(--sp-4) var(--sp-3);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  text-align: center;
  box-shadow: var(--shadow-card);
  transition: border-color 0.16s ease, box-shadow 0.16s ease, transform 0.16s ease;
}
.wire-card:hover {
  border-color: var(--hairline-strong);
  box-shadow: var(--shadow-hover);
  transform: translateY(-1px);
}

/* ---- 标签 ---- */
.wire-label {
  font-size: 11px;
  font-weight: 600;
  color: var(--muted);
  letter-spacing: 0.4px;
}

/* ---- 数值 ---- */
.wire-value {
  font-size: 36px;
  font-weight: 700;
  color: var(--ink);
  line-height: 1.15;
  display: flex;
  align-items: baseline;
  gap: 6px;
}

.wire-value-sm {
  font-size: 22px;
}

.wire-unit {
  font-size: 14px;
  font-weight: 400;
  color: var(--muted);
}

.wire-value-sm .wire-unit {
  font-size: 12px;
}

.wire-na {
  color: var(--muted-soft) !important;
}

.wire-na .wire-unit {
  color: var(--muted-soft);
}

/* ---- 底部说明 ---- */
.wire-footer {
  text-align: center;
  margin-top: var(--sp-2);
  padding: var(--sp-3) var(--sp-4);
  border: 1px solid var(--hairline);
  background: var(--surface-card);
  border-radius: var(--r-md);
  color: var(--muted);
  font-size: 11px;
  line-height: 1.6;
  max-width: 340px;
  width: 100%;
}

.wire-footer p {
  margin: 2px 0;
}
</style>
