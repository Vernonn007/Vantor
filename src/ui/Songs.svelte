<script lang="ts">
  import { time, type Track } from '../lib/api'
  import { lib } from '../lib/library.svelte'
  import { menu } from '../lib/menu.svelte'
  import { player } from '../lib/player.svelte'
  import Art from './Art.svelte'
  import Icon from './Icon.svelte'
  import Quality from './Quality.svelte'
  let { tracks, tech = false, playlist, numbers = false, plain = false }: { tracks: Track[]; tech?: boolean; playlist?: number; numbers?: boolean; plain?: boolean } = $props()
  type Col = 'title' | 'artist' | 'album' | 'duration' | 'rate' | 'bpm' | 'lufs'
  let sort = $state<{ k: Col; up: boolean } | null>(null), top = $state(0), H = $state(700)
  const RH = 40
  const rows = $derived.by(() => { if (!sort) return tracks; const { k, up } = sort, s = up ? 1 : -1; return [...tracks].sort((a, b) => { const x = a[k], y = b[k]; if (x == null) return 1; if (y == null) return -1; return s * (typeof x === 'string' ? x.localeCompare(y as string) : (x as number) - (y as number)) || (a.bits ?? 0) - (b.bits ?? 0) }) })
  const a = $derived(plain ? 0 : Math.max(0, Math.floor(top / RH) - 6)), z = $derived(plain ? rows.length : Math.ceil((top + H) / RH) + 6)
  const by = (k: Col) => (sort = sort?.k === k ? (sort.up ? { k, up: false } : null) : { k, up: true })
  const cols = $derived(([['title', 'Title'], ['artist', 'Artist'], ['album', 'Album'], ['rate', 'Quality'], ...(tech ? [['bpm', 'BPM'], ['lufs', 'LUFS']] : []), ['duration', 'Time']] as [Col, string][]).filter((c) => !(numbers && c[0] === 'album')))
</script>
<div class="t" class:tech class:numbers class:plain>
  {#if !numbers}<div class="head"><span></span>{#each cols as [k, n] (k)}<button class="dim {k}" onclick={() => by(k)} aria-label="Sort by {n}">{n}{#if sort?.k === k}<i class:up={sort.up}></i>{/if}</button>{/each}<span></span></div>{/if}
  <div class="body" class:scroll={!plain} bind:clientHeight={H} onscroll={(e) => (top = e.currentTarget.scrollTop)}>
    <div style:height="{rows.length * RH}px" class="space"><div style:transform="translateY({a * RH}px)">
      {#each rows.slice(a, z) as t, j (t.id + ':' + (a + j))}
        <div class="row" class:on={player.track?.id === t.id} role="group" aria-label={t.title} oncontextmenu={(e) => menu.open(e, [t], playlist)} ondblclick={() => player.play(rows.map((x) => x.id), a + j)}>
          <button class="lead" aria-label="Play {t.title}" onclick={() => player.play(rows.map((x) => x.id), a + j)}>
            {#if numbers}<span class="num dim">{player.track?.id === t.id ? '' : (t.no ?? a + j + 1)}</span>{:else}<Art id={t.art} size={240} fade={false} />{/if}<em><Icon n={player.track?.id === t.id && player.s.playing ? 'speaker' : 'play'} s={15} /></em></button>
          <span class="cut title">{t.title}</span><span class="cut dim artist">{t.artist}</span>
          {#if !numbers}<span class="cut dim album">{t.album}</span>{/if}
          <span class="ql"><span class="wide"><Quality {t} kind={numbers ? 'spec' : 'short'} /></span><span class="slim"><Quality {t} kind="spec" /></span></span>
          {#if tech}<span class="num dim">{t.bpm ? Math.round(t.bpm) : ''}</span><span class="num dim">{t.lufs != null ? t.lufs.toFixed(1) : ''}</span>{/if}
          <span class="num dim duration">{time(t.duration)}</span>
          <span class="act"><button class="flat" class:on={t.fav} aria-pressed={t.fav} aria-label="Favourite {t.title}" onclick={() => lib.fav(t.id)}><Icon n={t.fav ? 'heartf' : 'heart'} s={15} /></button><button class="flat" aria-label="More for {t.title}" onclick={(e) => menu.open(e, [t], playlist)}><Icon n="more" s={15} /></button></span>
        </div>
      {/each}</div></div>
  </div>
</div>
<style>
  .t { --g: 34px minmax(0, 1.5fr) minmax(0, 1.1fr) minmax(0, 1.2fr) 124px 56px 68px; display: flex; flex-direction: column; height: 100%; min-height: 0; container-type: inline-size; } .plain { height: auto; } .slim { display: none; }
  .tech { --g: 34px minmax(0, 1.5fr) minmax(0, 1fr) minmax(0, 1fr) 124px 46px 56px 56px 68px; } .numbers { --g: 34px minmax(0, 1.4fr) minmax(0, 1fr) 64px 56px 68px; }
  .head, .row { display: grid; grid-template-columns: var(--g); gap: 14px; align-items: center; padding: 0 12px 0 10px; } .head { height: 30px; box-shadow: 0 1px 0 var(--line); padding-right: 23px; } .head button { display: flex; align-items: center; gap: 6px; font-size: var(--x1); } .head button:hover { color: var(--ink); }
  .head i { border: 4px solid transparent; border-top-color: currentColor; margin-top: 4px; } .head i.up { transform: rotate(180deg) translateY(4px); }
  .body { flex: 1; min-height: 0; } .row { height: 40px; border-radius: var(--r-s); } .row:hover { background: var(--wash); } .on .title { font-weight: 600; }
  .lead { position: relative; width: 30px; height: 30px; display: grid; place-items: center; } .lead :global(.art) { width: 30px; } em { position: absolute; inset: 0; display: grid; place-items: center; opacity: 0; color: var(--ink); } .lead:has(:global(.art)) em { color: #fff; background: rgba(0,0,0,.5); border-radius: var(--r-art); } .row:hover em, .on em, .lead:focus-visible em { opacity: 1; } .row:hover .lead .num { opacity: 0; } .on em { color: var(--accent); } .on .lead:has(:global(.art)) em { color: #fff; }
  .duration { text-align: right; justify-content: flex-end; } .act { display: flex; opacity: 0; } .act .flat { min-width: 32px; } .row:hover .act, .act:focus-within, .act:has(.on) { opacity: 1; }
  @container (max-width: 720px) { .t:not(.numbers) .album { display: none; } .t:not(.numbers) :is(.row, .head) { --g: 34px minmax(0, 1.5fr) minmax(0, 1fr) 64px 56px 68px; } .t:not(.numbers) .wide { display: none; } .t:not(.numbers) .slim { display: inline; } .tech .row > .num:not(.duration) { display: none; } .tech .head > :nth-child(6), .tech .head > :nth-child(7) { display: none; } }
  @container (max-width: 560px) { .numbers .artist { display: none; } .numbers .row { --g: 34px minmax(0, 1fr) 64px 56px 68px; } }
</style>
