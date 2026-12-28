import type { Track } from './api'
class Menu {
  at = $state<{ x: number; y: number; tracks: Track[]; playlist?: number } | null>(null)
  open(e: MouseEvent, tracks: Track[], playlist?: number) {
    e.preventDefault(); e.stopPropagation()
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect(), k = e.type === 'contextmenu'
    this.at = { x: k ? e.clientX : r.right, y: k ? e.clientY : r.bottom + 4, tracks, playlist }
  }
  close() { this.at = null }
}
export const menu = new Menu()
