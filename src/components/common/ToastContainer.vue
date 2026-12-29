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
    <div class="toast-container" role="status" aria-live="polite">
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
  bottom: 44px;
  right: 16px;
  z-index: 9999;
  display: flex;
  flex-direction: column;
  gap: 8px;
  pointer-events: none;
}

.toast-item {
  --toast-accent: var(--muted-soft);
  position: relative;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 9px 14px 9px 15px;
  border-radius: var(--r-md);
  background: var(--surface-card);
  color: var(--ink);
  border: 1px solid var(--hairline-strong);
  box-shadow: var(--shadow-hover);
  font-size: 12px;
  font-weight: 500;
  pointer-events: auto;
  overflow: hidden;
  min-width: 184px;
  max-width: 340px;
}

.toast-item::before {
  content: '';
  position: absolute;
  left: 0;
  top: 0;
  bottom: 0;
  width: 3px;
  background: var(--toast-accent);
}

.toast--success { --toast-accent: var(--semantic-success); }
.toast--warning { --toast-accent: var(--semantic-warning); }
.toast--error   { --toast-accent: var(--semantic-error); }
.toast--info    { --toast-accent: var(--muted-soft); }

.toast-icon { flex-shrink: 0; font-size: 16px; color: var(--toast-accent); }
.toast-msg  { flex: 1; line-height: 1.4; color: var(--ink); }

.toast-enter-active { transition: opacity 0.22s ease, transform 0.24s cubic-bezier(0.22, 1, 0.36, 1); }
.toast-leave-active { transition: opacity 0.16s ease, transform 0.16s ease; }
.toast-move         { transition: transform 0.2s ease; }
.toast-enter-from   { opacity: 0; transform: translateX(18px); }
.toast-leave-to     { opacity: 0; transform: translateX(18px); }

@media (prefers-reduced-motion: reduce) {
  .toast-enter-active,
  .toast-leave-active,
  .toast-move {
    transition: none;
  }
  .toast-enter-from,
  .toast-leave-to {
    transform: none;
  }
}
</style>