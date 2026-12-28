<script lang="ts">
  import { quality, type Track } from '../lib/api'
  /** short: "Hi-Res 24/192". line: everything in one line. stack: two lines, for beside a title. spec: numbers only. */
  let { t, kind = 'short' }: { t: Track; kind?: 'short' | 'line' | 'stack' | 'spec' } = $props()
  const q = $derived(quality(t))
</script>
<span class="q {kind}" class:hi={q.hi} title="{q.name}, {q.detail}">{#if kind === 'stack'}<span class="n">{q.name}</span><span class="num">{q.detail}</span>
  {:else if kind === 'line'}<span class="n">{q.name}</span><span class="num">{q.detail}</span>
  {:else if kind === 'spec'}<span class="num n">{q.spec}</span>
  {:else}<span class="n">{q.hi ? 'Hi-Res' : q.name}</span><span class="num">{q.spec}</span>{/if}</span>
<style>
  .q { display: inline-flex; gap: 6px; align-items: baseline; white-space: nowrap; color: var(--ink2); font-size: var(--x1); line-height: 1.35; min-width: 0; } .hi .n { color: var(--accent); }
  .line { font-size: inherit; gap: 8px; } .stack { display: inline-grid; gap: 1px; flex: none; } .stack .n { font-weight: 500; } .stack:not(.hi) .n { color: var(--ink); }
</style>
