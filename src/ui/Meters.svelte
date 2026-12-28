<script lang="ts">
  import { onMount } from 'svelte'
  import { player } from '../lib/player.svelte'
  let { needle = true }: { needle?: boolean } = $props()
  const REF = 14, marks = [-20, -10, -7, -5, -3, 0, 3]
  // A VU scale is not linear: these are positions along the arc, as on the real instrument.
  const pos = (d: number) => { const v = Math.pow(10, (Math.max(-40, Math.min(3, d)) - 3) / 20); return -47 + v * 94 }
  let hands: SVGElement[] = $state([]), bars: HTMLElement[] = $state([]), pk: HTMLElement[] = $state([]), peak = $state(['', ''])
  onMount(() => {
    const stop = player.watch(); let raf = 0, last = performance.now(), n = 0
    const a = [0, 0], hold = [-60, -60], b = [-60, -60]
    const f = (t: number) => {
      raf = requestAnimationFrame(f); if (t - last < 12) return // new readings come 60 times a second
      const dt = Math.min(0.05, (t - last) / 1000); last = t
      for (const i of [0, 1]) {
        const want = Math.pow(10, (Math.max(-60, player.viz[i]) + REF + 3 - 3) / 20)
        a[i] += (Math.min(1.45, want) - a[i]) * Math.min(1, dt / 0.09) // about 300 ms to rest, like a VU movement
        const d = a[i] > 1e-4 ? 20 * Math.log10(a[i]) : -60
        if (hands[i]) hands[i].style.transform = `rotate(${pos(d)}deg)`
        const p = Math.max(-60, player.viz[i + 2]); b[i] = p > b[i] ? p : Math.max(p, b[i] - 24 * dt); hold[i] = Math.max(b[i], hold[i] - 5 * dt)
        if (bars[i]) bars[i].style.transform = `scaleX(${1 + b[i] / 60})`; if (pk[i]) pk[i].style.transform = `translateX(${(1 + hold[i] / 60) * 100}%)`
      }
      if (++n % 12 === 0) { const s = hold.map((h) => (h <= -59 ? 'silent' : h.toFixed(1))); if (s[0] !== peak[0] || s[1] !== peak[1]) peak = s }
    }
    raf = requestAnimationFrame(f); return () => { cancelAnimationFrame(raf); stop() }
  })
  const pt = (d: number, r: number) => { const q = (pos(d) - 90) * (Math.PI / 180); return [100 + Math.cos(q) * r, 112 + Math.sin(q) * r] }
  const arc = (a: number, b: number, r: number) => { const [x, y] = pt(a, r), [u, w] = pt(b, r); return `M${x} ${y}A${r} ${r} 0 0 1 ${u} ${w}` }
</script>
{#if needle}
  <div class="vus">{#each ['Left', 'Right'] as side, i (side)}
    <svg viewBox="0 0 200 104" role="img" aria-label="{side} level meter">
      <defs><radialGradient id="lamp{i}" cx=".5" cy="1.050" r=".95"><stop offset="0" stop-color="#ffdc9c" /><stop offset=".55" stop-color="#f0bd72" /><stop offset="1" stop-color="#b67a36" /></radialGradient></defs>
      <rect width="200" height="104" rx="4" fill="url(#lamp{i})" />
      <path d={arc(-20, 0, 78)} class="a" /><path d={arc(0, 3, 78)} class="r" />
      {#each marks as m (m)}{@const [x, y] = pt(m, 78)}{@const [u, w] = pt(m, 84)}{@const [tx, ty] = pt(m, 91)}<path d="M{x} {y}L{u} {w}" class={m > 0 ? 'r' : 'a'} /><text x={tx} y={ty + 2} class:hot={m > 0}>{m > 0 ? '+' + m : Math.abs(m)}</text>{/each}
      <text x="100" y="66" class="vu">VU</text><text x="12" y="96" class="sd">{side}</text>
      <g class="hand" bind:this={hands[i]}><path d="M100 112L100 27" /></g>
      <rect x="0" y="0" width="200" height="104" rx="4" fill="none" stroke="rgba(0,0,0,.55)" stroke-width="2" /><path d="M0 0H200V38L0 58Z" fill="#fff" opacity=".07" />
    </svg>{/each}</div>
{:else}
  <div class="pks">{#each ['L', 'R'] as side, i (side)}<div class="row"><span class="num">{side}</span><div class="tr"><div class="f" bind:this={bars[i]}></div><div class="h" bind:this={pk[i]}><i></i></div></div><span class="num v">{peak[i]}</span></div>{/each}
    <div class="sc num"><span>-60</span><span>-48</span><span>-36</span><span>-24</span><span>-12</span><span>0 dBFS</span></div></div>
{/if}
<style>
  .vus { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; width: 100%; } svg { width: 100%; display: block; overflow: hidden; border-radius: 4px; }
  .a, .r { fill: none; stroke: #2a1808; stroke-width: 1.300; } .r { stroke: #a3230f; stroke-width: 2.600; } text { font: 500 8px var(--f-text); fill: #2a1808; text-anchor: middle; } .hot { fill: #a3230f; } .vu { font-size: 13px; } .sd { text-anchor: start; font-size: 8px; }
  .hand { transform-origin: 100px 112px; transform: rotate(-47deg); } .hand path { stroke: #160c04; stroke-width: 1.300; filter: drop-shadow(1.500px 1px .8px rgba(60,25,0,.45)); }
  .pks { display: grid; gap: 12px; width: 100%; } .row { display: grid; grid-template-columns: 14px 1fr 46px; gap: 10px; align-items: center; font-size: var(--x1); color: var(--ink2); } .v { text-align: right; color: var(--ink); }
  .tr { position: relative; height: 20px; overflow: hidden; background: var(--wash); border-radius: 1px; } .f { position: absolute; inset: 0; transform-origin: 0 0; transform: scaleX(0); background: var(--accent); } .tr::after { content: ''; position: absolute; inset: 0; background: repeating-linear-gradient(90deg, transparent 0 4px, var(--bg2) 4px 5px); }
  .h { position: absolute; inset: 0; } .h i { position: absolute; left: -2px; width: 2px; height: 100%; background: var(--ink); }
  .sc { display: flex; justify-content: space-between; padding: 0 56px 0 24px; font-size: 11px; color: var(--ink2); }
</style>
