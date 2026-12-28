<script lang="ts">
  import { bestOf, plural, span } from '../lib/api'
  import { design } from '../lib/design.svelte'
  import { fix } from '../lib/fix.svelte'
  import { lib, sortName } from '../lib/library.svelte'
  import { menu } from '../lib/menu.svelte'
  import { nav, type LibTab } from '../lib/nav.svelte'
  import { player } from '../lib/player.svelte'
  import Art from '../ui/Art.svelte'
  import Grid from '../ui/Grid.svelte'
  import Icon from '../ui/Icon.svelte'
  import Segmented from '../ui/Segmented.svelte'
  import Quality from '../ui/Quality.svelte'
  import Songs from '../ui/Songs.svelte'
  import Tile from '../ui/Tile.svelte'
  import Empty from './Empty.svelte'
  import Folders from './Folders.svelte'
  let order = $state<'artist' | 'title' | 'added' | 'year'>('artist')
  const at = $derived(nav.at), L = $derived(design.t.layout)
  const album = $derived(at.album ? lib.albumByKey.get(at.album) : undefined), artist = $derived(at.artist ? lib.artists.find((x) => x.name === at.artist) : undefined), list = $derived(at.playlist != null ? lib.playlists.find((p) => p.id === at.playlist) : undefined)
  const ptracks = $derived(list ? list.tracks.map((i) => lib.byId.get(i)!).filter(Boolean) : [])
  const albums = $derived.by(() => { const l = [...lib.albums]; if (order === 'title') l.sort((a, b) => sortName(a.title).localeCompare(sortName(b.title))); if (order === 'added') l.sort((a, b) => b.added - a.added); if (order === 'year') l.sort((a, b) => (b.year ?? 0) - (a.year ?? 0)); return l })
  const songs = $derived([...lib.tracks].sort((a, b) => sortName(a.title).localeCompare(sortName(b.title))))
  const size = $derived({ minimal: 208, classic: 148, audiophile: 164, immersive: 236, studio: 148 }[L])
  const best = $derived(album ? bestOf(album.tracks) : null)
  let sure = $state(false); $effect(() => { at.playlist; sure = false })
