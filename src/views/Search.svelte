<script lang="ts">
  import { lib } from '../lib/library.svelte'
  import { nav } from '../lib/nav.svelte'
  import { plural } from '../lib/api'
  import Songs from '../ui/Songs.svelte'
  import Tile from '../ui/Tile.svelte'
  const norm = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
  const q = $derived(norm(nav.query.trim()).split(/\s+/).filter(Boolean)), hit = (s: string) => { const x = norm(s); return q.every((w) => x.includes(w)) }
  const songs = $derived(q.length ? lib.tracks.filter((t) => hit(`${t.title} ${t.artist} ${t.album}`)).sort((a, b) => +hit(b.title) - +hit(a.title)) : [])
  const albums = $derived(q.length ? lib.albums.filter((a) => hit(`${a.title} ${a.artist}`)) : [])
</script>
<div class="p">{#if songs.length || albums.length}
  {#if albums.length}<h2 class="display">{plural(albums.length, 'album')}</h2><div class="r">{#each albums.slice(0, 30) as a (a.key)}<div><Tile {a} /></div>{/each}</div>{/if}
  <h2 class="display">{plural(songs.length, 'song')}</h2><div class="s"><Songs tracks={songs} /></div>
{:else}<div class="n"><h2 class="display">{q.length ? `Nothing matches “${nav.query.trim()}”` : 'Search your library'}</h2><p class="dim">Try part of a title, an artist or an album.</p></div>{/if}</div>
<style>.p { height: 100%; padding: 20px 32px 0; display: flex; flex-direction: column; } h2 { font-size: var(--x4); padding-bottom: 14px; } .r { display: grid; grid-auto-flow: column; grid-auto-columns: 148px; gap: 18px; overflow-x: auto; padding: 4px 4px 14px; margin: -4px -4px 14px; flex: none; } .r > div { min-width: 0; } .s { flex: 1; min-height: 0; margin: 0 -10px; } .n { margin: auto; text-align: center; } .n h2 { padding-bottom: 6px; }</style>
