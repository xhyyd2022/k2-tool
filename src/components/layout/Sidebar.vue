<script setup lang="ts">
import { useRouter, useRoute } from 'vue-router'
import { Icon } from '@iconify/vue'

const router = useRouter()
const route = useRoute()

const navItems = [
  { path: '/voltage', label: '主页', icon: 'mdi:home-outline' },
  { path: '/pdo', label: 'PDO', icon: 'mdi:file-document-outline' },
  { path: '/wire', label: '线阻', icon: 'mdi:electric-switch' },
  { path: '/history', label: '记录', icon: 'mdi:history' },
  { path: '/settings', label: '设置', icon: 'mdi:cog-outline' },
]
</script>

<template>
  <aside class="sidebar">
    <nav class="sidebar-nav">
      <button
        v-for="item in navItems"
        :key="item.path"
        class="nav-item"
        :class="{ 'nav-item--active': route.path === item.path }"
        @click="router.push(item.path)"
      >
        <Icon :icon="item.icon" class="nav-icon" />
        <span class="nav-label">{{ item.label }}</span>
      </button>
    </nav>
  </aside>
</template>

<style scoped>
.sidebar {
  width: var(--sidebar-w);
  background: var(--canvas-soft);
  border-right: 1px solid var(--hairline);
  padding: var(--sp-3) 0;
  flex-shrink: 0;
}

.sidebar-nav {
  display: flex;
  flex-direction: column;
  gap: var(--sp-1);
}

.nav-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 3px;
  padding: 10px var(--sp-2);
  margin: 0 var(--sp-2);
  border-radius: var(--r-md);
  color: var(--muted);
  font-size: 11px;
  font-weight: 500;
  box-shadow: inset 0 0 0 0px transparent;
  transition: background 0.15s, color 0.15s, box-shadow 0.15s;
}

.nav-item:hover {
  background: var(--surface-hover);
  color: var(--ink);
}

.nav-item--active {
  background: var(--surface-card);
  color: var(--ink);
  font-weight: 600;
  box-shadow: var(--shadow-card), inset 0 0 0 1px var(--hairline-strong);
}

.nav-item--active .nav-icon {
  color: var(--ink);
}

.nav-icon {
  font-size: 20px;
  line-height: 1;
  transition: color 0.15s;
}

.nav-label {
  letter-spacing: 0.3px;
}
</style>
