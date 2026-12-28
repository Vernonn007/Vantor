<script lang="ts">
  import { untrack } from 'svelte'
  import { artUrl } from '../lib/api'
  import { design } from '../lib/design.svelte'
  import { fix } from '../lib/fix.svelte'
  import { lib } from '../lib/library.svelte'
  import { nav } from '../lib/nav.svelte'
  import { player } from '../lib/player.svelte'
  import { NOW, type NowLayout } from '../lib/theme'
  import Art from '../ui/Art.svelte'
  import Icon from '../ui/Icon.svelte'
  import Lyrics from '../ui/Lyrics.svelte'
  import Quality from '../ui/Quality.svelte'
  import Progress from '../ui/Progress.svelte'
  import Segmented from '../ui/Segmented.svelte'
  import Wheel from '../ui/Wheel.svelte'
  import Empty from './Empty.svelte'
  const t = $derived(player.track), k = $derived(design.t.now), al = $derived(t ? lib.albumOf.get(t.id) : undefined), art = $derived(al?.art && t?.art ? t.art : t?.art)
  // A new song's sleeve fades in. One that flies here from the bar, or between layouts, is simply there.
  let swap = $state(false), had = untrack(() => art)
  $effect.pre(() => { k; swap = false })
  $effect.pre(() => { if (art !== had) { had = art; swap = true } })
  let el: HTMLElement | undefined = $state(), raf = 0, tx = 0, ty = 0, x = 0, y = 0
  // Depth: the sleeve leans a few degrees towards the pointer, and rests when the pointer does.
  function lean(e: PointerEvent) { const a = design.amp('artwork'); if (!a || !el || k === 'ipod') return; tx = ((e.clientX / innerWidth) * 2 - 1) * 2.4 * a; ty = -((e.clientY / innerHeight) * 2 - 1) * 2 * a; if (!raf) raf = requestAnimationFrame(step) }
  function step() { x += (tx - x) * 0.09; y += (ty - y) * 0.09; el?.style.setProperty('--rx', y + 'deg'); el?.style.setProperty('--ry', x + 'deg'); raf = Math.abs(tx - x) + Math.abs(ty - y) > 0.01 ? requestAnimationFrame(step) : 0 }
  const up = $derived(player.s.queue[player.s.index + 1] ? lib.byId.get(player.s.queue[player.s.index + 1].id) : undefined)
