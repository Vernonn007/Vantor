import type { Track } from './api'
export type Folder = { path: string; name: string; tracks: Track[] }
const by = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })
const bare = (p: string) => p.replace(/[\\/]+$/, '')
/** Windows ignores case in paths, so this does too. */
export const inside = (p: string, dir: string) => p.toLowerCase().startsWith(bare(dir).toLowerCase() + '\\')
export const sameDir = (a: string, b: string) => bare(a).toLowerCase() === bare(b).toLowerCase()
export const leaf = (p: string) => bare(p).split('\\').at(-1) || p
/** Reads a folder the way File Explorer lists it: folders by name, then its own songs, with 2 before 10. */
export function read(dir: string, all: Track[]) {
  const n = bare(dir).length + 1, subs = new Map<string, Folder>(), here: Track[] = []
  for (const t of all) {
    if (!inside(t.path, dir)) continue
    const rest = t.path.slice(n), k = rest.indexOf('\\')
    if (k < 0) { here.push(t); continue }
    const name = rest.slice(0, k), key = name.toLowerCase(); let f = subs.get(key)
    if (!f) subs.set(key, (f = { path: t.path.slice(0, n + k), name, tracks: [] }))
    f.tracks.push(t)
  }
  return { here: here.sort((a, b) => by.compare(a.path, b.path)), subs: [...subs.values()].sort((a, b) => by.compare(a.name, b.name)) }
}
/** Everything under a folder in the order it plays: its own songs first, then each folder in turn. */
export function through(dir: string, all: Track[]): Track[] { const r = read(dir, all); return [...r.here, ...r.subs.flatMap((s) => through(s.path, s.tracks))] }
/** The steps from a chosen folder down to this one. */
export function trail(dir: string, roots: string[]): Folder[] {
  const root = roots.filter((r) => sameDir(r, dir) || inside(dir, r)).sort((a, b) => a.length - b.length)[0]; if (!root) return [{ path: dir, name: leaf(dir), tracks: [] }]
  const out = [{ path: root, name: leaf(root), tracks: [] as Track[] }]; let at = bare(root)
  for (const s of bare(dir).slice(at.length + 1).split('\\').filter(Boolean)) out.push({ path: (at += '\\' + s), name: s, tracks: [] })
  return out
}
