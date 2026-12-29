<script setup lang="ts">
import { useDeviceStore } from '@/stores'
import { useHid } from '@/composables/useHid'
import { Icon } from '@iconify/vue'

const deviceStore = useDeviceStore()
const { connectDevice } = useHid()

function formatHex(value: number): string {
  return '0x' + value.toString(16).toUpperCase().padStart(4, '0')
}
</script>

<template>
  <Teleport to="body">
    <Transition name="device-modal">
      <div
        v-if="deviceStore.showDeviceList"
        class="overlay"
        @click.self="deviceStore.showDeviceList = false"
      >
        <div class="dialog" role="dialog" aria-modal="true" aria-label="选择设备">
          <div class="dialog-header">
            <Icon icon="mdi:usb" class="dialog-icon" />
            <span class="dialog-title">选择设备</span>
          </div>

          <div v-if="deviceStore.availableDevices.length > 0" class="dialog-body device-list">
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
                <div class="device-meta mono">
                  <span class="meta-badge"><span class="meta-key">VID</span>{{ formatHex(dev.vendor_id) }}</span>
                  <span class="meta-badge"><span class="meta-key">PID</span>{{ formatHex(dev.product_id) }}</span>
                  <span v-if="dev.serial_number" class="meta-badge meta-badge-sn"><span class="meta-key">SN</span>{{ dev.serial_number }}</span>
                </div>
              </div>
              <Icon icon="mdi:chevron-right" class="device-arrow" />
            </button>
          </div>

          <div v-else class="dialog-body dialog-empty">
            <div class="empty-icon-wrap">
              <Icon icon="mdi:usb-off" class="empty-icon" />
            </div>
            <div class="empty-text">未检测到设备</div>
            <div class="empty-hint">请确认 WITRN K2 已通过 USB 连接</div>
          </div>

          <div class="dialog-footer">
            <button class="btn-cancel" @click="deviceStore.showDeviceList = false">取消</button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.overlay {
  position: fixed;
  inset: 0;
  background: rgba(9, 9, 11, 0.38);
  backdrop-filter: blur(2px);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}

