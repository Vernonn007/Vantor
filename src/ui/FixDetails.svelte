<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, plural, time, type Track } from '../lib/api'
  import { fix } from '../lib/fix.svelte'
  import { lib } from '../lib/library.svelte'
  import { nav } from '../lib/nav.svelte'
  import Art from './Art.svelte'
  import Icon from './Icon.svelte'
  let { tracks }: { tracks: Track[] } = $props()
  type Key = 'title' | 'artist' | 'album' | 'albumArtist' | 'year' | 'genre' | 'no' | 'disc'
  type Match = { title: string | null; artist: string; album: string; albumArtist: string; year: number | null; genre: string | null; no: number | null; disc: number | null; duration: number | null; cover: string | null; sure: boolean }
  // svelte-ignore state_referenced_locally -- the window is opened afresh for each choice of tracks
  const list = tracks, whole = list.length > 1, first = list[0]
  const FIELDS: [Key, string][] = whole ? [['album', 'Album'], ['albumArtist', 'Album artist'], ['year', 'Year'], ['genre', 'Genre']] : [['title', 'Title'], ['artist', 'Artist'], ['albumArtist', 'Album artist'], ['album', 'Album'], ['year', 'Year'], ['genre', 'Genre'], ['no', 'Track'], ['disc', 'Disc']]
  // Where the songs of an album disagree the field starts empty, and stays as it is unless something is typed.
  const was = Object.fromEntries(FIELDS.map(([k]) => { const v = list.map((t) => (k === 'album' && t.single ? '' : String(t[k] ?? ''))); return [k, v.every((x) => x === v[0]) ? v[0] : ''] })) as Record<Key, string>
  let val = $state({ ...was }), found = $state.raw<Match[] | null>(null), sel = $state(-1), cover = $state<string | null>(null), files = $state(false), busy = $state(false), err = $state(''), dlg: HTMLDialogElement
  const changed = $derived(FIELDS.filter(([k]) => val[k].trim() !== was[k] && val[k].trim() !== '').map(([k]) => k)), fixed = $derived(list.some((t) => t.fixed))
  const art = lib.albumOf.get(first.id)?.art ?? first.art
  const big = (u: string, s: number) => u.replace('100x100bb', `${s}x${s}bb`)
  async function look() {
    found = null; sel = -1; err = ''
    try {
      const r = await invoke<Match[]>('details_find', { title: val.title || first.title, artist: whole ? val.albumArtist || first.albumArtist : val.artist || first.artist, album: val.album || '', duration: whole ? 0 : first.duration, whole })
      found = r; if (r[0]?.sure) use(0)
    } catch (e) { found = []; err = String(e) }
  }
  function use(i: number) { const m = found![i]; sel = i; for (const [k] of FIELDS) val[k] = m[k] == null ? was[k] : String(m[k]); cover = m.cover }
  async function done() {
    await lib.load(); const a = nav.at.album && !lib.albumByKey.has(nav.at.album) ? lib.albumOf.get(first.id) : null
    if (a) nav.at = { ...nav.at, album: a.key }
    fix.close()
  }
  async function save() {
    busy = true; err = ''
    try {
      const f = Object.fromEntries(changed.map((k) => [k, ['year', 'no', 'disc'].includes(k) ? parseInt(val[k]) || null : val[k].trim()]))
      const bad = await invoke<string[]>('details_save', { ids: list.map((t) => t.id), fix: f, cover, files })
      if (bad.length) { await lib.load(); err = `Saved in VANTOR. ${bad.slice(0, 3).join(' ')}${bad.length > 3 ? ` And ${bad.length - 3} more.` : ''}` } else await done()
    } catch (e) { err = String(e) }
    busy = false
  }
  async function undo() { busy = true; err = ''; try { await invoke('details_undo', { ids: list.map((t) => t.id) }); await done() } catch (e) { err = String(e) } busy = false }
  onMount(() => { dlg.showModal(); void look() })
