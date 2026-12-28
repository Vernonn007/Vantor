import { invoke } from './api'
import { cssVars, parseTheme, PRESETS, SWATCHES, type Channel, type Level, type Theme } from './theme'

const RATE: Record<Level, number> = { subtle: 0.62, natural: 1, expressive: 1.25, cinematic: 1.7 }
const AMP: Record<Level, number> = { subtle: 0.35, natural: 1, expressive: 1.3, cinematic: 1.6 }
const clone = <T,>(x: T): T => JSON.parse(JSON.stringify(x))
const mq = matchMedia('(prefers-reduced-motion: reduce)')

class Design {
  /** What the app is wearing right now, including unsaved edits. */
  t = $state<Theme>(clone(PRESETS[0]))
  custom = $state<Theme[]>([])
  reduced = $state(mq.matches)
  all = $derived([...PRESETS, ...this.custom])
  source = $derived(this.all.find((x) => x.id === this.t.id) ?? PRESETS[0])
  dirty = $derived(JSON.stringify(this.source) !== JSON.stringify(this.t))

  level(c: Channel): Level { return this.t.motion[c] ?? this.t.motion.all }
  ms(c: Channel, base: number) { return this.reduced ? 0 : base * RATE[this.level(c)] }
  amp(c: Channel) { return this.reduced ? 0 : AMP[this.level(c)] }

  vars = $derived.by(() => {
    const v = cssVars(this.t)
    const d = { nav: 420, album: 480, button: 150, artwork: 620, lyrics: 520 } as const
    for (const [c, b] of Object.entries(d)) v[`--d-${c}`] = this.ms(c as Channel, b) + 'ms'
    v['--press'] = String(1 - 0.03 * this.amp('button')); v['--hover'] = String(1 + 0.012 * this.amp('button'))
    v['--slide'] = 26 * this.amp('nav') + 'px'
    return v
  })

  async load() {
    mq.addEventListener('change', () => (this.reduced = mq.matches))
    try {
      const raw = await invoke<string | null>('kv_get', { key: 'design' })
      if (raw) {
        const v = JSON.parse(raw)
        this.custom = (v.custom ?? []).map(parseTheme).filter(Boolean)
        // Version 2: Obsidian Gold was chosen as VANTOR's identity, so a look left on from comparing gives way to it once.
        const cur = v.v >= 2 || v.current?.custom ? parseTheme(v.current) : null
        if (cur) this.t = { ...cur, custom: this.custom.some((x) => x.id === cur.id) }
      }
    } catch { /* fall back to the first preset */ }
    $effect.root(() => {
      $effect(() => { const s = document.documentElement.style; for (const [k, v] of Object.entries(this.vars)) s.setProperty(k, v) })
      let timer: any
      $effect(() => { const value = JSON.stringify({ v: 2, current: this.t, custom: this.custom }); clearTimeout(timer); timer = setTimeout(() => invoke('kv_set', { key: 'design', value }), 300) })
    })
  }
  use(t: Theme) { this.t = clone(t) }
  reset() { this.t = clone(this.source) }
  private name(base: string) { let n = base, i = 2; while (this.all.some((x) => x.name === n)) n = `${base} ${i++}`; return n }
  saveNew(name: string) { const x: Theme = { ...clone(this.t), id: crypto.randomUUID(), name: this.name(name.trim() || 'My theme'), custom: true }; this.custom.push(x); this.t = clone(x); return x }
  save() { const i = this.custom.findIndex((x) => x.id === this.t.id); if (i >= 0) this.custom[i] = clone(this.t) }
  duplicate(t: Theme) { const x: Theme = { ...clone(t), id: crypto.randomUUID(), name: this.name(t.name + ' copy'), custom: true }; this.custom.push(x); this.use(x) }
  rename(id: string, name: string) { name = name.trim(); if (!name) return; const x = this.custom.find((y) => y.id === id); if (x) x.name = name; if (this.t.id === id) this.t.name = name }
  remove(id: string) { this.custom = this.custom.filter((x) => x.id !== id); if (this.t.id === id) this.use(PRESETS[0]) }
  add(raw: unknown) { const p = parseTheme(raw); if (!p) return null; p.id = crypto.randomUUID(); p.name = this.name(p.name); this.custom.push(p); this.use(p); return p }
  /** Take one part from another theme. */
  take(from: Theme, part: 'colors' | 'finish' | 'layout' | 'type' | 'details' | 'motion') {
    const f = clone(from)
    if (part === 'details') { this.t.progress = f.progress; this.t.meter = f.meter; this.t.now = f.now; this.t.reflections = f.reflections; this.t.tint = f.tint } else (this.t as any)[part] = f[part]
  }
}
export { SWATCHES }
export const design = new Design()
