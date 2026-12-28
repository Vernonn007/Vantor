<script lang="ts">
  import { onMount, untrack } from 'svelte'
  import { bestOf, time, type Album } from '../lib/api'
  import { click } from '../lib/click.svelte'
  import { design } from '../lib/design.svelte'
  import { player } from '../lib/player.svelte'
  import { menu } from '../lib/menu.svelte'
  import { initial, sortName, type Shelf } from '../lib/library.svelte'
  import Art from './Art.svelte'
  import Icon from './Icon.svelte'
  import Quality from './Quality.svelte'
  import Segmented from './Segmented.svelte'
  let { albums, start = 0, change, compact = false, by = 'artist', order }: { albums: Album[]; start?: number; change?: (a: Album, i: number) => void; compact?: boolean; by?: Shelf; order?: (by: Shelf) => void } = $props()
  const word = (a: Album) => (by === 'album' ? a.title : a.artist)

  const SPAN = 11
  let W = $state(900), H = $state(600), mid = $state(0), shown = $state(0), flipped = $state(false), moving = $state(false)
  let front: string | undefined, p = 0, v = 0, target: number | null = 0, held = false, raf = 0, last = 0, sway = 0
  let stage: HTMLElement
  const nodes = new Map<number, HTMLElement>()
  const n = $derived(albums.length)
  const size = $derived(Math.round(Math.min(H * (compact ? 0.66 : 0.63), W * 0.4, 560)))
  const from = $derived(Math.max(0, mid - SPAN)), list = $derived(albums.slice(from, mid + SPAN + 1))
  const cur = $derived(albums[shown])
  const far = $derived(size * (devicePixelRatio || 1) > 480 ? 600 : 400)
  const FEEL = { subtle: [240, 46, 0.5], natural: [150, 60, 0.62], expressive: [105, 68, 0.7], cinematic: [64, 72, 0.78] } as const
  const feel = $derived(design.reduced ? ([4000, 40, 0.5] as const) : FEEL[design.level('flow')])

  const clamp = (x: number) => Math.min(n - 1, Math.max(0, x))
  const ease = (t: number) => t * t * (3 - 2 * t)
  function place(i: number, el: HTMLElement) {
    const d = i - p, a = Math.abs(d), s = Math.sign(d), t = ease(Math.min(a, 1))
    const x = s * (t * size * 0.66 + Math.max(a - 1, 0) * size * 0.235), z = -t * size * feel[2]
    el.style.transform = `translate3d(${x}px,0,${z}px) rotateY(${-s * t * feel[1]}deg)`
    el.style.setProperty('--shade', String(Math.min(0.62, t * 0.26 + Math.max(a - 1, 0) * 0.045)))
    el.style.visibility = Math.abs(x) - size > W * 0.9 ? 'hidden' : 'visible'
  }
  const reg = (el: HTMLElement, i: number) => { nodes.set(i, el); place(i, el); return { update(j: number) { nodes.delete(i); i = j; nodes.set(j, el); place(j, el) }, destroy() { if (nodes.get(i) === el) nodes.delete(i) } } }

  function paint() {
    const m = Math.round(clamp(p))
    if (m !== mid) mid = m
    if (m !== shown) { if (paid) paid--; else click.tick(); shown = m; flipped = false; front = albums[m]?.key; change?.(albums[m], m) }
    for (const [i, el] of nodes) place(i, el)
  }
  function frame(t: number) {
    const dt = Math.min(0.032, (t - last) / 1000 || 0.016); last = t
    if (!held) {
      if (target != null) {
        // Critically damped spring: quick to answer, never bounces.
        const k = feel[0], a = k * (target - p) - 2 * Math.sqrt(k) * v
        v += a * dt; p += v * dt
        if (Math.abs(target - p) < 0.0008 && Math.abs(v) < 0.004) { p = target; v = 0; paint(); raf = 0; moving = false; paid = 0; return }
      } else {
        v *= Math.exp(-dt * 2.6); p += v * dt
        if (p < 0 || p > n - 1 || Math.abs(v) < 2.2) target = clamp(Math.round(p + v * 0.16))
      }
    }
    paint(); raf = requestAnimationFrame(frame)
  }
  const wake = () => { if (!raf) { last = performance.now(); raf = requestAnimationFrame(frame) } moving = true }
  /** Sleeves that already clicked when you pressed, so they stay quiet as they pass. A scroll counts no more than two: after a fast one
      the shelf glides on for a while, and the sleeves still going by are heard. */
  let paid = 0
  export function to(i: number, jump = false, most = 8) { const was = target ?? Math.round(p); target = clamp(i); if (target !== was) { click.tick(); paid = target === shown ? 0 : Math.min(most, paid + 1) } if (jump || design.reduced) { p = target; v = 0; paint() } else if (Math.abs(target - p) > 14) p = target - Math.sign(target - p) * 14; wake() }

  let wheel = 0
  function onwheel(e: WheelEvent) {
    e.preventDefault()
    const d = (Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY)
    if (Math.abs(d) >= 80) to((target ?? Math.round(p)) + Math.sign(d) * Math.max(1, Math.round(Math.abs(d) / 110)), false, 2)
    else { target = null; paid = 0; v += d * 0.045; clearTimeout(wheel); wheel = window.setTimeout(() => { if (target == null && Math.abs(v) < 6) target = clamp(Math.round(p + v * 0.1)) }, 90); wake() }
  }
  let sx = 0, sp = 0, lx = 0, lt = 0, travelled = 0
  /** Turns a sleeve over at once, even while the shelf is still gliding to it. */
  function open(i: number) { target = i; if (Math.abs(p - i) > 0.4) p = i + Math.sign(p - i) * 0.4; paint(); flipped = true; if (p !== i) wake() }
  // With a sleeve open, a press outside it only closes it. The next one moves the shelf.
  function down(e: PointerEvent) { if (e.button) return; if (flipped) { if (!(e.target as HTMLElement).closest('.rear')) flipped = false; return } sx = lx = e.clientX; sp = p; lt = e.timeStamp; travelled = paid = 0; held = true; v = 0; stage.setPointerCapture(e.pointerId) }
  function move(e: PointerEvent) {
    click.ready()
    if (!held) return
    travelled = Math.max(travelled, Math.abs(e.clientX - sx))
    if (travelled < 4) return
    const u = size * 0.42; let q = sp - (e.clientX - sx) / u
    if (q < 0) q *= 0.35; else if (q > n - 1) q = n - 1 + (q - n + 1) * 0.35
    const dt = Math.max(1, e.timeStamp - lt) / 1000; v = v * 0.6 + (-(e.clientX - lx) / u / dt) * 0.4; lx = e.clientX; lt = e.timeStamp
    p = q; target = null; wake()
  }
  function up(e: PointerEvent) {
    if (!held) return
    held = false
    if (travelled < 5) { const hit = document.elementsFromPoint(e.clientX, e.clientY).map((x) => (x as HTMLElement).closest<HTMLElement>('[data-i]')).find(Boolean); const i = hit ? +hit.dataset.i! : -1; if (i >= 0 && (i === shown || i === target)) open(i); else if (i >= 0) to(i); else if (p !== target) wake(); return }
    if (e.timeStamp - lt > 80) v = 0
    if (design.reduced || Math.abs(v) < 2.2) target = clamp(Math.round(p + v * 0.16))
    wake()
  }
  let typed = '', tt = 0
  function key(e: KeyboardEvent) {
    if ((e.target as HTMLElement).closest('input,select,[role=slider]') || e.ctrlKey || e.altKey) return
    const t = target ?? Math.round(p)
    const go: Record<string, () => void> = { ArrowRight: () => to(t + 1), ArrowLeft: () => to(t - 1), PageDown: () => to(t + 8), PageUp: () => to(t - 8), Home: () => to(0), End: () => to(n - 1), Enter: () => (flipped = !flipped), Escape: () => (flipped = false) }
    if (go[e.key]) { if (e.key === 'Enter' && (e.target as HTMLElement).tagName === 'BUTTON') return; e.preventDefault(); go[e.key]() }
    else if (/^[\p{L}\p{N}]$/u.test(e.key)) { typed += e.key.toLowerCase(); clearTimeout(tt); tt = window.setTimeout(() => (typed = ''), 800); const i = albums.findIndex((a) => sortName(word(a)).startsWith(typed)); if (i >= 0) to(i) }
  }
  onMount(() => { click.ready(); p = target = clamp(start); mid = shown = p; front = albums[p]?.key; paint(); return () => cancelAnimationFrame(raf) })
  // A new order moves the shelf around the sleeve you are looking at.
  $effect.pre(() => { albums; untrack(() => { const i = albums.findIndex((a) => a.key === front); if (i < 0 || i === shown) return; cancelAnimationFrame(raf); raf = 0; moving = false; v = 0; p = target = mid = shown = i }) })
  $effect(() => { size; W; feel; list; untrack(paint) })

  const letters = $derived.by(() => { const o: { l: string; i: number }[] = []; albums.forEach((a, i) => { const l = initial(word(a)); if (!o.some((x) => x.l === l)) o.push({ l, i }) }); return o })
  const letter = $derived(cur && initial(word(cur)))
  const playing = $derived(player.track?.id)
