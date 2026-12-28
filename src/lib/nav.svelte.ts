import { flushSync } from 'svelte'
import { design } from './design.svelte'

export type View = 'library' | 'flow' | 'now' | 'studio' | 'discover' | 'search' | 'settings' | 'compare' | 'fixall'
export type LibTab = 'albums' | 'artists' | 'songs' | 'playlists' | 'folders'
export type Place = { view: View; tab: LibTab; album: string | null; artist: string | null; playlist: number | null; folder: string | null }
const ORDER: View[] = ['library', 'flow', 'now', 'studio', 'discover', 'search', 'settings', 'fixall', 'compare']

class Nav {
  at = $state<Place>({ view: 'flow', tab: 'albums', album: null, artist: null, playlist: null, folder: null })
  stack = $state.raw<Place[]>([])
  studio = $state(false)
  queue = $state(false)
  full = $state(false)
  query = $state('')
  /** Album whose sleeve should fly between grid and page. */
  hero = $state<string | null>(null)
  private vt: any

  go(p: Partial<Place>, back = false) {
    const to: Place = { ...this.at, album: null, artist: null, playlist: null, folder: null, ...p }
    if (JSON.stringify(to) === JSON.stringify(this.at)) return
    const from = this.at
    if (!back) this.stack = [...this.stack.slice(-30), from]
    const deep = (x: Place) => (x.folder ? x.folder.split('\\').length : +!!(x.album || x.artist || x.playlist)), deeper = Math.sign(deep(to) - deep(from))
    const dir = back ? -1 : deeper || Math.sign(ORDER.indexOf(to.view) - ORDER.indexOf(from.view)) || 1
    if (to.album || from.album) this.hero = to.album ?? from.album
    this.change(() => { this.at = to }, dir)
  }
  back() { const p = this.stack.at(-1); if (!p) return; this.stack = this.stack.slice(0, -1); this.go(p, true) }
  settle() { const on = !!this.vt; this.vt?.skipTransition?.(); this.vt = null; return on }
  /** A new click never waits for the previous transition. */
  change(fn: () => void, dir = 1) {
    this.vt?.skipTransition?.()
    if (design.reduced || !document.startViewTransition) return fn()
    document.documentElement.dataset.dir = dir < 0 ? 'back' : 'on'
    this.vt = document.startViewTransition(() => flushSync(fn))
    const vt = this.vt; vt.finished.catch(() => {}).then(() => { if (this.vt === vt) this.vt = null }); this.vt.ready.catch(() => {})
  }
}
export const nav = new Nav()
