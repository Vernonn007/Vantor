<script lang="ts">
  import { bestOf, type Album } from '../lib/api'
  import { menu } from '../lib/menu.svelte'
  import { nav } from '../lib/nav.svelte'
  import { player } from '../lib/player.svelte'
  import Art from './Art.svelte'
  import Icon from './Icon.svelte'
  import Quality from './Quality.svelte'
  let { a }: { a: Album } = $props()
</script>
<div class="tile" role="group" aria-label="{a.title} by {a.artist}" oncontextmenu={(e) => menu.open(e, a.tracks)}>
  <div class="s"><button class="open" aria-label="Open {a.title}" onclick={() => { nav.hero = a.key; requestAnimationFrame(() => nav.go({ view: 'library', tab: 'albums', album: a.key })) }}><Art id={a.art} vt={nav.hero === a.key ? 'sleeve' : ''} /></button>
    <button class="key pl" aria-label="Play {a.title}" onclick={() => player.play(a.tracks.map((t) => t.id))}><Icon n="play" s={16} /></button></div>
  <div class="cut ti">{a.title}</div><div class="cut dim">{a.artist}</div><div class="cut"><Quality t={bestOf(a.tracks)} /></div>
</div>
<style>
  .tile { min-width: 0; } .s { position: relative; margin-bottom: 10px; transition: transform calc(var(--d-button) * 1.500) var(--out); } .open { display: block; width: 100%; } .s :global(.art) { box-shadow: 0 0 0 1px rgba(0,0,0,.16), 0 8px 18px -10px rgba(0,0,0,var(--shadow)); } .tile:hover .s { transform: scale(var(--hover)); }
  .pl { position: absolute; right: 10px; bottom: 10px; width: 38px; height: 38px; border-radius: 50%; opacity: 0; } .tile:hover .pl, .pl:focus-visible { opacity: 1; } .ti { font-weight: 500; }
</style>