</script>
<svelte:window onkeydown={key} />
{#snippet sheet(a: Album)}
  <div class="sheet panel">
    <header><div class="cut"><strong class="cut">{a.title}</strong><span class="dim cut">{a.artist}{a.year ? `, ${a.year}` : ''}</span></div>
      <button class="flat" aria-label="Turn back" onclick={() => (flipped = false)}><Icon n="close" s={16} /></button></header>
    <ol class="scroll" onwheel={(e) => e.stopPropagation()}>
      {#each a.tracks as t, q (t.id)}<li><button class:on={t.id === playing} onclick={() => player.play(a.tracks.map((x) => x.id), q)}><span class="num dim">{t.no ?? q + 1}</span><span class="cut">{t.title}</span><span class="num dim">{time(t.duration)}</span></button></li>{/each}
    </ol>
  </div>
{/snippet}
<div class="flow stage" class:compact>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions a11y_no_noninteractive_tabindex -->
  <div class="view" bind:this={stage} bind:clientWidth={W} bind:clientHeight={H} style:--z="{size}px" {onwheel} onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up} role="application" aria-label="Cover Flow. Arrow keys move, Enter turns the sleeve over." tabindex="0">
    <div class="world">
      {#each list as a, j (a.key)}
        {@const i = from + j}
        <div class="item" data-i={i} use:reg={i} oncontextmenu={(e) => menu.open(e, a.tracks)} role="presentation">
          <!-- The reflection is a second sleeve hanging from the floor line. It sits inside the same turn, so it goes round with the first. -->
          <div class="turn" class:flipped={flipped && i === shown}>
            <div class="front" class:floor={design.t.reflections}><Art id={a.art} size={i === shown && !moving ? 'full' : far} lazy={false} fade={false} /><b></b></div>
            {#if design.t.reflections}<div class="mirror"><div class="down"><Art id={a.art} size={far} lazy={false} fade={false} /></div><b></b><i></i></div>{/if}
            {#if i === shown && (!moving || flipped)}
              <div class="rear" class:floor={design.t.reflections} inert={!flipped}>{@render sheet(a)}</div>
              {#if design.t.reflections}<div class="mirror behind" inert aria-hidden="true"><div class="down"><div class="sheet panel"></div></div><i></i></div>{/if}
            {/if}
          </div>
        </div>
      {/each}
    </div>
  </div>
  {#if cur}
    <div class="cap" role="presentation" onclick={(e) => { if (!(e.target as HTMLElement).closest('button')) flipped = false }}>
      {#key shown}<div class="who"><h2 class="display cut">{cur.title}</h2><p class="dim cut">{cur.artist}{cur.year ? `, ${cur.year}` : ''}</p><p class="cq"><Quality t={bestOf(cur.tracks)} kind="line" /></p></div>{/key}
      {#if order}<div class="order"><Segmented label="Order of the sleeves" items={{ artist: 'By artist', album: 'By album' }} value={by} pick={order} /></div>{/if}
      {#if !compact}
        <div class="az" role="group" aria-label={by === 'album' ? 'Jump to album' : 'Jump to artist'}>{#each letters as x (x.l)}<button class:on={x.l === letter} onclick={() => to(x.i)}>{x.l}</button>{/each}</div>
      {/if}
    </div>
  {/if}
</div>
<style>
  .flow { container-type: inline-size; position: relative; display: flex; flex-direction: column; height: 100%; --floor: color-mix(in oklab, var(--surround), var(--tint) 17%); background: var(--floor); overflow: hidden; transition: --tint calc(var(--d-artwork) * 1.400) var(--std); }
  .view { position: relative; flex: 1; min-height: 0; perspective: calc(var(--z) * 2.300); perspective-origin: 50% 42%; touch-action: none; outline: none; }
  .world { position: absolute; left: 50%; top: 10%; width: 0; height: 0; transform-style: preserve-3d; } .compact .world { top: 7%; }
  .item { position: absolute; left: calc(var(--z) / -2); top: 0; width: var(--z); height: var(--z); will-change: transform; transform-style: preserve-3d; --shade: 0; }
  .turn { position: absolute; inset: 0; transform-origin: 50% 100%; transform-style: preserve-3d; transition: transform min(calc(var(--d-album) * 1.100), 600ms) cubic-bezier(.3, .5, .15, 1); } .turn.flipped { transform: rotateY(180deg) scale(1.040); }
  .front, .rear, .mirror { position: absolute; inset: 0; backface-visibility: hidden; } .front :global(.art) { height: 100%; box-shadow: 0 18px 40px -12px rgba(0,0,0,var(--shadow)); }
  /* A sleeve on a polished floor throws no shadow downwards; a dark band there would hide the brightest part of the reflection. */
  .floor { clip-path: inset(-60px -60px 0); } .front.floor :global(.art) { box-shadow: 0 0 34px -4px rgba(0,0,0,var(--shadow)); }
  b { position: absolute; inset: 0; background: var(--floor); opacity: var(--shade); }
  .rear, .behind { transform: rotateY(180deg); } .sheet { height: 100%; display: flex; flex-direction: column; border-radius: var(--r-art); overflow: hidden; box-shadow: var(--panel-edge); }
  .sheet header { display: flex; justify-content: space-between; gap: 12px; padding: 14px 10px 12px 18px; box-shadow: 0 1px 0 var(--line); } header div { display: grid; } header strong { font-weight: 600; font-size: var(--x3); }
  .sheet ol { flex: 1; min-height: 0; padding: 6px 0 22px; mask-image: linear-gradient(#000 calc(100% - 34px), transparent); } li button { display: grid; grid-template-columns: 26px 1fr auto; gap: 8px; width: 100%; padding: 8px 14px 8px 18px; } li button:hover { background: var(--wash); } li .on { color: var(--accent); }
  .mirror { top: 100%; bottom: -100%; pointer-events: none; } .down { height: 100%; transform: scaleY(-1); } .down :global(.art) { height: 100%; }
  .mirror i { position: absolute; inset: 0 -1px -1px; background: linear-gradient(180deg, color-mix(in srgb, var(--floor) 52%, transparent), color-mix(in srgb, var(--floor) 67%, transparent) 10%, color-mix(in srgb, var(--floor) 82%, transparent) 22%, color-mix(in srgb, var(--floor) 93%, transparent) 34%, var(--floor) 50%); }
  /* What a turned sleeve reflects is only its surface: mirrored words under the last song made both hard to read. */
  .order { position: absolute; right: 24px; bottom: 20px; } @container (max-width: 980px) { .order { bottom: 74px; } .cap:has(.order) .who { max-width: calc(100% - 400px); } }
  .compact .order { bottom: 14px; }
  .cap { position: relative; padding: 0 32px 22px; display: grid; justify-items: center; gap: 18px; text-align: center; } .compact .cap { padding-bottom: 14px; }
  .who { max-width: min(720px, 100%); animation: who calc(var(--d-nav) * .8) var(--out); min-width: 0; } @keyframes who { from { opacity: 0; transform: translateY(5px); } }
  h2 { font-size: var(--x5); padding-bottom: 4px; } .compact h2 { font-size: var(--x4); }
  .who p { font-size: var(--x3); }
  .az { display: flex; justify-content: center; } .az button { min-width: 23px; height: 28px; text-align: center; font-size: var(--x1); color: var(--ink2); border-radius: var(--r-s); transition: color 90ms, transform var(--d-button) var(--out); } .az button:hover { color: var(--ink); } .az .on { color: var(--accent); transform: scale(1.250); }
</style>
