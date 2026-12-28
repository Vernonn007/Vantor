import { invoke, listen, type Track } from './api'
import { lib } from './library.svelte'

export type Match = { title: string | null; artist: string; album: string; albumArtist: string; year: number | null; genre: string | null; no: number | null; disc: number | null; duration: number | null; cover: string | null; sure: boolean; albumFits: boolean }
export type Field = 'title' | 'artist' | 'album' | 'albumArtist' | 'year' | 'genre' | 'no' | 'disc'
export type Change = { k: Field; name: string; from: string; to: string; missing: boolean; on: boolean }
export type Group = 'ready' | 'choose' | 'differ' | 'none'
export type Row = { t: Track; list: Match[]; pick: number; m: Match | null; changes: Change[]; cover: string | null; coverOn: boolean; group: Group; take: boolean }
const NAMES: Record<Field, string> = { title: 'Title', artist: 'Artist', album: 'Album', albumArtist: 'Album artist', year: 'Year', genre: 'Genre', no: 'Track', disc: 'Disc' }
/** Spelling that only differs in case, accents, punctuation or order is not worth offering. */
const same = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().split(/[^\p{L}\p{N}]+/u).filter((w) => w && w !== 'and').sort().join(' ')

class FixAll {
  found = $state.raw(new Map<number, Match[]>())
  counts = $state.raw<[number, number, number, number]>([0, 0, 0, 0])
  search = $state.raw<{ done: number; total: number; running: boolean; note: string | null } | null>(null)
  saving = $state.raw<{ done: number; total: number; running: boolean; ids: number[]; failed: string[]; files: boolean } | null>(null)
  /** What the listener decided, by track: another match, a field switched on or off, or the whole song. */
  picks = $state<Record<number, number>>({})
  fields = $state<Record<string, boolean>>({})
  songs = $state<Record<number, boolean>>({})
  private ready = false

  async open() {
    this.counts = await invoke('fix_counts')
    if (this.ready) return
    this.ready = true
    void listen<{ done: number; total: number; running: boolean; note: string | null; got: [number, Match[]] | null }>('finding', ({ payload: p }) => {
      if (p.got) this.found = new Map(this.found).set(p.got[0], p.got[1])
      this.search = { done: p.done, total: p.total, running: p.running, note: p.note }
      if (!p.running) void invoke<[number, number, number, number]>('fix_counts').then((c) => (this.counts = c))
    })
    let seen = 0
    void listen<NonNullable<FixAll['saving']>>('fixing', ({ payload: p }) => { this.saving = p; if (!p.running || p.done - seen >= 25) { seen = p.running ? p.done : 0; void lib.load().then(async () => { if (!p.running) this.counts = await invoke('fix_counts') }) } })
    this.found = new Map(await invoke<[number, Match[]][]>('fix_found'))
  }
  row(t: Track, list: Match[]): Row {
    const auto = list.findIndex((m) => m.sure && m.albumFits), pick = this.picks[t.id] ?? (auto >= 0 ? auto : list.findIndex((m) => m.sure)), m = list[pick] ?? null
    const has: Record<Field, string> = { title: t.title, artist: t.artist, album: t.single ? '' : t.album, albumArtist: t.single ? '' : t.albumArtist, year: String(t.year ?? ''), genre: t.genre ?? '', no: String(t.no ?? ''), disc: String(t.disc ?? '') }
    const changes: Change[] = []
    if (m) for (const k of Object.keys(NAMES) as Field[]) {
      const to = m[k] == null ? '' : String(m[k]), from = has[k], missing = !from
      // A track number only means something on the album it came from.
      if (!to || same(to) === same(from) || ((k === 'no' || k === 'disc') && !(m.albumFits || t.single))) continue
      if (k === 'disc' && missing && to === '1') continue
      changes.push({ k, name: NAMES[k], from, to, missing, on: this.fields[`${t.id} ${k}`] ?? missing })
    }
    const cover = m?.cover ?? null, coverOn = !!cover && (this.fields[`${t.id} cover`] ?? !t.art), useful = coverOn || changes.some((c) => c.missing)
    const group: Group = !list.length ? 'none' : !m ? 'choose' : this.picks[t.id] != null || useful ? 'ready' : 'differ'
    return { t, list, pick, m, changes, cover, coverOn, group, take: !!m && (coverOn || changes.some((c) => c.on)) && (this.songs[t.id] ?? true) }
  }
  rows = $derived.by(() => {
    const r: Row[] = []
    // In the order they were found, so the list only ever grows at the end.
    for (const [id, l] of this.found) { const t = lib.byId.get(id); if (!t) continue; const x = this.row(t, l); if (x.group === 'none' || x.group === 'choose' || x.changes.length || x.coverOn) r.push(x) }
    return r
  })
  taken = $derived(this.rows.filter((r) => r.take))

  find(all: boolean) { void invoke('fix_search', { on: true, all }).catch((e) => (lib.error = String(e))) }
  stop() { void invoke('fix_search', { on: false, all: false }) }
  apply(files: boolean) {
    const num = ['year', 'no', 'disc'], items = this.taken.map((r) => ({ id: r.t.id, cover: r.coverOn ? r.cover : null, fix: Object.fromEntries(r.changes.filter((c) => c.on).map((c) => [c.k, num.includes(c.k) ? +c.to : c.to])) }))
    this.saving = { done: 0, total: items.length, running: true, ids: [], failed: [], files }
    void invoke('fix_apply', { items, files }).catch((e) => { this.saving = null; lib.error = String(e) })
  }
  halt() { void invoke('fix_stop') }
  async undo() { const ids = this.saving?.ids ?? []; try { await invoke('details_undo', { ids }) } catch (e) { lib.error = String(e) } this.saving = null; await lib.load(); this.counts = await invoke('fix_counts') }
}
export const fixall = new FixAll()