.dialog {
  background: var(--surface-card);
  border: 1px solid var(--hairline);
  border-radius: var(--r-xl);
  width: 360px;
  max-width: 90vw;
  box-shadow: 0 24px 64px rgba(0, 0, 0, 0.16);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

/* 弹窗淡入缩放过渡 */
.device-modal-enter-active,
.device-modal-leave-active {
  transition: opacity 0.17s cubic-bezier(0.22, 1, 0.36, 1);
}
.device-modal-enter-active .dialog,
.device-modal-leave-active .dialog {
  transition: transform 0.17s cubic-bezier(0.22, 1, 0.36, 1),
              opacity 0.17s cubic-bezier(0.22, 1, 0.36, 1);
}
.device-modal-leave-active,
.device-modal-leave-active .dialog {
  transition-duration: 0.14s;
}
.device-modal-enter-from,
.device-modal-leave-to {
  opacity: 0;
}
.device-modal-enter-from .dialog,
.device-modal-leave-to .dialog {
  opacity: 0;
  transform: translateY(6px) scale(0.97);
}

.dialog-header {
  display: flex;
  align-items: center;
  gap: var(--sp-2);
  padding: var(--sp-4) var(--sp-5);
  border-bottom: 1px solid var(--hairline);
}
.dialog-icon {
  font-size: 18px;
  color: var(--primary);
  flex-shrink: 0;
}
.dialog-title {
  font-size: 15px;
  font-weight: 600;
  color: var(--ink);
  line-height: 1.3;
}

.dialog-body {
  padding: var(--sp-3);
  max-height: 296px;
  overflow-y: auto;
}

.device-list {
  display: flex;
  flex-direction: column;
  gap: var(--sp-2);
}

.device-item {
  display: flex;
  align-items: center;
  gap: var(--sp-3);
  width: 100%;
  padding: var(--sp-3) var(--sp-3) var(--sp-3) calc(var(--sp-3) + 3px);
  border-radius: var(--r-md);
  border: 1px solid var(--hairline);
  background: var(--surface-card);
  position: relative;
  overflow: hidden;
  cursor: pointer;
  text-align: left;
  transition: border-color 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.device-item::before {
  content: '';
  position: absolute;
  left: 0;
  top: 8px;
  bottom: 8px;
  width: 3px;
  border-radius: 0 2px 2px 0;
  background: var(--hairline-strong);
  transition: background 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.device-item:hover {
  border-color: var(--hairline-strong);
  background: var(--surface-hover);
  box-shadow: var(--shadow-hover);
  transform: translateY(-1px);
}
.device-item:hover::before,
.device-item:focus-visible::before {
  background: var(--primary);
}
.device-item:active {
  transform: translateY(0) scale(0.985);
  box-shadow: var(--shadow-card);
}

.device-icon-wrap {
  width: 36px;
  height: 36px;
  border-radius: var(--r-md);
  background: var(--canvas-soft);
  border: 1px solid var(--hairline);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 18px;
  color: var(--body-strong);
  flex-shrink: 0;
  transition: border-color 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.device-item:hover .device-icon-wrap {
  border-color: var(--hairline-strong);
  background: var(--surface-card);
  color: var(--ink);
}

.device-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 5px;
}
.device-name {
  font-size: 13px;
  font-weight: 600;
  color: var(--ink);
  line-height: 1.3;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.device-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
}
.meta-badge {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  font-size: 10px;
  font-weight: 500;
  line-height: 1.35;
  padding: 1px 5px;
  border-radius: var(--r-xs);
  background: var(--canvas-soft);
  border: 1px solid var(--hairline-soft);
  color: var(--muted);
  white-space: nowrap;
}
.meta-badge-sn {
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
}
.meta-key {
  font-size: 9px;
  font-weight: 600;
  color: var(--muted-soft);
  letter-spacing: 0.25px;
}

.device-arrow {
  font-size: 16px;
  color: var(--muted-soft);
  flex-shrink: 0;
  transition: color 0.16s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.device-item:hover .device-arrow {
  color: var(--ink);
  transform: translateX(2px);
}

.dialog-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  padding: var(--sp-8) var(--sp-5);
}
.empty-icon-wrap {
  width: 44px;
  height: 44px;
  border-radius: var(--r-lg);
  background: var(--canvas-soft);
  border: 1px solid var(--hairline);
  display: flex;
  align-items: center;
  justify-content: center;
  margin-bottom: var(--sp-3);
}
.empty-icon {
  font-size: 22px;
  color: var(--muted-soft);
}
.empty-text {
  font-size: 14px;
  color: var(--body-strong);
  font-weight: 600;
  line-height: 1.4;
}
.empty-hint {
  font-size: 12px;
  color: var(--muted-soft);
  margin-top: var(--sp-1);
  line-height: 1.45;
}

.dialog-footer {
  padding: var(--sp-3) var(--sp-5);
  border-top: 1px solid var(--hairline);
  display: flex;
  justify-content: flex-end;
}

.btn-cancel {
  font-size: 13px;
  font-weight: 500;
  line-height: 1.2;
  padding: 6px 16px;
  border-radius: var(--r-pill);
  border: 1px solid var(--hairline-strong);
  background: var(--surface-card);
  color: var(--body);
  cursor: pointer;
  transition: border-color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              background 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.15s cubic-bezier(0.22, 1, 0.36, 1),
              transform 0.15s cubic-bezier(0.22, 1, 0.36, 1);
}
.btn-cancel:hover {
  border-color: var(--primary);
  background: var(--surface-hover);
  color: var(--ink);
}
.btn-cancel:active {
  transform: scale(0.96);
  background: var(--surface-strong);
}

[data-theme='dark'] .overlay { background: rgba(0, 0, 0, 0.62); }
[data-theme='dark'] .dialog { box-shadow: 0 24px 64px rgba(0, 0, 0, 0.45); }
[data-theme='dark'] .device-icon-wrap { background: var(--surface-strong); border-color: var(--hairline-strong); }
[data-theme='dark'] .device-item:hover .device-icon-wrap { background: var(--surface-card); }
[data-theme='dark'] .meta-badge { background: rgba(255, 255, 255, 0.05); border-color: var(--hairline); }
[data-theme='dark'] .empty-icon-wrap { background: var(--surface-strong); border-color: var(--hairline-strong); }
[data-theme='dark'] .btn-cancel { background: var(--canvas-soft); }
[data-theme='dark'] .btn-cancel:hover { background: var(--surface-hover); }
</style>
