<script lang="ts">
  import { onMount } from 'svelte'
  import { player } from '../lib/player.svelte'
  import { design } from '../lib/design.svelte'
  let { kind = 'bars', axis = false }: { kind?: 'bars' | 'ladder' | 'curve'; axis?: boolean } = $props()
  let cv: HTMLCanvasElement, W = $state(0), H = $state(0)
  const FALL = { subtle: 26, natural: 42, expressive: 62, cinematic: 20 } as const
  onMount(() => {
    const stop = player.watch(), g = cv.getContext('2d')!, cur = new Float32Array(96).fill(-90), top = new Float32Array(96).fill(-90)
    let raf = 0, last = performance.now(), quiet = 0
    const f = (t: number) => {
      raf = requestAnimationFrame(f)
      if (t - last < 12) return // new readings come 60 times a second
      const dt = Math.min(0.05, (t - last) / 1000); last = t
      if (!W || !H) return
      const fall = design.reduced ? 22 : FALL[design.level('spectrum')]; let loud = false
      for (let i = 0; i < 96; i++) { const x = Math.max(-90, player.viz[i + 4] ?? -90); cur[i] = x > cur[i] ? cur[i] + (x - cur[i]) * Math.min(1, dt * 34) : Math.max(x, cur[i] - fall * dt * 1.6); top[i] = Math.max(cur[i], top[i] - 9 * dt); if (top[i] > -89) loud = true }
      // Once everything has settled there is nothing to redraw.
      quiet = loud ? 0 : quiet + 1; if (quiet > 3) return
      const r = devicePixelRatio || 1, w = Math.round((axis ? W - 34 : W) * r), h = Math.round(H * r)
      if (cv.width !== w || cv.height !== h) { cv.width = w; cv.height = h }
      const cs = getComputedStyle(cv), ac = cs.getPropertyValue('--accent'), mt = cs.getPropertyValue('--ink2'), ln = cs.getPropertyValue('--line')
      g.clearRect(0, 0, w, h)
      const y = (d: number) => h - (Math.max(0, d + 84) / 84) * h * 0.97
      if (axis) { g.fillStyle = ln; for (const d of [-60, -40, -20]) g.fillRect(0, Math.round(y(d)), w, Math.max(1, r | 0)) }
      if (kind === 'curve') {
        g.beginPath(); g.moveTo(0, h); let px = 0, py = y(cur[0]); g.lineTo(0, py)
        for (let i = 1; i < 96; i++) { const x = (i / 95) * w, q = y(cur[i]); g.quadraticCurveTo(px, py, (px + x) / 2, (py + q) / 2); px = x; py = q }
        g.lineTo(w, py); g.strokeStyle = ac; g.lineWidth = 1.6 * r; g.stroke(); g.lineTo(w, h); g.closePath(); g.globalAlpha = 0.16; g.fillStyle = ac; g.fill(); g.globalAlpha = 1
      } else if (kind === 'ladder') {
        const n = [48, 32, 24, 16].find((q) => w / q >= 7 * r) ?? 16, m = 96 / n, bw = w / n, sh = Math.max(3 * r, h / 34), gap = Math.max(1, r)
        for (let i = 0; i < n; i++) { let v = -90, tp = -90; for (let q = i * m; q < (i + 1) * m; q++) { v = Math.max(v, cur[q]); tp = Math.max(tp, top[q]) }
          const k = Math.floor((h - y(v)) / sh), tk = Math.floor((h - y(tp)) / sh)
          for (let j = 0; j * sh < h; j++) { const on = j < k; if (!on && j !== tk) { g.globalAlpha = 0.35; g.fillStyle = ln } else { g.globalAlpha = 1; g.fillStyle = j === tk && !on ? mt : ac } g.fillRect(Math.round(i * bw), Math.round(h - (j + 1) * sh), Math.max(1, Math.round(bw - Math.min(3 * gap, bw * 0.3))), Math.round(sh - gap)) } }
        g.globalAlpha = 1
      } else {
        const bw = w / 96
        for (let i = 0; i < 96; i++) { const yy = y(cur[i]); g.fillStyle = ac; g.fillRect(Math.round(i * bw), yy, Math.max(1, Math.round(bw * 0.42)), h - yy); g.fillStyle = mt; g.fillRect(Math.round(i * bw), y(top[i]) - 2 * r, Math.max(1, Math.round(bw * 0.42)), Math.max(1, r)) }
      }
    }
    raf = requestAnimationFrame(f)
    return () => { cancelAnimationFrame(raf); stop() }
  })
</script>
<div class="sp" class:axis bind:clientWidth={W} bind:clientHeight={H}><canvas bind:this={cv} role="img" aria-label="Live frequency spectrum, 25 Hz to 20 kHz"></canvas>
  {#if axis}{#each [-20, -40, -60] as d (d)}<span class="num db" style:top="{(1 - ((d + 84) / 84) * 0.97) * 100}%">{d}</span>{/each}{/if}</div>
{#if axis}<div class="hz num">{#each [30, 60, 125, 250, 500, 1000, 2000, 4000, 8000, 16000] as f (f)}<span style:left="{(Math.log(f / 25) / Math.log(800)) * 100}%">{f >= 1000 ? f / 1000 + 'k' : f}</span>{/each}</div>{/if}
<style>
  .sp { position: relative; flex: 1; min-height: 0; width: 100%; height: 100%; } canvas { position: absolute; inset: 0; width: 100%; height: 100%; } .axis canvas { width: calc(100% - 34px); }
  .db { position: absolute; right: 0; transform: translateY(-50%); font-size: 11px; color: var(--ink2); }
  .hz { position: relative; margin-right: 34px; height: 20px; font-size: 11px; color: var(--ink2); } .hz span { position: absolute; top: 5px; transform: translateX(-50%); }
</style>
