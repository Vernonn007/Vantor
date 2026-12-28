<script lang="ts">
  import { design } from '../lib/design.svelte'
  import { lib } from '../lib/library.svelte'
  import { nav } from '../lib/nav.svelte'
  import { PRESETS, type Theme } from '../lib/theme'
  import Preview from '../ui/Preview.svelte'
  const SAY: Record<string, string> = { obsidian: 'Black titanium, a little champagne gold', chrome: 'Brushed aluminium, black glass, polished steel', ivory: 'Warm ivory, click wheel, sleeves above the songs', nocturne: 'Walnut, a lit tuning dial, artwork filling the room' }
  const good = $derived(lib.albums.filter((a) => a.art && (lib.arts.get(a.art)?.w ?? 0) >= 1000))
  const set = (n: number) => { const s = Math.max(1, Math.floor(good.length / 22)); return Array.from({ length: 5 }, (_, i) => good[(n * 5 + i) * s % good.length]).filter((x, i, l) => x && l.indexOf(x) === i) }
  const use = (t: Theme) => nav.change(() => { design.use(t); nav.at = { ...nav.at, view: 'flow' }; nav.studio = true })
</script>
<div class="c"><header><h1 class="display">The four finishes</h1><p class="dim">Obsidian Gold is VANTOR as designed. The others are here whenever you want a change, and Design Studio can mix them.</p></header>
  <div class="g">{#each PRESETS as t, n (t.id)}<section aria-label={t.name}><div class="p">{#if lib.scan && !good.length}<Preview {t} albums={[]} big />{:else}<Preview {t} albums={set(n)} big />{/if}</div><div class="f"><div class="cut"><h2>{t.name}</h2><p class="dim cut">{SAY[t.id]}</p></div><button class="key text" onclick={() => use(t)}>Open {t.name}</button></div></section>{/each}</div></div>
<style>
  .c { height: 100%; display: flex; flex-direction: column; padding: 0 32px 24px; } header { padding: 4px 0 20px; } h1 { font-size: var(--x5); padding-bottom: 6px; } .g { flex: 1; min-height: 0; display: grid; grid-template: 1fr 1fr / 1fr 1fr; gap: 20px 24px; } section { min-height: 0; min-width: 0; display: flex; flex-direction: column; } .p { flex: 1; min-height: 0; border-radius: var(--r-m); overflow: hidden; box-shadow: 0 0 0 1px var(--line), 0 16px 34px -18px rgba(0,0,0,.5); } .f { display: flex; justify-content: space-between; align-items: center; gap: 16px; padding-top: 12px; } h2 { font-size: var(--x3); font-weight: 500; }
</style>
