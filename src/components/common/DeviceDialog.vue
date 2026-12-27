<script setup lang="ts">
import { useDeviceStore } from '@/stores'
import { useHid } from '@/composables/useHid'
import { Icon } from '@iconify/vue'

const deviceStore = useDeviceStore()
const { connectDevice } = useHid()
</script>

<template>
  <Teleport to="body">
    <div v-if="deviceStore.showDeviceList" class="overlay" @click.self="deviceStore.showDeviceList = false">
      <div class="dialog">
        <div class="dialog-header">
          <Icon icon="mdi:usb" class="dialog-icon" />
          <span>选择设备</span>
        </div>
        <div class="dialog-body" v-if="deviceStore.availableDevices.length > 0">
          <button
            v-for="(dev, i) in deviceStore.availableDevices"
            :key="dev.path || i"
            class="device-item"
            @click="connectDevice(dev.path)"
          >
            <div class="device-icon-wrap">
              <Icon icon="mdi:flash-outline" />
            </div>
            <div class="device-info">
              <div class="device-name">{{ dev.product_name }}</div>
              <div class="device-meta">
                VID:{{ '0x' + dev.vendor_id.toString(16).toUpperCase() }} PID:{{ '0x' + dev.product_id.toString(16).toUpperCase() }}
                <template v-if="dev.serial_number"> · SN:{{ dev.serial_number }}</template>
              </div>
            </div>
            <Icon icon="mdi:chevron-right" class="device-arrow" />
          </button>
        </div>
        <div v-else class="dialog-body dialog-empty">
          <Icon icon="mdi:usb-off" class="empty-icon" />
          <div class="empty-text">未找到设备</div>
          <div class="empty-hint">请确认 WITRN K2 已通过 USB 连接</div>
        </div>
        <div class="dialog-footer">
          <button class="btn-cancel" @click="deviceStore.showDeviceList = false">取消</button>
        </div>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.overlay {
  position: fixed;
  inset: 0;
  background: rgba(12,10,9,0.4);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}
[data-theme='dark'] .overlay { background: rgba(0,0,0,0.6); }

.dialog {
  background: var(--surface-card);
  border-radius: var(--r-xl);
  width: 340px;
  box-shadow: 0 24px 64px rgba(0,0,0,0.16);
  overflow: hidden;
}
[data-theme='dark'] .dialog { box-shadow: 0 24px 64px rgba(0,0,0,0.4); }

.dialog-header {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: var(--sp-4) var(--sp-4) var(--sp-3);
  font-size: 15px;
  font-weight: 600;
  color: var(--ink);
  border-bottom: 1px solid var(--hairline);
}
.dialog-icon { font-size: 18px; color: var(--primary); }

.dialog-body {
  padding: var(--sp-2);
  max-height: 280px;
  overflow-y: auto;
}

.device-item {
  display: flex;
  align-items: center;
  gap: var(--sp-3);
  width: 100%;
  padding: var(--sp-3);
  border-radius: var(--r-md);
  cursor: pointer;
  transition: background 0.1s;
  text-align: left;
}
.device-item:hover { background: var(--surface-hover); }

.device-icon-wrap {
  width: 36px;
  height: 36px;
  border-radius: var(--r-md);
  background: var(--gradient-mint);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 18px;
  color: var(--primary);
  flex-shrink: 0;
}

.device-info { flex: 1; min-width: 0; }
.device-name { font-size: 14px; font-weight: 500; color: var(--ink); }
.device-meta { font-size: 11px; color: var(--muted-soft); font-family: var(--font-mono); }
.device-arrow { font-size: 16px; color: var(--muted-soft); }

.dialog-empty {
  text-align: center;
  padding: var(--sp-8) var(--sp-4);
}
.empty-icon { font-size: 36px; color: var(--muted-soft); margin-bottom: var(--sp-2); }
.empty-text { font-size: 14px; color: var(--muted); font-weight: 500; }
.empty-hint { font-size: 12px; color: var(--muted-soft); margin-top: var(--sp-1); }

.dialog-footer {
  padding: var(--sp-3) var(--sp-4);
  border-top: 1px solid var(--hairline);
  display: flex;
  justify-content: flex-end;
}

.btn-cancel {
  font-size: 13px;
  font-weight: 500;
  padding: 6px 16px;
  border-radius: var(--r-pill);
  border: 1px solid var(--hairline-strong);
  color: var(--body);
  cursor: pointer;
  transition: all 0.1s;
}
.btn-cancel:hover { border-color: var(--primary); color: var(--ink); }
</style>
