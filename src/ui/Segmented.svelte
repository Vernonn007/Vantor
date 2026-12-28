<script lang="ts" generics="T extends string">
  let { items, value, pick, label }: { items: Record<T, string>; value: T; pick: (v: T) => void; label: string } = $props()
  let box: HTMLElement, x = $state(0), w = $state(0), W = $state(0)
  $effect(() => { value; W; const b = box.querySelector<HTMLElement>('[aria-checked=true]'); if (b) { x = b.offsetLeft; w = b.offsetWidth } })
  const key = (e: KeyboardEvent) => { const d = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (!d) return; e.preventDefault(); e.stopPropagation(); const k = Object.keys(items) as T[]; pick(k[(k.indexOf(value) + d + k.length) % k.length]); requestAnimationFrame(() => box.querySelector<HTMLElement>('[aria-checked=true]')?.focus()) }
</script>
<div class="seg" bind:this={box} bind:clientWidth={W} role="radiogroup" aria-label={label} tabindex="-1" onkeydown={key}>
  <i style:transform="translateX({x}px)" style:width="{w}px"></i>
  {#each Object.entries(items) as [k, n] (k)}<button role="radio" aria-checked={k === value} tabindex={k === value ? 0 : -1} onclick={() => pick(k as T)}>{n}</button>{/each}
</div>
<style>
  .seg { position: relative; display: inline-flex; padding: 2px; border-radius: var(--r-m); background: var(--well); box-shadow: var(--well-edge); max-width: 100%; }
  button { position: relative; height: 28px; padding: 0 13px; color: var(--ink2); transition: color 120ms; white-space: nowrap; flex: 1 1 auto; text-align: center; } button:hover { color: var(--ink); } button[aria-checked=true] { color: var(--c-ink); }
  i { position: absolute; left: 0; top: 2px; bottom: 2px; border-radius: calc(var(--r-m) - 2px); background: var(--control-t); box-shadow: var(--control-edge); transition: transform calc(var(--d-nav) * .7) var(--out), width calc(var(--d-nav) * .7) var(--out); }
</style>
