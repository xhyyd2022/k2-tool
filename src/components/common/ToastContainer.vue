<script setup lang="ts">
import { useToast } from '@/composables/useToast'
import { Icon } from '@iconify/vue'

const { toasts } = useToast()

const iconMap: Record<string, string> = {
  success: 'mdi:check-circle-outline',
  warning: 'mdi:alert-outline',
  error: 'mdi:close-circle-outline',
  info: 'mdi:information-outline',
}
</script>

<template>
  <Teleport to="body">
    <div class="toast-container">
      <TransitionGroup name="toast">
        <div
          v-for="t in toasts"
          :key="t.id"
          class="toast-item"
          :class="'toast--' + t.type"
        >
          <Icon :icon="iconMap[t.type]" class="toast-icon" />
          <span class="toast-msg">{{ t.message }}</span>
        </div>
      </TransitionGroup>
    </div>
  </Teleport>
</template>

<style scoped>
.toast-container {
  position: fixed;
  top: 48px;
  right: 16px;
  z-index: 9999;
  display: flex;
  flex-direction: column;
  gap: 8px;
  pointer-events: none;
}

.toast-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 16px;
  border-radius: 8px;
  font-size: 13px;
  font-weight: 500;
  box-shadow: 0 4px 16px rgba(0,0,0,0.15);
  pointer-events: auto;
  min-width: 200px;
  max-width: 360px;
}

.toast--success { background: var(--semantic-success); color: #fff; }
.toast--warning { background: var(--semantic-warning); color: #fff; }
.toast--error   { background: var(--semantic-error); color: #fff; }
.toast--info    { background: var(--surface-card); color: var(--ink); border: 1px solid var(--hairline); }

.toast-icon { flex-shrink: 0; font-size: 18px; }
.toast-msg  { flex: 1; line-height: 1.4; }

.toast-enter-active { transition: all 0.3s ease; }
.toast-leave-active { transition: all 0.2s ease; }
.toast-enter-from   { opacity: 0; transform: translateX(40px); }
.toast-leave-to     { opacity: 0; transform: translateX(40px); }
</style>