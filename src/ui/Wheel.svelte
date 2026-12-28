<script lang="ts">
  import { click } from '../lib/click.svelte'
  import { design } from '../lib/design.svelte'
  import { nav } from '../lib/nav.svelte'
  import { player } from '../lib/player.svelte'
  import { drawWheel, PAD, wheelLook } from '../lib/wheel'
  import Icon from './Icon.svelte'
  const TAU = 2 * Math.PI
  let cv: HTMLCanvasElement, W = $state(0)
  const look = $derived(wheelLook(design.t)), face = $derived(design.t.colors.surround)
  let drawn = ''
  // While the window is being resized the drawn wheel is scaled, and it is redrawn once the size settles.
  $effect(() => {
    if (!W) return
    const l = look, f = face, px = Math.round(W * PAD * Math.max(1, devicePixelRatio)), k = l.ring + l.hub + f, go = () => { drawWheel(cv, l, f, px); drawn = k }
    if (drawn !== k) return go()
    const id = setTimeout(go, 120); return () => clearTimeout(id)
  })
  /** The wheel clicks each time it has turned this far, about 24 times in a full circle. */
  const STEP = TAU / 24
  let el: HTMLElement, last = 0, turned = 0, on = false, v = 0, show = $state(false), t: any
  /** The pointer's angle around the centre, or null where the centre is too close for an angle to mean anything. */
  const ang = (e: PointerEvent) => { const r = el.getBoundingClientRect(), x = e.clientX - r.left - r.width / 2, y = e.clientY - r.top - r.height / 2; return Math.hypot(x, y) < r.width * 0.12 ? null : Math.atan2(y, x) }
  const level = (x: number) => { v = Math.min(1, Math.max(0, x)); player.volume(v); show = true; clearTimeout(t); t = setTimeout(() => (show = false), 1100) }
  function down(e: PointerEvent) { turned = 0; click.grab(STEP); if (e.button || (e.target as HTMLElement).closest('.hub')) return; const a = ang(e); if (a == null) return; on = true; last = a; v = player.s.volume }
  function move(e: PointerEvent) {
    if (!on) return
    if (!(e.buttons & 1)) { on = false; return }
    const a = ang(e); if (a == null) return
    // The shortest way round from the last angle, however many turns came before.
    let d = a - last; d -= TAU * Math.round(d / TAU); last = a; turned += Math.abs(d)
    if (turned <= 0.12) return
    // At either end nothing changes any more, so the clicks stop as well.
    const was = v; level(v + d / (TAU * 1.2)); if (v !== was) click.turn(d, STEP)
  }
  const tap = (f: () => void) => () => { if (turned < 0.12) { click.tick(); f() } turned = 0 }
</script>
<svelte:window onpointermove={move} onpointerup={() => (on = false)} onpointercancel={() => (on = false)} />
<div class="wheel" class:mirrored={look.gloss && design.t.reflections} bind:this={el} bind:clientWidth={W} style:--wi={look.ink} style:--hi={look.hubInk} role="group" aria-label="Click wheel. Turn for volume." title="Turn for volume" onpointerenter={() => click.ready()} onpointerdown={down} onwheel={(e) => { e.preventDefault(); const was = player.s.volume; level(was - Math.sign(e.deltaY) * 0.03); if (v !== was) click.tick() }}>
  <canvas bind:this={cv} aria-hidden="true"></canvas>
  <button class="n" aria-label="Back to library" onclick={tap(() => nav.go({ view: 'flow' }))}>MENU</button><button class="e" aria-label="Next" onclick={tap(() => player.next())}><Icon n="next" s={20} /></button><button class="s" aria-label={player.s.playing ? 'Pause' : 'Play'} onclick={tap(() => player.toggle())}><Icon n="play" s={16} /><Icon n="pause" s={16} /></button><button class="w" aria-label="Previous" onclick={tap(() => player.prev())}><Icon n="prev" s={20} /></button>
  <button class="hub" aria-label="Show queue" onclick={() => { click.tick(); nav.queue = !nav.queue }}><span class="num" class:show>{Math.round(player.s.volume * 100)}</span></button>
</div>
<style>
  .wheel { position: relative; width: clamp(180px, min(40cqh, 24cqw), 290px); aspect-ratio: 1; border-radius: 50%; color: var(--wi); touch-action: none; user-select: none; flex: none; }
  .mirrored { -webkit-box-reflect: below calc(3% + 2px) linear-gradient(transparent 62%, rgba(0,0,0,.3)); }
  canvas { position: absolute; inset: -3%; width: 106%; height: 106%; pointer-events: none; }
  button { position: absolute; display: flex; justify-content: center; align-items: center; opacity: .88; transition: opacity 120ms; } button:hover { opacity: 1; } button:active { opacity: .6; transition-duration: 30ms; } .n { font: 600 clamp(12px, 5.4cqw, 15px)/1 'Inter Variable', 'Segoe UI', sans-serif; letter-spacing: .035em; }
  .n, .s { left: 32%; width: 36%; height: 27%; } .e, .w { top: 32%; width: 27%; height: 36%; } .n { top: 2%; } .s { bottom: 2%; } .e { right: 2%; } .w { left: 2%; }
  /* A square focus frame cuts across the round wheel, so focus is a ring that fits inside it. */
  button:focus-visible { opacity: 1; outline: 2px solid var(--accent); outline-offset: -12px; border-radius: 999px; }
  .hub { inset: 31%; border-radius: 50%; color: var(--hi); opacity: 1; } .hub:active { opacity: 1; background: radial-gradient(circle, rgba(0,0,0,.2), rgba(0,0,0,.3)); } .hub:focus-visible { outline-offset: -4px; }
  .hub span { font-size: var(--x5); font-weight: 400; opacity: 0; transition: opacity 260ms; } .hub .show { opacity: 1; transition-duration: 80ms; }
</style>
