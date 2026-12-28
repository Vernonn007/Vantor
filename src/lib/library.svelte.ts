import { open } from '@tauri-apps/plugin-dialog'
import { group, sortName, VARIOUS } from './albums'
import { invoke, listen, type Album, type ArtInfo, type Playlist, type Track } from './api'

class Library {
  tracks = $state.raw<Track[]>([])
  arts = $state.raw(new Map<string, ArtInfo>())
  playlists = $state.raw<Playlist[]>([])
  folders = $state.raw<string[]>([])
  /** By folder: whether it can be reached and when it was last read. */
  folderInfo = $state.raw(new Map<string, { there: boolean; at: number | null }>())
  history = $state.raw<[number, number][]>([])
  ready = $state(false)
  scan = $state<{ done: number; total: number } | null>(null)
  measure = $state<{ done: number; total: number } | null>(null)
  error = $state('')

  byId = $derived(new Map(this.tracks.map((t) => [t.id, t])))
  shelf = $state<Shelf>('artist')
  setShelf(by: Shelf) { this.shelf = by; void invoke('kv_set', { key: 'shelf', value: by }) }
  albums = $derived(group(this.tracks, this.arts))
  albumOf = $derived.by(() => { const m = new Map<number, Album>(); for (const a of this.albums) for (const t of a.tracks) m.set(t.id, a); return m })
  albumByKey = $derived(new Map(this.albums.map((a) => [a.key, a])))
  /** Everyone an album is credited to, with their own songs. An album by several artists is listed under each of them. */
  artists = $derived.by(() => {
    const m = new Map<string, { name: string; albums: Album[]; tracks: Track[] }>()
    const put = (name: string, a: Album, l: Track[]) => { const x = m.get(name) ?? m.set(name, { name, albums: [], tracks: [] }).get(name)!; x.albums.push(a); x.tracks.push(...l) }
    for (const a of this.albums) {
      if (a.artist === VARIOUS) put(VARIOUS, a, a.tracks)
      for (const name of new Set(a.tracks.map((t) => t.albumArtist))) if (name !== VARIOUS || a.artist !== VARIOUS) put(name, a, a.tracks.filter((t) => t.albumArtist === name))
    }
    return [...m.values()].sort((a, b) => sortName(a.name).localeCompare(sortName(b.name))).map((a) => ({ ...a, count: a.tracks.length }))
  })
  total = $derived(this.tracks.reduce((n, t) => n + t.duration, 0))
  measured = $derived(this.tracks.filter((t) => t.energy != null).length)

  async load() {
    const [l, h] = await Promise.all([invoke<{ tracks: Track[]; arts: ArtInfo[]; playlists: Playlist[]; folders: string[] }>('library'), invoke<[number, number][]>('history')])
    this.arts = new Map(l.arts.map((a) => [a.id, a])); this.tracks = l.tracks; this.playlists = l.playlists; this.folders = l.folders; this.history = h
    this.ready = true
  }
  private again = false
  async rescan(): Promise<void> {
    // A folder added while another is being read gets its turn straight after.
    if (this.scan) { this.again = true; return }
    this.error = ''; this.scan = { done: 0, total: 0 }
    try { if ((await invoke<number>('scan')) > 0) await this.load() } catch (e) { this.error = String(e) }
    this.scan = null; await this.look()
    if (this.again) { this.again = false; return this.rescan() }
    void this.measureAll()
  }
  async look() { this.folderInfo = new Map((await invoke<[string, boolean, number | null][]>('folder_info')).map(([f, there, at]) => [f, { there, at }])) }
  async setFolders(f: string[]) { await invoke('set_folders', { folders: f }); this.folders = f; await this.look(); await this.rescan() }
  /** Asks for a folder and adds it. Gives back the folder chosen, or null. */
  async addFolder(): Promise<string | null> {
    const p = await open({ directory: true, multiple: false, title: 'Choose a folder with music' }); if (typeof p !== 'string') return null
    const old = this.folders.find((x) => x.toLowerCase() === p.toLowerCase()); if (old) return old
    void this.setFolders([...this.folders, p]); return p
  }
  async measureAll() {
    if (this.measured >= this.tracks.length) return
    await invoke('measure_all').catch((e) => (this.error = String(e)))
    this.flush(); this.measure = null
  }
  private pending = new Map<number, Partial<Track>>()
  private flush() {
    if (!this.pending.size) return
    const p = this.pending; this.pending = new Map()
    this.tracks = this.tracks.map((t) => (p.has(t.id) ? { ...t, ...p.get(t.id) } : t))
  }
  listen() {
    listen<[number, number]>('scan', (e) => (this.scan = { done: e.payload[0], total: e.payload[1] }))
    let last = 0
    listen<any>('measured', ({ payload: p }) => {
      if (p.energy != null) this.pending.set(p.id, { bpm: p.bpm, lufs: p.lufs, energy: p.energy })
      if (performance.now() - last > 1500) { last = performance.now(); this.measure = { done: p.done, total: p.total }; this.flush() }
    })
    listen<[number, number]>('played', ({ payload: [id, at] }) => {
      this.history = [[id, at], ...this.history]
      this.tracks = this.tracks.map((t) => (t.id === id ? { ...t, plays: t.plays + 1, last: at } : t))
    })
  }
  async fav(id: number, on = !this.byId.get(id)?.fav) {
    this.tracks = this.tracks.map((t) => (t.id === id ? { ...t, fav: on } : t))
    await invoke('favourite', { id, on })
  }
  async playlist(op: 'create' | 'rename' | 'delete' | 'add' | 'set', a: { id?: number; name?: string; tracks?: number[] }) { this.playlists = await invoke<Playlist[]>('playlist', { op, ...a }) }
}
export { sortName }
/** The letter a name is filed under: accents are ignored, and anything else goes under #. */
export const initial = (s: string) => { const c = sortName(s).normalize('NFD')[0]?.toUpperCase() ?? '#'; return /[A-Z]/.test(c) ? c : '#' }
export type Shelf = 'artist' | 'album'
/** Cover Flow's order. Names under # come first, so each letter is one unbroken run. */
export function shelve(albums: Album[], by: Shelf) {
  const word = (a: Album) => (by === 'album' ? a.title : a.artist), rank = (a: Album) => +(initial(word(a)) !== '#')
  return [...albums].sort((a, b) => rank(a) - rank(b) || sortName(word(a)).localeCompare(sortName(word(b))) || (by === 'album' ? sortName(a.artist).localeCompare(sortName(b.artist)) : 0) || (a.year ?? 0) - (b.year ?? 0) || a.title.localeCompare(b.title))
}
export const lib = new Library()
