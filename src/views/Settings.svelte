<script lang="ts">
  import { onMount } from 'svelte'
  import { open } from '@tauri-apps/plugin-dialog'
  import { invoke, khz, plural } from '../lib/api'
  import { click } from '../lib/click.svelte'
  import { design } from '../lib/design.svelte'
  import { lib } from '../lib/library.svelte'
  import { nav } from '../lib/nav.svelte'
  import { player } from '../lib/player.svelte'
  import Segmented from '../ui/Segmented.svelte'
  import Volume from '../ui/Volume.svelte'
  import Icon from '../ui/Icon.svelte'
  let dev = $state.raw<string[]>([]), pick = $state('')
  type Usage = { app: number; web: number; parts: number; cpu: number; cores: number }
  let use = $state.raw<Usage | null>(null), cpu = $state<number | null>(null)
  const mb = (b: number) => Math.round(b / 1048576)
  /** Read every two seconds, only while this page is open and the window is showing. */
  $effect(() => {
    let last: { cpu: number; at: number } | null = null, gone = false
    const read = async () => {
      if (document.hidden) { last = null; return }
      const u = await invoke<Usage | null>('usage'), at = performance.now(); if (gone) return
      use = u; if (!u) return
      if (last) cpu = Math.max(0, (u.cpu - last.cpu) / (at - last.at) / u.cores * 100)
      last = { cpu: u.cpu, at }
    }
    void read(); const t = setInterval(read, 2000); return () => { gone = true; clearInterval(t) }
  })
  let version = $state(''), told = $state('')
  async function update() {
    const p = await open({ multiple: false, title: 'Choose a VANTOR installer', filters: [{ name: 'VANTOR installer', extensions: ['exe'] }] }); if (typeof p !== 'string') return
    try { told = `The installer for version ${await invoke<string>('update_from', { path: p })} is open. Music keeps playing until you continue there.` } catch (e) { told = String(e) }
  }
  let online = $state<'on' | 'off'>('on'), gaps = $state(0)
  $effect(() => { void lib.tracks; void invoke<number[]>('fix_counts').then((n) => (gaps = n[0])) })
  onMount(async () => { version = await invoke<string>('version'); online = (await invoke<string | null>('kv_get', { key: 'lyrics_online' })) === 'off' ? 'off' : 'on'; dev = await invoke<string[]>('devices'); pick = player.wanted.device ?? '' })
