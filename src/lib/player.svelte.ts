import { Channel, invoke, khz, listen, type PlayerState } from './api'
import { lib, shelve } from './library.svelte'

class Player {
  s = $state.raw<PlayerState>({ queue: [], index: 0, playing: false, pos: 0, volume: 0.7, shuffle: false, repeat: 'off', output: { device: '', rate: 0, channels: 0, format: '', is_default: true, exclusive: false, bits: 32, bluetooth: false }, exclusive: false, note: null, sourceRate: 0, resampling: false, error: null, rev: 0 })
  /** Whole seconds, for text. Anything smooth reads `now()` each frame instead. */
  sec = $state(0)
  private base = 0
  private at = 0
  item = $derived(this.s.queue[this.s.index])
  track = $derived(this.item ? lib.byId.get(this.item.id) : undefined)
  duration = $derived(this.track?.duration ?? 0)

  /** What stands between the file and the device. An empty list means every sample arrives unchanged. */
  changes = $derived.by(() => {
    const t = this.track, o = this.s.output, r: string[] = []
    if (!t) return r
    if (!o.exclusive) r.push(this.s.note ?? (this.s.exclusive ? 'Exclusive output starts when you press play.' : 'Sound goes through the Windows mixer, which can change the samples.'))
    if (this.s.resampling) r.push(`This file is converted from ${khz(t.rate)} to ${khz(o.rate)}.`)
    if (this.s.volume < 1) r.push('The volume is below full, which scales every sample.')
    if (!/FLAC|ALAC|WAV|AIFF|PCM/i.test(t.codec)) r.push(`${t.codec} files are compressed with some loss.`)
    else if ((t.bits ?? 16) > Math.min(24, o.bits)) r.push(`The device takes ${o.bits} bits and this file has ${t.bits}.`)
    return r
  })
  /** The device and mode chosen in Settings, kept between sessions. */
  wanted = $state<{ device: string | null; exclusive: boolean }>({ device: null, exclusive: false })
  output(w: Partial<{ device: string | null; exclusive: boolean }>) {
    const was = this.wanted; this.wanted = { ...was, ...w }
    if (this.wanted.device !== was.device) this.cmd('device', { name: this.wanted.device })
    if (this.wanted.exclusive !== was.exclusive) this.cmd('exclusive', { on: this.wanted.exclusive })
    void invoke('kv_set', { key: 'output', value: JSON.stringify(this.wanted) })
  }

  now() { const p = this.s.playing ? this.base + (performance.now() - this.at) / 1000 : this.base; return Math.min(p, this.duration || p) }
  private anchor(p: number) { this.base = p; this.at = performance.now(); this.sec = Math.floor(p) }