</script>
<svelte:window onpointermove={lean} />
<div class="now stage {k}" class:glass={design.t.layout === 'immersive'} class:inset={design.t.layout === 'audiophile'} bind:this={el}>
  {#if !t}{#if lib.tracks.length}<div class="none"><h2 class="display">Nothing playing</h2><p class="dim">Choose a sleeve in Cover Flow, or play everything you have.</p><div><button class="key text" onclick={() => nav.go({ view: 'flow' })}>Open Cover Flow</button> <button class="key text" onclick={() => player.toggle()}>Play everything</button></div></div>{:else}<Empty />{/if}
  {:else}
    {#snippet sleeve()}<div class="sl"><div class="lean">{#key art}<div class="in" class:swap><Art id={art} size="full" under={240} lazy={false} vt="now-art" fade={false} alt="Sleeve of {t.album}" /></div>{/key}</div>
      {#if design.t.reflections && (k === 'artwork' || k === 'ipod') && art}<div class="mir"><img src={artUrl(art)} alt="" /></div>{/if}</div>{/snippet}
    {#snippet words()}{#key t.id}<div class="w"><h1 class="display">{t.title}</h1><p class="ar">{t.artist}</p><p class="dim">{t.single ? '' : t.album}{t.year ? `${t.single ? '' : ', '}${t.year}` : ''}</p><p class="ql"><Quality {t} kind="line" /></p></div>{/key}{/snippet}
    {#snippet out()}<p class="out dim"><Icon n="speaker" s={15} /><span class="cut">{player.s.output.device || 'No output device'}</span></p>{/snippet}

    {#if k === 'artwork'}
      <div class="A">{@render sleeve()}<div class="side">{@render words()}
        <div class="row"><button class="flat" class:on={t.fav} aria-pressed={t.fav} aria-label="Favourite" title="Favourite" onclick={() => lib.fav(t.id)}><Icon n={t.fav ? 'heartf' : 'heart'} /></button><button class="flat" class:on={nav.queue} aria-label="Queue" title="Queue" onclick={() => (nav.queue = !nav.queue)}><Icon n="queue" /></button><button class="flat" aria-label="Lyrics" title="Lyrics" onclick={() => (design.t.now = 'lyrics')}><Icon n="lyrics" /></button><button class="flat" aria-label="Fix details" title="Fix details" onclick={() => fix.open([t])}><Icon n="edit" /></button></div>
        <dl class="num"><dt>File</dt><dd>{t.codec}</dd><dt>Output</dt><dd>{player.s.output.device || 'None'}</dd>{#if up}<dt>Next</dt><dd>{up.title}</dd>{/if}</dl></div></div>
    {:else if k === 'ipod'}
      <div class="I"><div class="screen">{@render sleeve()}<div class="is">{@render words()}<p class="dim num">{player.s.index + 1} of {player.s.queue.length}</p>{#if design.t.layout !== 'classic'}<Progress />{/if}{@render out()}</div></div><Wheel /></div>
    {:else if k === 'minimal'}
      <div class="M">{@render sleeve()}{@render words()}{@render out()}</div>
    {:else}
      <div class="L"><div class="ls">{@render sleeve()}{@render words()}</div><Lyrics big /></div>
    {/if}
  {/if}
  <div class="pick"><Segmented label="Now Playing layout" items={NOW as Record<NowLayout, string>} value={k} pick={(v) => nav.change(() => (design.t.now = v))} /><button class="flat" class:on={nav.full} aria-label={nav.full ? 'Leave full screen' : 'Full screen'} title={nav.full ? 'Leave full screen' : 'Full screen (F11)'} onclick={() => (nav.full = !nav.full)}><Icon n="full" /></button></div>
</div>
<style>
  .now { --rx: 0deg; --ry: 0deg; position: relative; height: 100%; overflow: hidden; background: color-mix(in oklab, var(--surround), var(--tint) 16%); container-type: size; } .glass { background: linear-gradient(180deg, color-mix(in srgb, var(--surround) 25%, transparent), color-mix(in srgb, var(--surround) 72%, transparent)); } .inset { border-radius: var(--r-m); box-shadow: var(--panel-edge); }
  .pick { position: absolute; top: 14px; right: 18px; display: flex; gap: 8px; opacity: .0; transition: opacity 160ms; } .now:hover .pick, .pick:focus-within { opacity: 1; } .glass .pick, :global(.bare) .pick { top: 72px; } :global(.hide) .pick { opacity: 0 !important; }
  .sl { position: relative; perspective: 1400px; } .lean { transform: rotateX(var(--rx)) rotateY(var(--ry)); display: grid; } .in { grid-area: 1/1; } .swap { animation: art var(--d-artwork) var(--out); } @keyframes art { from { opacity: 0; transform: scale(.965); } }
  .in :global(.art) { box-shadow: 0 0 0 1px rgba(0,0,0,.25), 0 4px 10px rgba(0,0,0,.25), calc(var(--ry) / 1deg * -1px) 44px 80px -30px rgba(0,0,0,var(--shadow)); }
  .mir { position: absolute; left: 0; right: 0; top: calc(100% + 3px); height: 34%; overflow: hidden; mask-image: linear-gradient(rgba(0,0,0,.26), transparent 88%); } .mir img { width: 100%; aspect-ratio: 1; object-fit: cover; transform: scaleY(-1); display: block; }
  .w { animation: w calc(var(--d-artwork) * .8) var(--out); min-width: 0; } @keyframes w { from { opacity: 0; transform: translateY(12px); } } h1 { font-size: var(--x6); overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; padding-bottom: .08em; } .ar { font-size: var(--x4); padding: 10px 0 4px; }
  .ql { padding-top: 10px; font-size: var(--x2); } .out { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .A { height: 100%; display: grid; grid-template-columns: min(78cqh, 52cqw) minmax(200px, 420px); gap: clamp(28px, 5cqw, 84px); align-items: center; justify-content: center; padding: 0 32px 5cqh; } .side { display: grid; gap: 22px; min-width: 0; } .row { display: flex; gap: 6px; margin-left: -7px; } dl { display: grid; grid-template-columns: auto 1fr; gap: 5px 18px; margin: 0; font-size: var(--x2); } dt { color: var(--ink2); } dd { margin: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .glass .A { grid-template-columns: min(66cqh, 50cqw) minmax(200px, 440px); padding-bottom: 7cqh; }
  .I { height: 100%; display: grid; grid-template-columns: minmax(0, max(800px, calc(min(64cqh, 37cqw) + 420px))) auto; justify-content: center; align-items: center; gap: clamp(24px, 4cqw, 72px); padding: 24px 32px 7cqh; } .screen { display: grid; grid-template-columns: min(64cqh, 37cqw) minmax(0, 1fr); gap: clamp(20px, 3cqw, 36px); align-items: center; } .is { display: grid; gap: 14px; min-width: 0; } .I h1 { font-size: var(--x5); } .I .ar { font-size: var(--x3); padding-top: 6px; }
  .I .ql :global(.q) { flex-wrap: wrap; row-gap: 0; }
  .M { height: 100%; display: grid; justify-items: center; align-content: center; gap: 26px; text-align: center; padding: 24px 32px; } .M .sl { width: min(56cqh, 60cqw); } .M h1 { font-size: var(--x5); } .M .ar { font-size: var(--x3); padding: 6px 0 2px; } .M .w { max-width: 640px; } .glass .M { padding-bottom: 110px; padding-top: 70px; } .glass .M .sl { width: min(48cqh, 60cqw); }
  .L { height: 100%; display: grid; grid-template-columns: minmax(200px, 30cqw) minmax(0, 720px); gap: clamp(32px, 6cqw, 96px); justify-content: center; align-items: center; padding: 0 40px; } .ls { display: grid; gap: 22px; max-width: 58cqh; } .ls h1 { font-size: var(--x5); } .ls .ar { font-size: var(--x3); } .glass .L { padding: 60px 40px 100px; }
  .none { height: 100%; display: grid; place-content: center; justify-items: center; gap: 14px; } .none h2 { font-size: var(--x5); }
</style>