</script>
<div class="p scroll"><h1 class="display">Settings</h1>
  <section><h2>Music folders</h2><div>{#each lib.folders as f (f)}<p class="f"><span class="cut">{f}</span><button class="flat" aria-label="Stop using {f}" onclick={() => lib.setFolders(lib.folders.filter((x) => x !== f))}><Icon n="close" s={14} /></button></p>{/each}
    <div class="b"><button class="key text" onclick={() => lib.addFolder()}>Add a folder</button><button class="key text" disabled={!!lib.scan} onclick={() => lib.rescan()}>Check for changes</button></div><p class="dim">{lib.scan ? `Reading ${lib.scan.done} of ${lib.scan.total}` : `${plural(lib.tracks.length, 'track')}. VANTOR leaves your files as they are, unless you choose to save details into them.`}</p></div></section>
  <section><h2>Sound output</h2><div><select class="field w" bind:value={pick} aria-label="Output device" onchange={() => player.output({ device: pick || null })}><option value="">Windows default</option>{#each dev as d (d)}<option value={d}>{d}</option>{/each}</select><Segmented label="Output mode" items={{ shared: 'Shared', exclusive: 'Exclusive' }} value={player.wanted.exclusive ? 'exclusive' : 'shared'} pick={(v) => player.output({ exclusive: v === 'exclusive' })} />
    <p class="dim">{player.wanted.exclusive ? 'Music goes straight to the device at the rate of each file. Other apps are silent while VANTOR plays, and get the device back a few seconds after you pause.' : 'Windows mixes VANTOR with your other apps and converts every file to one rate.'}</p>
    {#if player.s.note}<p role="status">{player.s.note}</p>{/if}
    <p class="dim">{player.s.output.device ? `${player.s.exclusive && !player.s.output.exclusive && !player.s.note ? 'Ready to use' : 'Now using'} ${player.s.output.device}${player.s.output.rate ? ` at ${khz(player.s.output.rate)}` : ''}.` : 'No device in use.'}{player.s.output.bluetooth ? ' It is a Bluetooth device, which compresses the sound again on its way over.' : ''}</p></div></section>
  <section><h2>After the last song</h2><div><Segmented label="After the last song" items={{ on: 'Keep playing', off: 'Stop' }} value={player.carry ? 'on' : 'off'} pick={(v) => player.setCarry(v === 'on')} />
    <p class="dim">{player.carry ? 'The next album in Cover Flow follows, by artist or by album as you have it sorted. With shuffle on, random songs from your library follow. Repeat comes first when it is on.' : 'Music stops at the end of the queue.'}</p></div></section>
  <section><h2>Click sound</h2><div><Segmented label="Click sound" items={{ on: 'On', off: 'Off' }} value={click.on ? 'on' : 'off'} pick={(v) => click.set({ on: v === 'on' })} />
    {#if click.on}<div class="ck"><Volume w={220} label="Click loudness" value={click.level} set={(level) => click.set({ level })} /><span class="num dim">{Math.round(click.level * 100)}%</span></div>{/if}
    <p class="dim">{click.on ? `A small click for each sleeve in Cover Flow and each step of the click wheel and volume knob. It is separate from the music and its volume. In exclusive mode it stays silent while music plays.${player.s.output.bluetooth ? ' You are using a Bluetooth device, which plays every sound a moment late. Wired headphones or speakers do not.' : ''}` : 'Cover Flow and the click wheel move without a sound.'}</p></div></section>
  <section><h2>Lyrics</h2><div><Segmented label="Lyrics" items={{ on: 'Find online', off: 'Only from my files' }} value={online} pick={(v) => { online = v; void invoke('kv_set', { key: 'lyrics_online', value: v }) }} />
    <p class="dim">{online === 'on' ? 'When you open Lyrics, the title, artist, album and length of that song are sent to LRCLIB, a free lyrics library. What comes back is kept for next time.' : 'Nothing is sent. You can still look up a single song from the Lyrics screen.'}</p></div></section>
  <section><h2>Track details</h2><div><p>{gaps ? `${plural(gaps, 'track')} ${gaps === 1 ? 'has' : 'have'} no cover, album, year, genre or track number` : 'No track is missing anything'}</p><button class="key text" onclick={() => nav.go({ view: 'fixall' })}>Fix all</button>
    <p class="dim">Looks songs up in Apple's public music catalogue by title and artist, then lets you choose what to fix. To correct one song or album, right-click it and choose Fix details.</p></div></section>
  <section><h2>Measurements</h2><div><p>{lib.measured} of {plural(lib.tracks.length, 'track')} measured</p><p class="dim">Tempo, loudness and energy are worked out on this computer. Mood Radio uses them.</p></div></section>
  <section><h2>Appearance</h2><div><div class="b"><button class="key text" onclick={() => (nav.studio = true)}>Open Design Studio</button><button class="key text" onclick={() => nav.go({ view: 'compare' })}>Compare the four designs</button></div><p class="dim">{design.reduced ? 'Windows is set to show fewer animations, so VANTOR keeps still.' : 'Motion follows the Windows setting for animations.'}</p></div></section>
  {#if use}<section><h2>Memory and processor</h2><div><p class="num">{mb(use.app) + mb(use.web)} MB of memory{cpu === null ? '' : `, ${cpu.toFixed(1)}% of the processor`}</p>
    <p class="dim num">VANTOR itself takes {mb(use.app)} MB. The {plural(use.parts, 'Microsoft Edge part')} that draw its window take {mb(use.web)} MB. Task Manager on Windows 10 often lists those separately, as Microsoft Edge WebView2.</p></div></section>{/if}
  <section><h2>Version</h2><div><p>VANTOR {version}</p><button class="key text" onclick={update}>Update from a file</button>
    <p class="dim" role="status">{told || 'Choose a newer VANTOR Setup file, or open that file yourself. It replaces the program and keeps your library, playlists and settings.'}</p></div></section>
  <section><h2>Keyboard</h2><dl><dt>Space</dt><dd>Play or pause</dd><dt>Ctrl + arrows</dt><dd>Previous or next track</dd><dt>Ctrl + F</dt><dd>Search</dd><dt>F11</dt><dd>Full-screen player</dd><dt>Media keys</dt><dd>Play, pause, previous, next</dd><dt>Any letter in Cover Flow</dt><dd>Jump to that artist</dd></dl></section>
</div>
<style>.p { height: 100%; padding: 24px 40px 48px; } h1 { font-size: var(--x5); padding-bottom: 20px; } section { display: grid; grid-template-columns: 180px minmax(0, 560px); gap: 32px; padding: 20px 0; } h2 { font-weight: 500; font-size: var(--x3); } section > div { display: grid; gap: 12px; justify-items: start; } .f { display: flex; align-items: center; gap: 8px; max-width: 100%; } .b { display: flex; gap: 10px; flex-wrap: wrap; } .ck { display: flex; align-items: center; gap: 14px; } .w { width: 340px; max-width: 100%; } dl { display: grid; grid-template-columns: auto 1fr; gap: 6px 28px; margin: 0; } dt { color: var(--ink2); } dd { margin: 0; }</style>