  async init() {
    await listen<PlayerState>('player', (e) => { const p = e.payload; if (performance.now() - this.turned < 500) p.volume = this.s.volume; this.s = p; this.anchor(e.payload.pos); this.save(); this.carryOn() })
    await listen<[number, boolean]>('position', (e) => { this.anchor(e.payload[0]) })
    setInterval(() => { if (this.s.playing && !document.hidden) this.sec = Math.floor(this.now()) }, 250)
    document.addEventListener('visibilitychange', () => { this.seen(!document.hidden); this.sec = Math.floor(this.now()) })
    this.s = await invoke<PlayerState>('player'); this.anchor(this.s.pos)
    try { const o = JSON.parse((await invoke<string | null>('kv_get', { key: 'output' })) ?? 'null'); if (o) this.output({ device: typeof o.device === 'string' ? o.device : null, exclusive: !!o.exclusive }) } catch { /* use the Windows default */ }
    this.carry = (await invoke<string | null>('kv_get', { key: 'carry_on' })) !== 'off'
    const saved = await invoke<string | null>('kv_get', { key: 'session' })
    if (saved && !this.s.queue.length) try {
      const v = JSON.parse(saved); const ids = v.ids.filter((i: number) => lib.byId.has(i))
      this.cmd('volume', { v: v.volume }); this.cmd('repeat', { mode: v.repeat })
      if (ids.length) this.cmd('play', { ids, index: Math.min(v.index, ids.length - 1), pos: v.pos, play: false })
    } catch { /* a damaged session just starts empty */ }
  }
  /** Whether music goes on after the last song in the queue. */
  carry = $state(true)
  setCarry(on: boolean) { this.carry = on; void invoke('kv_set', { key: 'carry_on', value: on ? 'on' : 'off' }); this.carryOn() }
  private carried = -1
  /** As the last song starts, the next album in Cover Flow's order joins the queue, or random songs when shuffling.
      Doing it this early keeps the join gapless. It happens once per song, so taking them out again is respected. */
  private carryOn() {
    const { queue, index, playing, repeat, shuffle } = this.s, it = queue[index]
    if (!this.carry || !playing || !it || repeat !== 'off' || index < queue.length - 1 || this.carried === it.uid) return
    this.carried = it.uid
    if (shuffle) {
      const had = new Set(queue.map((q) => q.id)), fresh = lib.tracks.filter((t) => !had.has(t.id)), from = (fresh.length ? fresh : lib.tracks.filter((t) => t.id !== it.id)).map((t) => t.id)
      for (let i = 0; i < Math.min(25, from.length); i++) { const j = i + Math.floor(Math.random() * (from.length - i)); [from[i], from[j]] = [from[j], from[i]] }
      this.add(from.slice(0, 25))
    } else {
      const shelf = shelve(lib.albums, lib.shelf), key = lib.albumOf.get(it.id)?.key, next = shelf[(shelf.findIndex((a) => a.key === key) + 1) % shelf.length]
      if (next) this.add(next.tracks.map((t) => t.id))
    }
  }
  private t: any
  private save() {
    clearTimeout(this.t)
    this.t = setTimeout(() => invoke('kv_set', { key: 'session', value: JSON.stringify({ ids: this.s.queue.map((q) => q.id), index: this.s.index, pos: this.now(), volume: this.s.volume, repeat: this.s.repeat }) }), 600)
  }
  cmd(name: string, a: Record<string, unknown> = {}) { return invoke('command', { name, a }) }
  play(ids: number[], index = 0) { if (ids.length) return this.cmd('play', { ids, index }) }
  toggle() { if (this.item) this.cmd('toggle'); else if (lib.tracks.length) this.play(lib.albums.flatMap((a) => a.tracks.map((t) => t.id))) }
  next() { this.cmd('next') }
  prev() { this.cmd('prev') }
  seek(pos: number) { this.anchor(pos); this.cmd('seek', { pos }) }
  /** While a knob turns, reports from the engine still carry the level of a moment ago and must not pull it back. */
  private turned = -1000
  volume(v: number) { v = Math.min(1, Math.max(0, v)); this.turned = performance.now(); this.s = { ...this.s, volume: v }; this.cmd('volume', { v }) }
  shuffle() { this.cmd('shuffle', { on: !this.s.shuffle }) }
  repeat() { this.cmd('repeat', { mode: { off: 'all', all: 'one', one: 'off' }[this.s.repeat] }) }
  add(ids: number[], next = false) { if (ids.length) this.cmd('add', { ids, next }) }

  // Live spectrum. One stream shared by every visualiser, stopped when nobody is looking.
  viz = new Float32Array(100).fill(-140)
  private users = 0
  watch() {
    if (this.users++ === 0) this.stream()
    return () => { if (--this.users === 0) invoke('viz_stop') }
  }
  private stream() { const ch = new Channel<ArrayBuffer>(); ch.onmessage = (b) => { this.viz = new Float32Array(b as ArrayBuffer) }; invoke('viz_start', { ch }) }
  /** A minimised window has nothing to draw, so the analysis stops too. */
  seen(on: boolean) { if (this.users) on ? this.stream() : invoke('viz_stop') }
}
export const player = new Player()