</script>
{#if !lib.tracks.length}<Empty />
{:else if album}
  <div class="page scroll detail">
    <div class="sleeve"><Art id={album.art} size="full" vt="sleeve" lazy={false} fade={false} /></div>
    <div class="info"><button class="flat text back" onclick={() => nav.back()}><Icon n="back" s={15} />Back</button>
      <h1 class="display">{album.title}</h1><p class="by"><button class="link" onclick={() => nav.go({ view: 'library', tab: 'artists', artist: album.artist })}>{album.artist}</button></p>
      <p class="dim">{[album.year, plural(album.tracks.length, 'song'), span(album.tracks.reduce((n, t) => n + t.duration, 0))].filter(Boolean).join(', ')}</p>{#if best}<p class="bq"><Quality t={best} kind="line" /></p>{/if}
      <div class="acts"><button class="key text" onclick={() => player.play(album.tracks.map((t) => t.id))}><Icon n="play" s={14} />Play</button><button class="key text" onclick={() => player.add(album.tracks.map((t) => t.id), true)}>Play next</button><button class="key text" onclick={() => fix.open(album.tracks)}>Fix details</button><button class="flat" aria-label="More" onclick={(e) => menu.open(e, album.tracks)}><Icon n="more" /></button></div>
      <Songs tracks={album.tracks} numbers plain />
    </div>
  </div>
{:else if artist}
  <div class="page scroll pad"><button class="flat text back" onclick={() => nav.back()}><Icon n="back" s={15} />Back</button><div class="ph"><h1 class="display">{artist.name}</h1><button class="key text" onclick={() => player.play(artist.tracks.map((t) => t.id))}><Icon n="play" s={14} />Play all</button></div><p class="dim">{plural(artist.albums.length, 'album')}, {plural(artist.count, 'song')}</p>
    <div class="grid" style:--c="{size}px">{#each artist.albums as a (a.key)}<Tile {a} />{/each}</div></div>
{:else if list}
  <div class="page col pad"><div class="ph"><input class="name display" aria-label="Playlist name" value={list.name} onchange={(e) => lib.playlist('rename', { id: list.id, name: e.currentTarget.value.trim() || list.name })} />
      {#if ptracks.length}<button class="key text" onclick={() => player.play(ptracks.map((t) => t.id))}><Icon n="play" s={14} />Play</button>{/if}
      {#if sure}<button class="key text" onclick={async () => { await lib.playlist('delete', { id: list.id }); nav.go({ view: 'library', tab: 'playlists' }) }}>Delete “{list.name}”</button><button class="flat text" onclick={() => (sure = false)}>Keep it</button>{:else}<button class="flat" aria-label="Delete playlist" onclick={() => (sure = true)}><Icon n="trash" /></button>{/if}</div>
    <p class="dim">{plural(ptracks.length, 'song')}, {span(ptracks.reduce((n, t) => n + t.duration, 0))}</p>
    {#if ptracks.length}<div class="fill"><Songs tracks={ptracks} playlist={list.id} /></div>{:else}<p class="hint dim">This playlist is empty. Right-click a song or an album anywhere and choose “Add to {list.name}”.</p>{/if}</div>
{:else if at.folder}{#key at.folder}<Folders dir={at.folder} />{/key}
{:else}
  <div class="page col">
    <div class="tb"><Segmented label="Library section" items={{ albums: 'Albums', artists: 'Artists', songs: 'Songs', playlists: 'Playlists', folders: 'Folders' } as Record<LibTab, string>} value={at.tab} pick={(tab) => nav.go({ view: 'library', tab })} />
      <span class="dim n">{at.tab === 'songs' ? plural(songs.length, 'song') : at.tab === 'artists' ? plural(lib.artists.length, 'artist') : at.tab === 'playlists' ? plural(lib.playlists.length, 'playlist') : at.tab === 'folders' ? plural(lib.folders.length, 'folder') : plural(albums.length, 'album')}</span>
      <span class="rt">{#if at.tab === 'folders'}<button class="key text" disabled={!!lib.scan} onclick={() => lib.rescan()}>{lib.scan ? 'Checking' : 'Check for changes'}</button><button class="key text" onclick={() => lib.addFolder()}><Icon n="plus" s={15} />Add a folder</button>
      {:else if at.tab !== 'playlists'}<button class="key text" title="Find missing or wrong details and choose what to fix" onclick={() => nav.go({ view: 'fixall' })}><Icon n="edit" s={15} />Fix all</button>{/if}
      {#if at.tab === 'albums'}<label class="dim so">Sort by <select class="field" bind:value={order}><option value="artist">Artist</option><option value="title">Title</option><option value="added">Recently added</option><option value="year">Year</option></select></label>{/if}</span></div>
    {#if at.tab === 'albums'}{#key order}<Grid items={albums} id="albums {order}" min={size} gx={22} gy={26} key={(a) => a.key}>{#snippet cell(a)}<Tile {a} />{/snippet}</Grid>{/key}
    {:else if at.tab === 'songs'}<div class="fill side"><Songs tracks={songs} tech={L === 'audiophile' || L === 'studio'} /></div>
    {:else if at.tab === 'artists'}<Grid items={lib.artists} id="artists" min={290} gx={14} gy={6} key={(a) => a.name}>{#snippet cell(a)}<button class="ar" onclick={() => nav.go({ view: 'library', tab: 'artists', artist: a.name })}><span class="fan">{#each a.albums.slice(0, 3) as x, i (x.key)}<span style:--i={i}><Art id={x.art} size={240} /></span>{/each}</span><span class="cut"><strong class="cut">{a.name}</strong><span class="dim">{plural(a.count, 'song')}</span></span></button>{/snippet}</Grid>
    {:else if at.tab === 'folders'}<Folders />
    {:else}<div class="scroll fill pad0"><div class="arts">{#each lib.playlists as p (p.id)}<button class="ar" onclick={() => nav.go({ view: 'library', tab: 'playlists', playlist: p.id })}><span class="fan">{#each p.tracks.slice(0, 3) as x, i (i)}<span style:--i={i}><Art id={lib.byId.get(x)?.art} size={240} /></span>{/each}</span><span class="cut"><strong class="cut">{p.name}</strong><span class="dim">{plural(p.tracks.length, 'song')}</span></span></button>{/each}
      <button class="ar new" onclick={async () => { await lib.playlist('create', { name: 'New playlist' }); nav.go({ view: 'library', tab: 'playlists', playlist: lib.playlists.reduce((a, b) => (a.id > b.id ? a : b)).id }) }}><span class="fan plus"><Icon n="plus" /></span><span>New playlist</span></button></div></div>{/if}
  </div>
{/if}
<style>
  .page { height: 100%; } .col { display: flex; flex-direction: column; } .pad { padding: 20px 32px 32px; } .fill { flex: 1; min-height: 0; } .side { padding: 0 20px; } .pad0 { padding: 6px 21px 32px 32px; }
  .tb { display: flex; align-items: center; gap: 16px; padding: 14px 32px 16px; } .rt { margin-left: auto; display: flex; align-items: center; gap: 18px; } .so { display: flex; align-items: center; gap: 10px; white-space: nowrap; } .n { white-space: nowrap; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(var(--c), 1fr)); gap: 26px 22px; }
  .detail { display: grid; grid-template-columns: minmax(240px, min(42%, 62vh)) minmax(0, 1fr); gap: 48px; padding: 32px 37px 48px 48px; align-items: start; } .sleeve { position: sticky; top: 0; } .sleeve :global(.art) { box-shadow: 0 0 0 1px rgba(0,0,0,.2), 0 26px 50px -18px rgba(0,0,0,var(--shadow)); }
  .info { min-width: 0; } .back { margin: -6px 0 14px -10px; padding-right: 14px; } h1 { font-size: var(--x6); overflow-wrap: anywhere; } .by { font-size: var(--x4); padding: 8px 0 4px; } .link:hover { text-decoration: underline; text-underline-offset: 4px; text-decoration-thickness: 1px; } .bq { padding-top: 6px; } .acts { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; margin: 22px 0 24px; }
  .ph { display: flex; align-items: center; gap: 16px; padding-bottom: 6px; } .pad .grid { margin-top: 26px; } .pad .fill { margin: 18px -10px 0; } .name { flex: 1; min-width: 0; border: 0; background: none; padding: 0; font-size: var(--x5); outline-offset: 6px; } .hint { padding-top: 32px; }
  .arts { display: grid; grid-template-columns: repeat(auto-fill, minmax(290px, 1fr)); gap: 6px 14px; } .ar { display: flex; align-items: center; gap: 18px; padding: 10px; border-radius: var(--r-m); min-width: 0; } .ar:hover { background: var(--wash); } .ar strong { display: block; font-weight: 500; font-size: var(--x3); }
  .fan { position: relative; width: 96px; height: 64px; flex: none; } .fan > span { position: absolute; left: 0; top: 0; width: 64px; z-index: calc(3 - var(--i)); transform: translateX(calc(var(--i) * 15px)) scale(calc(1 - var(--i) * .1)); transition: transform calc(var(--d-album) * .6) var(--out); } .fan > span :global(.art) { box-shadow: 0 0 0 1px rgba(0,0,0,.25), 0 3px 8px rgba(0,0,0,.25); } .ar:hover .fan > span { transform: translateX(calc(var(--i) * 19px)) scale(calc(1 - var(--i) * .1)); } .plus { display: grid; place-items: center; width: 64px; margin-right: 32px; box-shadow: inset 0 0 0 1px var(--line); border-radius: var(--r-art); }
</style>
