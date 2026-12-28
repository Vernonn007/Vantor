<script lang="ts">
  import { onMount } from 'svelte'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { click } from './lib/click.svelte'
  import { design } from './lib/design.svelte'
  import { lib } from './lib/library.svelte'
  import { nav } from './lib/nav.svelte'
  import { player } from './lib/player.svelte'
  import { textures } from './lib/textures'
  import { fix } from './lib/fix.svelte'
  import FixDetails from './ui/FixDetails.svelte'
  import { artUrl, invoke, plural, span } from './lib/api'
  import Nav from './shell/Nav.svelte'
  import Tools from './shell/Tools.svelte'
  import Player from './shell/Player.svelte'
  import WindowButtons from './shell/WindowButtons.svelte'
  import Menu from './ui/Menu.svelte'
  import Queue from './ui/Queue.svelte'
  import Icon from './ui/Icon.svelte'
  import Spectrum from './ui/Spectrum.svelte'
  import Library from './views/Library.svelte'
  import Flow from './views/Flow.svelte'
  import Now from './views/Now.svelte'
  import Studio from './views/Studio.svelte'
  import Discover from './views/Discover.svelte'
  import Search from './views/Search.svelte'
  import Settings from './views/Settings.svelte'
  import Compare from './views/Compare.svelte'
  import FixAll from './views/FixAll.svelte'
  import DesignStudio from './views/DesignStudio.svelte'
  const win = getCurrentWindow()
  const VIEWS = { fixall: FixAll, library: Library, flow: Flow, now: Now, studio: Studio, discover: Discover, search: Search, settings: Settings, compare: Compare }
  const View = $derived(VIEWS[nav.at.view]), L = $derived(design.t.layout)
  let ready = $state(false), idle = $state(false), problem = $state('')
  const compare = $derived(nav.at.view === 'compare'), bare = $derived(nav.at.view === 'now' && (nav.full || L === 'immersive'))
  const hide = $derived(bare && idle && player.s.playing && !nav.studio && !nav.queue)
  const tint = $derived.by(() => { const a = player.track?.art; return design.t.tint && a ? lib.arts.get(a)?.colors[0] : null })

  onMount(() => {
    textures(); lib.listen()
    ;(async () => {
      try { await design.load(); await lib.load(); if ((await invoke('kv_get', { key: 'shelf' })) === 'album') lib.shelf = 'album'; await click.init(); await player.init() } catch (e) { problem = String(e) }
      ready = true
      requestAnimationFrame(() => requestAnimationFrame(() => win.show()))
      void lib.rescan()
    })()
    let t: any; const wake = () => { if (idle) idle = false; clearTimeout(t); t = setTimeout(() => (idle = true), 2800) }
    // A press inside a page that is still arriving ends the transition, and the click goes to what is under the pointer.
    const HOT = 'button,a,input,select,[role=button]'; let late = false
    addEventListener('pointerdown', () => (late = nav.settle()), true)
    addEventListener('click', (e) => { if (!late || !e.isTrusted) return; late = false; if (!(e.target as Element).closest(HOT)) (document.elementFromPoint(e.clientX, e.clientY)?.closest(HOT) as HTMLElement | null)?.click() }, true)
    // Once browsing stops, the covers it passed are let go. Quiet listening never triggers this again.
    let c: any; const busy = () => { clearTimeout(c); c = setTimeout(() => { if (!document.hidden) void invoke('tidy') }, 7000) }
    for (const n of ['pointerdown', 'keydown', 'wheel']) addEventListener(n, busy, { passive: true }); busy()
    addEventListener('pointermove', wake); addEventListener('keydown', wake); wake()
  })
  $effect(() => { void win.setFullscreen(nav.full) })
  function key(e: KeyboardEvent) {
    const el = e.target as HTMLElement
    if (e.ctrlKey && e.key === 'f') { e.preventDefault(); document.getElementById('find')?.focus(); return }
    if (e.key === 'F11') { e.preventDefault(); nav.full = !nav.full; if (nav.full) nav.go({ view: 'now' }); return }
    if (el.closest('input,select,textarea')) return
    if (e.key === ' ' && !el.closest('button')) { e.preventDefault(); player.toggle() }
    else if (e.ctrlKey && e.key === 'ArrowRight') player.next(); else if (e.ctrlKey && e.key === 'ArrowLeft') player.prev()
    else if (e.key === 'Escape' && !e.defaultPrevented) { if (nav.full) nav.full = false; else if (nav.queue) nav.queue = false }
    else if ((e.altKey && e.key === 'ArrowLeft') || e.key === 'Backspace') nav.back()
  }
