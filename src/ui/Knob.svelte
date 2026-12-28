<script lang="ts">
  import { click } from '../lib/click.svelte'
  import { player } from '../lib/player.svelte'
  let { size = 56 }: { size?: number } = $props()
  const v = $derived(player.s.volume)
  /** One click for every 4 of 100. The pointer turns it one to one: the full scale is three quarters of a circle. */
  const STEP = 0.04, SWEEP = 1.5 * Math.PI, TAU = 2 * Math.PI
  let el: HTMLElement, on = false, rim = false, x = 0, y = 0, a = 0, cur = 0
  const spot = (e: PointerEvent) => { const r = el.getBoundingClientRect(), dx = e.clientX - r.left - r.width / 2, dy = e.clientY - r.top - r.height / 2; return { far: Math.hypot(dx, dy) / r.width, a: Math.atan2(dy, dx) } }
  /** Counts from where it stands now, so turning back answers at once even after going past either end. */
  function by(d: number) { const was = cur; cur = Math.min(1, Math.max(0, cur + d)); if (cur !== was) { player.volume(cur); click.turn(cur - was, STEP) } }
  // Held near the rim it turns with your hand. Held in the middle, where there is nothing to turn around, it follows up, down and sideways.
  function down(e: PointerEvent) { if (e.button) return; el.setPointerCapture(e.pointerId); const s = spot(e); rim = s.far > 0.2; a = s.a; x = e.clientX; y = e.clientY; cur = v; on = true; click.grab(STEP) }
  function move(e: PointerEvent) {
    if (!on) return click.ready()
    if (!(e.buttons & 1)) { on = false; return }
    if (rim) { const s = spot(e); if (s.far < 0.08) return; const d = s.a - a; a = s.a; by((d - TAU * Math.round(d / TAU)) / SWEEP) }
    else by(((e.clientX - x) * 0.6 - (e.clientY - y)) / 190)
    x = e.clientX; y = e.clientY
  }
  const nudge = (d: number) => { cur = v; click.grab(STEP); by(d) }
  const key = (e: KeyboardEvent) => { const d = { ArrowUp: 0.04, ArrowRight: 0.04, ArrowDown: -0.04, ArrowLeft: -0.04 }[e.key]; if (d) { e.preventDefault(); e.stopPropagation(); nudge(d) } }
  // A mouse notch is 3 of 100, and a touchpad's many small steps add up to the same pace.
  const scroll = (e: WheelEvent) => { e.preventDefault(); cur = v; if (Math.abs(e.deltaY) >= 80) click.grab(STEP); by(Math.min(0.06, Math.max(-0.06, -e.deltaY * (e.deltaMode ? 0.01 : 0.0003)))) }
  const R = 46, arc = 2 * Math.PI * R * 0.75
</script>
<div class="knob" bind:this={el} style:--k="{size}px" role="slider" tabindex="0" aria-label="Volume" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(v * 100)} title="Volume {Math.round(v * 100)}. Turn or scroll."
  onpointerdown={down} onpointermove={move} onpointerup={() => (on = false)} onpointercancel={() => (on = false)} onkeydown={key} onwheel={scroll}>
  <svg viewBox="0 0 100 100"><circle cx="50" cy="50" r={R} stroke-dasharray="{arc} 999" /><circle class="v" cx="50" cy="50" r={R} stroke-dasharray="{arc * v} 999" /></svg>
  <div class="grip"></div><div class="cap"><div class="hand" style:transform="rotate({-135 + v * 270}deg)"><i></i></div></div>
</div>
<style>
  .knob { position: relative; width: var(--k); height: var(--k); border-radius: 50%; touch-action: none; flex: none; } .knob:focus-visible { border-radius: 50%; }
  svg { position: absolute; inset: 0; transform: rotate(135deg); } circle { fill: none; stroke: var(--line); stroke-width: 2.500; } .v { stroke: var(--accent); }
  .grip { position: absolute; inset: 11%; border-radius: 50%; background: var(--grip); box-shadow: 0 0 0 1px rgba(0,0,0,.55), 0 3px 5px rgba(0,0,0,.35), 0 9px 16px -5px rgba(0,0,0,.45); }
  .cap { position: absolute; inset: 17.5%; border-radius: 50%; background: var(--knob); box-shadow: var(--chamfer), 0 0 0 1px rgba(0,0,0,.45), 0 1px 3px rgba(0,0,0,.5); }
  .hand { position: absolute; inset: 0; } .hand i { position: absolute; left: calc(50% - 1px); top: 9%; width: 2px; height: 27%; background: var(--knob-mark); border-radius: 1px; box-shadow: 0 0 0 .5px rgba(0,0,0,.35), 0 1px 0 rgba(255,255,255,.14); }
</style>
