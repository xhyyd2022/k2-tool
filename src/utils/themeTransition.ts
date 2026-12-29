import { nextTick, type InjectionKey } from 'vue'

export type ThemeMode = 'light' | 'dark'
export type SwitchThemeFn = (next: ThemeMode, e?: MouseEvent) => void

export const THEME_SWITCH_KEY: InjectionKey<SwitchThemeFn> = Symbol('switchTheme')

let activeTransitionId = 0

/**
 * 执行零延迟圆形扩散视图过渡的主题切换。
 * 过渡期间通过 html[data-theme-transition='active'] 禁用全站 CSS transition，
 * 确保按钮、侧边栏、卡片、边框与图表在同一快照帧同步翻转。
 */
export function setThemeWithTransition(
  next: ThemeMode,
  applyFn: (t: ThemeMode) => void,
  origin?: { x: number; y: number }
) {
  const prefersReduced =
    typeof window !== 'undefined'
    && typeof window.matchMedia === 'function'
    && window.matchMedia('(prefers-reduced-motion: reduce)').matches

  if (typeof document === 'undefined' || !document.startViewTransition || prefersReduced) {
    applyFn(next)
    return
  }

  const root = document.documentElement
  const x = origin?.x ?? window.innerWidth / 2
  const y = origin?.y ?? window.innerHeight / 2
  const endRadius = Math.hypot(
    Math.max(x, window.innerWidth - x),
    Math.max(y, window.innerHeight - y)
  )

  const transitionId = ++activeTransitionId
  root.dataset.themeTransition = 'active'

  try {
    const vt = document.startViewTransition(async () => {
      applyFn(next)
      await nextTick()
    })

    vt.ready
      .then(() => {
        root.animate(
          {
            clipPath: [
              `circle(0px at ${x}px ${y}px)`,
              `circle(${endRadius}px at ${x}px ${y}px)`,
            ],
          },
          {
            duration: 360,
            easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
            pseudoElement: '::view-transition-new(root)',
          }
        )
      })
      .catch(() => {})

    vt.finished
      .catch(() => {})
      .finally(() => {
        if (transitionId === activeTransitionId) {
          delete root.dataset.themeTransition
        }
      })
  } catch {
    if (transitionId === activeTransitionId) {
      delete root.dataset.themeTransition
    }
    applyFn(next)
  }
}
