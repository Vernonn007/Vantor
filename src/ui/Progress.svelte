<script lang="ts">
  import { untrack } from 'svelte'
  import { time } from '../lib/api'
  import { player } from '../lib/player.svelte'
  import { design } from '../lib/design.svelte'
  import { drag } from './slide'
  let { times = true, kind = design.t.progress }: { times?: boolean; kind?: typeof design.t.progress } = $props()
  let el: HTMLElement, hold = $state<number | null>(null)
  const dur = $derived(player.duration)
  const shown = $derived(hold != null ? hold * dur : player.sec)
  // The mark moves a pixel or two a second, so ten steps a second look continuous. A drag or a seek is drawn at once.
  $effect(() => {
    const h = hold, d = dur, on = player.s.playing; void player.sec; void player.s
    const draw = () => el.style.setProperty('--p', String(h ?? (d ? untrack(() => player.now()) / d : 0)))
    draw(); if (!on || h != null) return
    const i = setInterval(draw, 100); return () => clearInterval(i)
  })
  const key = (e: KeyboardEvent) => { const d = { ArrowRight: 5, ArrowLeft: -5 }[e.key]; if (d) { e.preventDefault(); e.stopPropagation(); player.seek(Math.min(dur, Math.max(0, player.now() + d))) } }
</script>
<div class="wrap" class:times>
  {#if times}<span class="num t">{time(shown)}</span>{/if}
  <div class="bar {kind}" bind:this={el} role="slider" tabindex="0" aria-label="Position in track" aria-valuemin="0" aria-valuemax={Math.round(dur)} aria-valuenow={Math.round(shown)} aria-valuetext="{time(shown)} of {time(dur)}"
    use:drag={{ move: (f, done) => { if (!dur) return; hold = f; if (done) { player.seek(f * dur); hold = null } } }} onkeydown={key} class:hold={hold != null}>
    <div class="track"><div class="fill"></div></div>
    <div class="rail"><i></i></div>
  </div>
  {#if times}<span class="num t end">-{time(dur - shown)}</span>{/if}
</div>
<style>
  .wrap { display: flex; align-items: center; gap: 12px; width: 100%; min-width: 0; }
  .t { width: 44px; font-size: var(--x1); color: var(--ink2); text-align: right; } .end { text-align: left; }
  .bar { --p: 0; position: relative; flex: 1; height: 24px; touch-action: none; min-width: 40px; }
  .track { position: absolute; left: 0; right: 0; top: 50%; overflow: hidden; }
  .fill { position: absolute; inset: 0; transform-origin: 0 50%; transform: scaleX(var(--p)); }
  .rail { position: absolute; inset: 0; transform: translateX(calc(var(--p) * 100%)); pointer-events: none; }
  .rail i { position: absolute; left: 0; top: 50%; display: block; transition: transform var(--d-button) var(--out), opacity 120ms; }
  .hairline .track { height: 4px; margin-top: -2px; border-radius: 4px; background: var(--well); box-shadow: var(--well-edge); } .hairline .fill { inset: 1px 0; } .hairline .fill { background: var(--accent); }
  .hairline .rail i { width: 3px; height: 14px; margin: -7px 0 0 -1.5px; border-radius: 1px; background: linear-gradient(90deg, color-mix(in oklab, var(--metal), #fff 45%), var(--metal) 45%, color-mix(in oklab, var(--metal), #000 40%)); box-shadow: 0 0 0 .5px rgba(0,0,0,.6), 0 1px 3px rgba(0,0,0,.6); transform: scaleY(.5); } .hairline:hover .rail i, .hairline.hold .rail i { transform: scaleY(1); }
  .fader .track { height: 6px; margin-top: -3px; border-radius: 1px; background: rgba(0,0,0,.55); box-shadow: inset 0 1px 2px rgba(0,0,0,.7), 0 1px 0 rgba(255,255,255,.16); } .fader .fill { background: var(--accent); opacity: .85; }
  .fader .rail i { width: 12px; height: 22px; margin: -11px 0 0 -6px; border-radius: 2px; background: linear-gradient(90deg, transparent 5px, rgba(0,0,0,.65) 5px 7px, transparent 7px), var(--control); box-shadow: var(--control-edge); }
  .capsule .track { height: 9px; margin-top: -4.500px; border-radius: 9px; background: color-mix(in oklab, var(--ink) 14%, transparent); box-shadow: inset 0 1px 2px rgba(0,0,0,.32), 0 1px 0 rgba(255,255,255,.5); } .capsule .fill { background: linear-gradient(180deg, color-mix(in oklab, var(--accent), #fff 32%), var(--accent) 60%); }
  .capsule .rail i { width: 17px; height: 17px; margin: -8.500px 0 0 -8.500px; border-radius: 50%; background: radial-gradient(circle at 50% 28%, #fff, #dcdad5 62%, #bdbab4); box-shadow: 0 0 0 1px rgba(0,0,0,.28), 0 2px 4px rgba(0,0,0,.28); }
  .dial { height: 40px; } .dial .track { inset: 0; top: 0; border-radius: 3px; background: linear-gradient(180deg, #2a1507, #5b3110 55%, #3a1e0a); box-shadow: inset 0 2px 7px rgba(0,0,0,.75), 0 1px 0 rgba(255,255,255,.07); }
  .dial .track::before { content: ''; position: absolute; inset: 0; background: radial-gradient(120% 90% at 50% 110%, rgba(255,190,105,.5), rgba(255,160,70,.12) 60%, transparent); }
  .dial .track::after { content: ''; position: absolute; inset: 7px 0; background: repeating-linear-gradient(90deg, rgba(255,224,176,.75) 0 1px, transparent 1px 5%) 0 0/100% 12px no-repeat, repeating-linear-gradient(90deg, rgba(255,224,176,.38) 0 1px, transparent 1px 1%) 0 0/100% 6px no-repeat; }
  .dial .fill { display: none; }
  .dial .rail i { width: 2px; height: 36px; margin: -18px 0 0 -1px; background: #ffe9c6; box-shadow: 0 0 0 .5px rgba(60,20,0,.8), 2px 1px 3px rgba(0,0,0,.6); }
</style>
