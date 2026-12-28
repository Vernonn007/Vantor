import type { Album, ArtInfo, Track } from './api'

export const VARIOUS = 'Various artists'
export const sortName = (s: string) => s.replace(/^(the|a|an) /i, '').toLowerCase()
const same = (s: string) => sortName(s.normalize('NFKC').trim().replace(/\s+/g, ' '))

/** A soundtrack named after its film, show or game. A bare "Original Soundtrack" could belong to anything, so it does not count. */
function soundtrack(title: string) {
  if (!/\b(soundtrack|motion picture|original score|ost)\b/i.test(title)) return false
  return /[\p{L}\p{N}]/u.test(title.replace(/\b(original|official|soundtracks?|motion|picture|movie|film|series|animated|television|tv|game|video|score|ost|music|songs?|from|the|and|inspired|by|of|deluxe|edition|vol|volume|\d+)\b/gi, ''))
}

/** Songs into albums. Many files name each song's own singer as the album artist, which would split one album into several.
    Songs with the same album title belong together when they share an artist or a cover, or when it is a named soundtrack.
    Two artists can both have a "Greatest Hits", so a matching title alone is not enough. */
export function group(tracks: Track[], arts: Map<string, ArtInfo>): Album[] {
  const titles = new Map<string, Track[][]>()
  for (const t of tracks) {
    // A song without an album stands under its own title, and only joins songs by the same artist.
    const k = same(t.album), sets = titles.get(k) ?? titles.set(k, []).get(k)!, ost = !t.single && soundtrack(t.album)
    const fits = (o: Track) => same(o.albumArtist) === same(t.albumArtist) || (!t.single && !o.single && (ost || (!!t.art && o.art === t.art)))
    const hit = sets.filter((s) => s.some(fits))
    if (!hit.length) { sets.push([t]); continue }
    hit[0].push(t)
    // One song can show that two groups were the same album all along.
    for (const s of hit.slice(1)) { hit[0].push(...s); sets.splice(sets.indexOf(s), 1) }
  }
  return [...titles.values()].flat().map((l) => {
    const by = new Map<string, Track[]>(), n = new Map<string, number>()
    for (const t of l) { const k = same(t.albumArtist); (by.get(k) ?? by.set(k, []).get(k)!).push(t); if (t.art) n.set(t.art, (n.get(t.art) ?? 0) + 1) }
    // Named after whoever made most of it, otherwise after nobody in particular.
    const most = [...by.values()].sort((x, y) => y.length - x.length)[0], artist = most.length * 2 > l.length ? most[0].albumArtist : VARIOUS
    // The sleeve most tracks agree on; if they are tied, the sharpest one.
    const art = [...n].sort((x, y) => y[1] - x[1] || (arts.get(y[0])?.w ?? 0) - (arts.get(x[0])?.w ?? 0))[0]?.[0] ?? null
    return {
      key: (l[0].albumArtist + '\u0000' + l[0].album).toLowerCase(), title: l[0].album, artist, art, year: l.find((t) => t.year != null)?.year ?? null, added: l.reduce((m, t) => Math.max(m, t.added), 0),
      tracks: l.sort((x, y) => (x.disc ?? 1) - (y.disc ?? 1) || (x.no ?? 999) - (y.no ?? 999) || x.title.localeCompare(y.title)),
    }
  }).sort((a, b) => sortName(a.artist).localeCompare(sortName(b.artist)) || (a.year ?? 0) - (b.year ?? 0) || a.title.localeCompare(b.title))
}