</script>
<dialog bind:this={dlg} class="panel" aria-labelledby="fx" oncancel={(e) => { e.preventDefault(); fix.close() }} onkeydown={(e) => e.stopPropagation()} onpointerdown={(e) => { if (e.target === dlg) fix.close() }}>
  <form onsubmit={(e) => { e.preventDefault(); void save() }}>
    <header><div class="cut"><h2 class="display" id="fx">Fix details</h2><p class="dim cut">{whole ? `${plural(list.length, 'song')} on ${first.album}` : `${first.title}, ${time(first.duration)}`}</p></div><button type="button" class="flat" aria-label="Close" onclick={() => fix.close()}><Icon n="close" /></button></header>
    <div class="two">
      <section aria-label="Matches"><div class="h"><h3>Found online</h3><button type="button" class="flat text" disabled={!found} onclick={look}>Search again</button></div>
        <div class="ms scroll">{#if !found}<p class="dim pad" role="status">Searching</p>
          {:else}{#each found as m, i (i)}<button type="button" class="m" class:on={sel === i} aria-pressed={sel === i} onclick={() => use(i)}>{#if m.cover}<img src={m.cover} alt="" loading="lazy" />{:else}<i></i>{/if}<span class="cut"><span class="cut b">{m.title ?? m.album}</span><span class="cut dim b">{m.artist}</span><span class="cut dim b">{[m.title ? m.album : null, m.year, m.duration ? time(m.duration) : null].filter(Boolean).join(', ')}</span></span></button>
            {:else}<p class="dim pad">Nothing matched. Correct the {whole ? 'album or artist' : 'title or artist'} here and search again, or type the details yourself.</p>{/each}{/if}</div></section>
      <section aria-label="Details"><div class="cv"><button type="button" class:on={!cover} aria-pressed={!cover} onclick={() => (cover = null)}><Art id={art} size={240} /><span class="dim">Current cover</span></button>{#if sel >= 0 && found?.[sel]?.cover}{@const u = found[sel].cover!}<button type="button" class:on={!!cover} aria-pressed={!!cover} onclick={() => (cover = u)}><img src={big(u, 400)} alt="" /><span class="dim">New cover</span></button>{/if}</div>
        <div class="fs">{#each FIELDS as [k, n] (k)}<label class={k}><span class="dim">{n}</span><input class="field" bind:value={val[k]} inputmode={['year', 'no', 'disc'].includes(k) ? 'numeric' : undefined} placeholder={was[k] ? '' : whole ? 'Differs or empty' : 'Empty'} />{#if changed.includes(k) && was[k]}<span class="was dim cut">Was {was[k]}</span>{/if}</label>{/each}</div></section>
    </div>
    {#if err}<p class="er" role="alert">{err}</p>{/if}
    <footer><label class="ck"><input type="checkbox" bind:checked={files} /><span>Also save into the music {whole ? 'files' : 'file'}<span class="dim sm">{files ? 'Other players will see it too. Each file is checked before it is replaced, but this cannot be undone from VANTOR.' : 'Off: only VANTOR uses these details, and you can go back at any time.'}</span></span></label>
      <span class="ac">{#if fixed}<button type="button" class="flat text" disabled={busy} onclick={undo}>Use the file's own details</button>{/if}<button type="submit" class="key text" disabled={busy || (!changed.length && !cover && !(files && fixed))}>{busy ? 'Saving' : 'Save'}</button></span></footer>
  </form>
</dialog>
<style>
  dialog { width: min(860px, calc(100vw - 48px)); max-height: calc(100vh - 48px); padding: 0; border: 0; border-radius: var(--r-m); box-shadow: var(--panel-edge), 0 30px 90px -10px rgba(0,0,0,.7); overflow: hidden; animation: fx var(--d-nav) var(--out); } dialog::backdrop { background: rgba(0,0,0,.55); } @keyframes fx { from { opacity: 0; transform: translateY(10px); } }
  form { display: flex; flex-direction: column; max-height: calc(100vh - 48px); padding: 20px 24px; gap: 16px; } header { display: flex; justify-content: space-between; align-items: flex-start; } h2 { font-size: var(--x5); } h3 { font-size: var(--x2); font-weight: 500; }
  .two { display: grid; grid-template-columns: minmax(0, 300px) minmax(0, 1fr); gap: 28px; min-height: 0; flex: 1; } section { display: flex; flex-direction: column; min-height: 0; gap: 8px; } .h { display: flex; justify-content: space-between; align-items: center; height: 32px; margin-right: -4px; }
  .ms { height: 372px; margin: 0 -8px; } .m { display: grid; grid-template-columns: 52px minmax(0, 1fr); gap: 12px; align-items: center; width: 100%; padding: 8px; border-radius: var(--r-s); text-align: left; } .m:hover { background: var(--wash); } .m.on { background: var(--wash); box-shadow: inset 0 0 0 1px var(--accent); } .m img, .m i { width: 52px; height: 52px; border-radius: var(--r-art); background: var(--wash); object-fit: cover; } .b { display: block; } .pad { padding: 8px; }
  .cv { display: flex; gap: 14px; min-height: 130px; } .cv button { width: 104px; display: grid; gap: 6px; font-size: var(--x1); text-align: left; } .cv img { width: 104px; height: 104px; object-fit: cover; border-radius: var(--r-art); display: block; } .cv button > :global(:first-child) { outline: 2px solid transparent; outline-offset: 2px; } .cv .on > :global(:first-child) { outline-color: var(--accent); }
  .fs { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px 12px; align-content: start; overflow: auto; padding: 2px; margin: -2px; } .fs label { grid-column: span 2; display: grid; gap: 4px; align-content: start; font-size: var(--x1); } .fs .title, .fs .album { grid-column: span 4; } .fs .year, .fs .no, .fs .disc { grid-column: span 1; } .fs .genre { grid-column: span 1; } .fs input { width: 100%; font-size: var(--x2); }
  footer { display: flex; justify-content: space-between; align-items: center; gap: 24px; } .ck { display: flex; gap: 10px; align-items: flex-start; max-width: 460px; } .ck input { margin: 3px 0 0; accent-color: var(--accent); } .sm { display: block; font-size: var(--x1); } .ac { display: flex; gap: 8px; align-items: center; } .er { color: var(--ink); }
</style>
