<script lang="ts">
  import { untrack } from 'svelte'
  import { invoke, time, type Analysis } from '../lib/api'
  import { player } from '../lib/player.svelte'
  import { drag } from './slide'
  let { h = 48 }: { h?: number } = $props()
  let W = $state(0), a: HTMLCanvasElement, b: HTMLCanvasElement, clip: HTMLElement, line: HTMLElement, wave = $state.raw<number[]>([]), hold = $state<number | null>(null), hover = $state<number | null>(null)
  const id = $derived(player.track?.id)
  $effect(() => { const me = id; wave = []; if (me != null) invoke<Analysis>('analysis', { id: me }).then((x) => { if (me === id) wave = x.wave }, () => {}) })
  $effect(() => {
    if (!W) return
    const r = devicePixelRatio || 1, cs = getComputedStyle(a)
    for (const [c, col] of [[a, cs.getPropertyValue('--ink2')], [b, cs.getPropertyValue('--accent')]] as const) {
      const w = (c.width = Math.round(W * r)), H = (c.height = Math.round(h * r)), g = c.getContext('2d')!, step = 3 * r, n = Math.floor(w / step), m = wave.length / 2
      if (!m) { g.fillStyle = col; g.globalAlpha = 0.3; g.fillRect(0, H / 2, w, r); continue }
      for (let i = 0; i < n; i++) {
        let pk = 0, rm = 0; const s = Math.floor((i / n) * m), e = Math.max(s + 1, Math.floor(((i + 1) / n) * m))
        for (let j = s; j < e; j++) { pk = Math.max(pk, wave[j * 2]); rm = Math.max(rm, wave[j * 2 + 1]) }
        const p = Math.max(r, (pk / 255) * H * 0.96), q = (rm / 255) * H * 0.9
        g.fillStyle = col; g.globalAlpha = 0.42; g.fillRect(i * step, (H - p) / 2, 2 * r, p); g.globalAlpha = 1; g.fillRect(i * step, (H - q) / 2, 2 * r, q)
      }
    }
  })
  $effect(() => {
    const h = hold, d = player.duration, on = player.s.playing; void player.sec; void player.s
    const draw = () => { const p = h ?? (d ? untrack(() => player.now()) / d : 0); clip.style.clipPath = `inset(0 ${100 - p * 100}% 0 0)`; line.style.transform = `translateX(${p * 100}%)` }
    draw(); if (!on || h != null) return
    const i = setInterval(draw, 50); return () => clearInterval(i)
  })
  const key = (e: KeyboardEvent) => { const d = { ArrowRight: 5, ArrowLeft: -5 }[e.key]; if (d) { e.preventDefault(); e.stopPropagation(); player.seek(Math.min(player.duration, Math.max(0, player.now() + d))) } }
</script>
<div class="w" style:height="{h}px" bind:clientWidth={W} role="slider" tabindex="0" aria-label="Position in track, drawn as its waveform" aria-valuemin="0" aria-valuemax={Math.round(player.duration)} aria-valuenow={player.sec} onkeydown={key}
  onpointermove={(e) => { const r = e.currentTarget.getBoundingClientRect(); hover = (e.clientX - r.left) / r.width }} onpointerleave={() => (hover = null)}
  use:drag={{ move: (f, done) => { if (!player.duration) return; hold = f; if (done) { player.seek(f * player.duration); hold = null } } }}>
  <canvas bind:this={a}></canvas><div class="c" bind:this={clip}><canvas bind:this={b}></canvas></div><div class="l" bind:this={line}><i></i></div>
  {#if hover != null && player.duration}<span class="num tip" style:left="{hover * 100}%">{time(hover * player.duration)}</span>{/if}
</div>
<style>
  .w { position: relative; width: 100%; touch-action: none; } canvas { position: absolute; inset: 0; width: 100%; height: 100%; } .c, .l { position: absolute; inset: 0; pointer-events: none; }
  .l i { position: absolute; left: 0; top: -2px; bottom: -2px; width: 1px; background: var(--ink); }
  .tip { position: absolute; top: -6px; transform: translate(-50%, -100%); padding: 2px 6px; font-size: 11px; background: var(--bg2); color: var(--p-ink); border-radius: var(--r-s); box-shadow: 0 0 0 1px var(--line); pointer-events: none; }
</style>
