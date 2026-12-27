import { createRouter, createWebHistory } from 'vue-router'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/',
      redirect: '/voltage',
    },
    {
      path: '/voltage',
      name: 'voltage',
      component: () => import('./views/VoltageView.vue'),
    },
    {
      path: '/pdo',
      name: 'pdo',
      component: () => import('./views/PdoView.vue'),
    },
    {
      path: '/wire',
      name: 'wire',
      component: () => import('./views/WireView.vue'),
    },
    {
      path: '/history',
      name: 'history',
      component: () => import('./views/HistoryView.vue'),
    },
    {
      path: '/settings',
      name: 'settings',
      component: () => import('./views/SettingsView.vue'),
    },
  ],
})

export default router
