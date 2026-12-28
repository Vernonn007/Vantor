<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { open } from '@tauri-apps/plugin-dialog'
  import { invoke } from '../lib/api'
  import { fix } from '../lib/fix.svelte'
  import { parse } from '../lib/lrc'
  import { player } from '../lib/player.svelte'
  let { big = false }: { big?: boolean } = $props()
  type Found = { kind: 'online' | 'chosen' | 'own' | 'instrumental' | 'none' | 'off' | 'error'; text: string | null; note: string | null }
  let got = $state.raw<Found | null>(null), slow = $state(false), cur = $state(-1), y = $state(0), H = $state(0), err = $state(''), box: HTMLElement | undefined = $state()
  // Looked up again when the song changes, and when its title or artist has been corrected.
  const id = $derived(player.track?.id), who = $derived(player.track ? player.track.title + '\n' + player.track.artist : ''), ly = $derived(got?.text ? parse(got.text) : null)
  const FROM = { online: 'Lyrics from LRCLIB', chosen: 'Lyrics from the file you chose', own: 'Lyrics from the music file' } as Record<string, string>
  let run = 0
  async function load(again = false) {
    const me = ++run, t = id; got = null; cur = -1; err = ''; slow = false; if (t == null) return
    const wait = setTimeout(() => { if (me === run) slow = true }, 250)
    try { const r = await invoke<Found>('lyrics', { id: t, again }); if (me === run) got = r } catch (e) { if (me === run) got = { kind: 'error', text: null, note: String(e) } }
    clearTimeout(wait); if (me === run) slow = false
  }
  $effect(() => { void who; void id; void load() })
  onMount(() => { const t = setInterval(() => { if (!ly?.synced || document.hidden) return; const p = player.now() + 0.18; let i = -1; for (let j = 0; j < ly.lines.length && ly.lines[j].at! <= p; j++) i = j; if (i !== cur) cur = i }, 60); return () => clearInterval(t) })
  $effect(() => { cur; H; ly; if (!ly?.synced) return; tick().then(() => { const el = box?.children[Math.max(0, cur)] as HTMLElement | undefined; if (el) y = H * 0.38 - el.offsetTop - el.offsetHeight / 2 }) })
  async function pick() {
    err = ''; const p = await open({ multiple: false, filters: [{ name: 'Lyrics', extensions: ['lrc', 'txt'] }] })
    if (typeof p === 'string' && id != null) try { await invoke('lyrics_import', { id, path: p }); await load() } catch (e) { err = String(e) }
  }
</script>
<div class="wrap" class:big>
  <div class="ly" class:fade={!!ly} bind:clientHeight={H}>
    {#if ly?.synced}
      <div class="roll" bind:this={box} style:transform="translateY({y}px)">{#each ly.lines as l, i (i)}<button class="display" class:on={i === cur} class:past={i < cur} onclick={() => player.seek(l.at!)}>{l.text || '\u2022'}</button>{/each}</div>
    {:else if ly}
      <div class="plain scroll">{#each ly.lines as l, i (i)}<p>{l.text || '\u00a0'}</p>{/each}</div>
    {:else if got}
      <div class="none" role="status">
        {#if got.kind === 'instrumental'}<p class="display">Instrumental</p><p class="dim">This one has no words.</p><button class="flat text at" onclick={() => load(true)}>Look again</button>
        {:else if got.kind === 'off'}<p class="display">Online lyrics are off</p><p class="dim">Turn them on in Settings, or look up just this song.</p><button class="key text" onclick={() => load(true)}>Find lyrics</button>
        {:else}<p class="display">{got.kind === 'error' ? 'Lyrics are out of reach' : 'No lyrics found online'}</p><p class="dim">{got.kind === 'error' ? got.note : 'If the title or artist is spelled wrong, fixing it often helps.'}</p>
          <div class="b"><button class="key text" onclick={() => load(true)}>Try again</button>{#if got.kind !== 'error' && player.track}<button class="key text" onclick={() => fix.open([player.track!])}>Fix details</button>{/if}<button class="flat text" onclick={pick}>Choose a file</button></div>{/if}
        {#if err}<p role="alert">{err}</p>{/if}</div>
    {:else if slow}<div class="none" role="status"><p class="dim">Looking for lyrics</p></div>{/if}
  </div>
  {#if ly && got}<p class="from dim"><span>{FROM[got.kind]}{ly.synced ? '' : ', without timing'}{got.note ? `. ${got.note}` : ''}</span><button class="flat text" onclick={() => load(true)}>Look again</button></p>{/if}
</div>
<style>
  .ly { position: relative; height: 100%; min-height: 0; overflow: hidden; } .fade { mask-image: linear-gradient(transparent, #000 14%, #000 82%, transparent); }
  .wrap { height: 100%; min-height: 0; display: grid; grid-template-rows: minmax(0, 1fr) auto; } .from { display: flex; align-items: center; gap: 6px; font-size: var(--x1); padding: 4px 0 10px; } .b { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 6px; } .at { margin-left: -10px; }
  .roll { transition: transform var(--d-lyrics) var(--out); will-change: transform; }
  .roll button { display: block; width: 100%; padding: 9px 0; font-size: var(--x4); line-height: 1.25; color: var(--ink2); opacity: .62; transform-origin: 0 50%; transition: color var(--d-lyrics) var(--out), opacity var(--d-lyrics) var(--out), transform var(--d-lyrics) var(--out); } .roll button:hover { opacity: 1; }
  .big .roll button { font-size: calc(var(--x5) * 1.120); padding: 13px 0; } .roll .on { color: var(--ink); opacity: 1; transform: scale(1.030); } .roll .past { opacity: .36; }
  .plain { height: 100%; padding: 48px 0; font-size: var(--x3); line-height: 1.8; }
  .none { height: 100%; display: flex; flex-direction: column; justify-content: center; align-items: flex-start; gap: 12px; max-width: 460px; } .none .display { font-size: var(--x5); }
</style>
