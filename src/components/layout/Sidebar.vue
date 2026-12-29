<script setup lang="ts">
import { ref, computed, watch, inject, onMounted, nextTick } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import { Icon } from '@iconify/vue'
import { useSettingsStore } from '@/stores'
import { THEME_SWITCH_KEY, type ThemeMode } from '@/utils/themeTransition'

const router = useRouter()
const route = useRoute()
const settingsStore = useSettingsStore()
const switchTheme = inject(THEME_SWITCH_KEY, (next: ThemeMode) => {
  settingsStore.theme = next
})

const isDark = computed(() => settingsStore.theme === 'dark')

function toggleTheme(e: MouseEvent) {
  switchTheme(isDark.value ? 'light' : 'dark', e)
}

const navItems = [
  { path: '/voltage', label: '主页', icon: 'mdi:home-outline' },
  { path: '/pdo', label: '日志', icon: 'mdi:file-document-outline' },
  { path: '/wire', label: '线阻', icon: 'mdi:electric-switch' },
  { path: '/history', label: '历史', icon: 'mdi:history' },
  { path: '/settings', label: '设置', icon: 'mdi:cog-outline' },
]

const btnRefs = ref<HTMLButtonElement[]>([])
const indicatorTop = ref(0)
const indicatorHeight = ref(0)
const indicatorReady = ref(false)

const activeIndex = computed(() => {
  const idx = navItems.findIndex(item => item.path === route.path)
  return idx >= 0 ? idx : 0
})

function syncIndicator(instant = false) {
  const el = btnRefs.value[activeIndex.value]
  if (!el) return
  if (instant) indicatorReady.value = false
  indicatorTop.value = el.offsetTop
  indicatorHeight.value = el.offsetHeight
  if (instant) {
    requestAnimationFrame(() => { indicatorReady.value = true })
  }
}

watch(activeIndex, () => {
  void nextTick(() => syncIndicator(false))
})

onMounted(() => {
  void nextTick(() => syncIndicator(true))
})
</script>

<template>
  <aside class="sidebar">
    <nav class="sidebar-nav">
      <!-- 滑动高亮指示块 -->
      <span
        v-show="indicatorHeight > 0"
        class="nav-indicator"
        :class="{ 'nav-indicator--animated': indicatorReady }"
        :style="{ transform: `translateY(${indicatorTop}px)`, height: `${indicatorHeight}px` }"
        aria-hidden="true"
      ></span>
      <button
        v-for="item in navItems"
        :key="item.path"
        ref="btnRefs"
        class="nav-item"
        :class="{ 'nav-item--active': route.path === item.path }"
        @click="router.push(item.path)"
      >
        <Icon :icon="item.icon" class="nav-icon" />
        <span class="nav-label">{{ item.label }}</span>
      </button>
    </nav>

    <div class="sidebar-footer">
      <button
        type="button"
        class="theme-btn"
        :title="isDark ? '切换为浅色主题' : '切换为深色主题'"
        :aria-label="isDark ? '切换为浅色主题' : '切换为深色主题'"
        @click="toggleTheme($event)"
      >
        <Icon :icon="isDark ? 'mdi:weather-sunny' : 'mdi:weather-night'" class="nav-icon" />
        <span class="nav-label">{{ isDark ? '浅色' : '深色' }}</span>
      </button>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  width: var(--sidebar-w);
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  background: var(--canvas-soft);
  border-right: 1px solid var(--hairline);
  padding: var(--sp-3) 0;
  flex-shrink: 0;
}

.sidebar-footer {
  display: flex;
  flex-direction: column;
  padding-top: var(--sp-2);
  border-top: 1px solid var(--hairline-soft);
}

.theme-btn {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 3px;
  padding: 9px var(--sp-2);
  margin: 0 var(--sp-2);
  border-radius: var(--r-md);
  color: var(--muted);
  font-size: 11px;
  font-weight: 500;
  background: transparent;
  transition: color 0.16s ease, background 0.16s ease, transform 0.14s ease;
}

.theme-btn:hover {
  background: var(--surface-hover);
  color: var(--ink);
}

.theme-btn:active {
  transform: scale(0.96);
}

.sidebar-nav {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: var(--sp-1);
}

.nav-indicator {
  position: absolute;
  top: 0;
  left: var(--sp-2);
  right: var(--sp-2);
  border-radius: var(--r-md);
  background: var(--surface-card);
  box-shadow: var(--shadow-card), inset 0 0 0 1px var(--hairline-strong);
  pointer-events: none;
  z-index: 0;
}
.nav-indicator::before {
  content: '';
  position: absolute;
  left: 0;
  top: 12px;
  bottom: 12px;
  width: 2.5px;
  border-radius: 0 2px 2px 0;
  background: var(--primary);
}
.nav-indicator--animated {
  transition: transform 0.24s cubic-bezier(0.22, 1, 0.36, 1),
              height 0.24s cubic-bezier(0.22, 1, 0.36, 1);
}

.nav-item {
  position: relative;
  z-index: 1;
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
  background: transparent;
  transition: color 0.16s ease, background 0.16s ease, transform 0.14s ease;
}

.nav-item:hover:not(.nav-item--active) {
  background: var(--surface-hover);
  color: var(--ink);
}

.nav-item:active {
  transform: scale(0.96);
}

.nav-item--active {
  color: var(--ink);
  font-weight: 600;
}

.nav-item--active .nav-icon {
  color: var(--ink);
  transform: scale(1.04);
}

.nav-icon {
  font-size: 20px;
  line-height: 1;
  transition: color 0.16s ease, transform 0.2s cubic-bezier(0.22, 1, 0.36, 1);
}

.nav-label {
  letter-spacing: 0.3px;
  white-space: nowrap;
}
</style>