</script>
<svelte:window onkeydown={key} onmouseup={(e) => e.button === 3 && nav.back()} oncontextmenu={(e) => { if (!(e.target as HTMLElement).closest('input')) e.preventDefault() }} />
{#if problem}<div class="fatal"><h1 class="display">VANTOR could not open its library</h1><p>{problem}</p></div>
{:else if ready}
    <div class="app {L}" class:compare class:full={nav.full} class:bare class:hide style:--tint={tint ?? 'var(--surround)'}>
      {#if L === 'immersive' && !compare && player.track?.art}{#key player.track.art}<div class="wall"><img src={artUrl(player.track.art, 240)} alt="" /></div>{/key}{/if}
      <header class="bar" data-tauri-drag-region>
        {#if compare}<span class="mark" data-tauri-drag-region>VANTOR</span><span class="grow" data-tauri-drag-region></span>
        {:else if L === 'classic'}<Player kind="lcd" /><Tools />
        {:else}
          <span class="mark" data-tauri-drag-region>VANTOR</span>
          {#if L === 'minimal' || L === 'immersive'}<Nav kind="top" />{:else}<span class="grow" data-tauri-drag-region></span>{/if}
          <Tools />
        {/if}
        <WindowButtons />
      </header>
      <div class="mid">
        {#if !compare && !bare}{#if L === 'classic' || L === 'studio'}<aside class="side"><Nav kind="side" /></aside>{:else if L === 'audiophile'}<aside class="rail"><Nav kind="rail" /></aside>{/if}{/if}
        <main style:view-transition-name="page"><View /></main>
        {#if nav.queue && !compare}<aside class="drawer panel"><Queue /></aside>{/if}
        {#if nav.studio && !compare}<aside class="drawer wide panel"><DesignStudio /></aside>{/if}
      </div>
      {#if !compare}
        {#if L === 'studio'}<div class="strip panel"><Spectrum kind={design.t.meter === 'needle' ? 'bars' : design.t.meter} /></div>{/if}
        {#if L !== 'classic'}<footer><Player kind={L === 'audiophile' ? 'faceplate' : L === 'immersive' ? 'plinth' : 'slim'} /></footer>
        {:else}<div class="status dim">{plural(lib.albums.length, 'album')}, {plural(lib.tracks.length, 'song')}, {span(lib.total)}</div>{/if}
      {/if}
      {#if player.s.error || lib.error}<div class="toast panel" role="alert"><span>{player.s.error || lib.error}</span><button class="flat" aria-label="Dismiss" onclick={() => { lib.error = ''; player.s = { ...player.s, error: null } }}><Icon n="close" s={14} /></button></div>{/if}
    </div>
  <Menu />
  {#if fix.at}<FixDetails tracks={fix.at} />{/if}
{/if}
<style>
  .app { position: relative; height: 100%; display: flex; flex-direction: column; background: var(--body); transition: --tint calc(var(--d-artwork) * 1.400) var(--std); overflow: hidden; isolation: isolate; }
  .bar { position: relative; z-index: 3; display: flex; align-items: center; gap: 16px; height: 60px; padding: 0 0 0 24px; flex: none; } .grow { flex: 1; align-self: stretch; }
  .mark { font-family: var(--f-display); font-weight: var(--w-display); font-size: var(--x4); letter-spacing: .02em; }
  .minimal .bar, .immersive .bar { display: grid; grid-template-columns: 1fr auto 1fr auto; } .minimal .bar :global(.tools), .immersive .bar :global(.tools) { justify-self: end; } .compare .bar { display: flex; }
  .classic .bar { height: 88px; padding-left: 20px; } .bar :global(.wb) { height: 32px; }
  .mid { position: relative; flex: 1; min-height: 0; display: flex; } main { position: relative; flex: 1; min-width: 0; min-height: 0; }
  .side { width: 208px; flex: none; } .rail { width: 92px; flex: none; }
  .drawer { width: 340px; flex: none; min-height: 0; z-index: 2; box-shadow: var(--panel-edge); animation: dr var(--d-nav) var(--out); } .wide { width: 384px; } @keyframes dr { from { transform: translateX(60px); opacity: 0; } }
  footer { position: relative; z-index: 2; flex: none; transition: transform var(--d-nav) var(--out), opacity var(--d-nav) var(--std); } .status { height: 28px; display: grid; place-items: center; font-size: var(--x1); flex: none; } .strip { height: 104px; flex: none; margin: 0 24px; padding: 10px 14px 0; border-radius: var(--r-m); box-shadow: var(--panel-edge); }
  /* Obsidian is one slab: the title bar runs into the stage without a seam. */
  .minimal main :global(.flow), .minimal main :global(.now) { background: linear-gradient(180deg, var(--bg), color-mix(in oklab, var(--surround), var(--tint) 16%) 180px); }
  .minimal footer { background: var(--plinth); box-shadow: inset 0 1px 0 rgba(255,255,255,.075), 0 -1px 0 rgba(0,0,0,.7); }
  /* Aluminium and ivory shells set the artwork stage into the body, like glass into a faceplate. */
  .audiophile main { margin: 0 18px 0 0; }
  /* In full screen its metal stays behind the controls: their dark engraving cannot be read on the stage. */
  .audiophile.bare main { margin: 0; } .audiophile.bare .bar, .audiophile.bare footer { background: var(--body); }
  .wall { position: absolute; inset: -12%; z-index: -1; animation: wall calc(var(--d-artwork) * 1.600) var(--std); } .wall img { width: 100%; height: 100%; object-fit: cover; filter: blur(70px) saturate(1.150); opacity: .5; } .wall::after { content: ''; position: absolute; inset: 0; background: linear-gradient(180deg, color-mix(in srgb, var(--bg) 70%, transparent), color-mix(in srgb, var(--bg) 90%, transparent)); } @keyframes wall { from { opacity: 0; } }
  .bare .mid { position: absolute; inset: 0; z-index: 1; } .bare .bar, .bare footer { position: absolute; left: 0; right: 0; transition: transform var(--d-nav) var(--out), opacity var(--d-nav) var(--std); } .bare .bar { top: 0; } .bare footer { bottom: 0; } .bare .strip { display: none; } .bare .drawer { margin: 60px 0 101px; }
  .hide { cursor: none; } .hide .bar { transform: translateY(-20px); opacity: 0; } .hide footer { transform: translateY(100%); opacity: 0; }
  .toast { position: absolute; z-index: 20; left: 50%; bottom: 160px; transform: translateX(-50%); display: flex; align-items: center; gap: 12px; padding: 8px 8px 8px 18px; border-radius: var(--r-m); box-shadow: var(--panel-edge), 0 12px 40px rgba(0,0,0,.4); max-width: 80%; }
  .fatal { height: 100%; display: grid; place-content: center; gap: 10px; color: #eee; } .fatal h1 { font-size: 24px; }
  @media (max-width: 1080px) { .minimal .bar, .immersive .bar { gap: 8px; } .bar :global(.find) { width: 104px; } .minimal .bar :global(.top button), .immersive .bar :global(.top button) { padding: 0 9px; } .minimal .bar :global(.top .ind::after), .immersive .bar :global(.top .ind::after) { left: 9px; right: 9px; }
    /* The classic toolbar has no room beside the window buttons, so its tools drop below them. */
    .classic .bar { padding: 0 12px 0 16px; gap: 6px; } .classic .bar :global(.wb) { position: absolute; top: 0; right: 0; } .classic .bar :global(.tools), .classic .bar :global(.lcdbar .r) { margin-top: 28px; } .side { width: 180px; } }
</style>
