<script lang="ts" module>
  // Where each grid was left, so going back from an album lands on the sleeve you came from.
  const left = new Map<string, number>()
</script>
<script lang="ts" generics="T">
  import { untrack, type Snippet } from 'svelte'
  /** A grid that only builds the rows near the window. Every cell in it has the same height. */
  let { items, id, min, gx, gy, key, cell }: { items: T[]; id: string; min: number; gx: number; gy: number; key: (t: T) => string; cell: Snippet<[T]> } = $props()
  let box: HTMLElement, inner: HTMLElement, W = $state(0), H = $state(0), top = $state(0), tall = $state(0)
  const cols = $derived(Math.max(1, Math.floor((W + gx) / (min + gx))))
  const row = $derived((tall || min + 60) + gy), rows = $derived(Math.ceil(items.length / cols))
  const a = $derived(Math.min(Math.max(0, Math.floor(top / row) - 1), Math.max(0, rows - 1))), z = $derived(W ? Math.ceil((top + H) / row) + 1 : 0)
  const shown = $derived(items.slice(a * cols, z * cols))
  // The cells decide their own height, which changes with the column width and the theme's type.
  $effect(() => { void W; void min; void cols; void items; const r = new ResizeObserver(() => { const h = inner.firstElementChild?.getBoundingClientRect().height; if (h && Math.abs(h - tall) > 0.25) tall = h }); if (inner.firstElementChild) r.observe(inner.firstElementChild); r.observe(inner); return () => r.disconnect() })
  let at = ''
  $effect(() => { if (!tall || at === id) return; at = id; untrack(() => { box.scrollTop = left.get(id) ?? 0; top = box.scrollTop }) })
</script>
<div class="scroll b" bind:this={box} bind:clientHeight={H} onscroll={() => { if (!box) return; top = box.scrollTop; if (at === id) left.set(id, top) }}>
  <div class="space" bind:clientWidth={W} style:height="{Math.max(0, rows * row - gy)}px">
    <div class="in" bind:this={inner} style:transform="translateY({a * row}px)" style:grid-template-columns="repeat({cols}, minmax(0, 1fr))" style:gap="{gy}px {gx}px">{#each shown as t (key(t))}{@render cell(t)}{/each}</div>
  </div>
</div>
<style>
  .b { flex: 1; min-height: 0; padding: 6px 21px 32px 32px; } .space { position: relative; } .in { display: grid; align-items: start; }
</style>
