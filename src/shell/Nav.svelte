<script lang="ts">
  import { untrack } from 'svelte'
  import { lib } from '../lib/library.svelte'
  import { nav, type View } from '../lib/nav.svelte'
  import { player } from '../lib/player.svelte'
  import Icon from '../ui/Icon.svelte'
  let { kind }: { kind: 'top' | 'side' | 'rail' } = $props()
  const V: [View, string, string][] = [['library', 'Library', 'library'], ['flow', 'Cover Flow', 'flow'], ['now', 'Now Playing', 'now'], ['studio', 'Studio', 'studio'], ['discover', 'Discover', 'discover']]
  let box: HTMLElement, r = $state({ x: 0, y: 0, w: 0, h: 0 }), W = $state(0), H = $state(0)
  $effect(() => { nav.at.view; nav.at.playlist; W; H; kind; lib.playlists; const b = box.querySelector<HTMLElement>('[aria-current=page]'); r = b ? { x: b.offsetLeft, y: b.offsetTop, w: b.offsetWidth, h: b.offsetHeight } : { ...untrack(() => r), w: 0 } })
</script>
<nav class={kind} bind:this={box} bind:clientWidth={W} bind:clientHeight={H} aria-label="Main">
  <i class="ind" style:transform="translate({r.x}px,{r.y}px)" style:width="{r.w}px" style:height="{r.h}px" style:opacity={r.w ? 1 : 0}></i>
  {#each V as [v, n, ic] (v)}
    <button aria-current={nav.at.view === v && !nav.at.playlist ? 'page' : undefined} title={kind === 'rail' ? n : undefined} onclick={() => nav.go({ view: v })}>{#if kind !== 'top'}<Icon n={ic} s={kind === 'rail' ? 21 : 16} />{/if}<span>{n}</span></button>
  {/each}
  {#if kind === 'side'}
    <h2 class="dim">Playlists</h2>
    {#each lib.playlists as p (p.id)}<button aria-current={nav.at.playlist === p.id ? 'page' : undefined} onclick={() => nav.go({ view: 'library', tab: 'playlists', playlist: p.id })}><Icon n="list" s={16} /><span class="cut">{p.name}</span></button>{/each}
    <button class="dim" onclick={async () => { await lib.playlist('create', { name: 'New playlist' }); const p = lib.playlists.reduce((a, b) => (a.id > b.id ? a : b)); nav.go({ view: 'library', tab: 'playlists', playlist: p.id }) }}><Icon n="plus" s={16} /><span>New playlist</span></button>
  {/if}
</nav>
<style>
  nav { position: relative; display: flex; } button { position: relative; display: flex; align-items: center; color: var(--ink2); transition: color 120ms; min-width: 0; } button:hover, [aria-current] { color: var(--ink); }
  .ind { position: absolute; left: 0; top: 0; transition: transform calc(var(--d-nav) * .75) var(--out), width calc(var(--d-nav) * .75) var(--out), opacity 150ms; pointer-events: none; }
  .top { gap: 4px; } .top button { height: 40px; padding: 0 15px; font-size: var(--x3); white-space: nowrap; } .top .ind::after { content: ''; position: absolute; left: 15px; right: 15px; bottom: 2px; height: 1.500px; background: var(--accent); }
  .side { flex-direction: column; padding: 8px; gap: 1px; overflow-y: auto; height: 100%; } .side button { height: 30px; padding: 0 10px; gap: 10px; flex: none; } .side .ind { border-radius: var(--r-s); background: var(--accent); } .side [aria-current] { color: var(--bg); } .side h2 { padding: 20px 10px 6px; font-size: var(--x1); }
  .rail { flex-direction: column; gap: 6px; padding: 8px; } .rail button { flex-direction: column; justify-content: center; gap: 5px; width: 76px; height: 62px; font-size: 11.500px; } .rail .ind { border-radius: var(--r-m); background: var(--control-t); box-shadow: var(--control-edge); } .rail [aria-current] { color: var(--c-ink); }
</style>
