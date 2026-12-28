import { invoke } from './api'

/** The click of Cover Flow, the click wheel and the volume knob. The sound itself is made in Rust. */
class Click {
  on = $state(true)
  level = $state(0.5)
  private last = 0
  private t: any
  async init() {
    try { const v = JSON.parse((await invoke<string | null>('kv_get', { key: 'click' })) ?? 'null'); if (v) { this.on = v.on !== false; if (v.level >= 0 && v.level <= 1) this.level = v.level } } catch { /* keep the usual click */ }
  }
  set(w: { on?: boolean; level?: number }) {
    if (w.on != null) this.on = w.on
    if (w.level != null) this.level = Math.min(1, Math.max(0, w.level))
    clearTimeout(this.t); this.t = setTimeout(() => void invoke('kv_set', { key: 'click', value: JSON.stringify({ on: this.on, level: this.level }) }), 250)
    this.tick()
  }
  /** Closer together than this, clicks blur into a buzz. */
  tick() { const now = performance.now(); if (!this.on || !this.level || now - this.last < 28) return; this.last = now; void invoke('click', { level: this.level }) }
  private way = 0
  /** For controls that turn: a click each time they have gone one step further, and at once when they first move. */
  grab(step: number) { this.way = step; this.ready() }
  turn(by: number, step: number) { this.way += Math.abs(by); if (this.way >= step) { this.way %= step; this.tick() } }
  private asked = -9999
  /** Opens the sound output ahead of the first click, so that one is on time too. Cheap enough to call on every pointer move. */
  ready() { const now = performance.now(); if (!this.on || !this.level || now - this.asked < 3000) return; this.asked = now; void invoke('click', { level: null }) }
}
export const click = new Click()
