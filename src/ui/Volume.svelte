<script lang="ts">
  import { player } from '../lib/player.svelte'
  import Icon from './Icon.svelte'
  import { drag } from './slide'
  /** The music's volume, unless another value and setter are given. */
  let { w = 110, label = 'Volume', value, set = (x) => player.volume(x) }: { w?: number; label?: string; value?: number; set?: (v: number) => void } = $props()
  const v = $derived(value ?? player.s.volume)
  const key = (e: KeyboardEvent) => { const d = { ArrowUp: 0.04, ArrowRight: 0.04, ArrowDown: -0.04, ArrowLeft: -0.04 }[e.key]; if (d) { e.preventDefault(); e.stopPropagation(); set(v + d) } }
</script>
<div class="v"><Icon n="speaker" s={16} />
  <div class="s" style:width="{w}px" role="slider" tabindex="0" aria-label={label} aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(v * 100)} use:drag={{ move: (f) => set(f) }} onkeydown={key} onwheel={(e) => { e.preventDefault(); set(v - Math.sign(e.deltaY) * 0.03) }}>
    <div class="t"><div style:transform="scaleX({v})"></div></div><i style:left="{v * 100}%"></i>
  </div>
</div>
<style>
  .v { display: flex; align-items: center; gap: 8px; color: var(--ink2); } .s { position: relative; height: 24px; touch-action: none; }
  .t { position: absolute; left: 0; right: 0; top: 10px; height: 4px; border-radius: 4px; background: var(--well); box-shadow: var(--well-edge); overflow: hidden; } .t div { height: 100%; background: var(--accent); transform-origin: 0 0; }
  i { position: absolute; top: 5px; width: 14px; height: 14px; margin-left: -7px; border-radius: 50%; background: var(--knob); box-shadow: 0 0 0 1px rgba(0,0,0,.35), 0 1px 3px rgba(0,0,0,.4); }
</style>
