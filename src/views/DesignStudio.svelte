<script lang="ts">
  import { open, save } from '@tauri-apps/plugin-dialog'
  import { invoke } from '../lib/api'
  import { contrast } from '../lib/color'
  import { design, SWATCHES } from '../lib/design.svelte'
  import { lib } from '../lib/library.svelte'
  import { nav } from '../lib/nav.svelte'
  import { cssVars, CHANNELS, COLOR_KEYS, COLOR_LABEL, FINISHES, LAYOUTS, LEVELS, METERS, NOW, PROGRESS, SLOT, TYPES, type Channel, type ColorKey, type Finish, type Layout, type Level, type NowLayout, type Slot, type Theme, type TypeSet } from '../lib/theme'
  import Icon from '../ui/Icon.svelte'
  import Preview from '../ui/Preview.svelte'
  import Segmented from '../ui/Segmented.svelte'
  type Tab = 'themes' | 'colour' | 'surface' | 'layout' | 'motion'
  let tab = $state<Tab>('themes'), slot = $state<Slot>('body'), naming = $state<string | null>(null), name = $state(''), sure = $state<string | null>(null), msg = $state('')
  const t = $derived(design.t), good = lib.albums.filter((a) => a.art).filter((_, i, l) => i % Math.max(1, Math.floor(l.length / 5)) === 0).slice(0, 5)
  const low = $derived([['Text on the main background', t.colors.text, t.colors.bg, 4.5], ['Secondary text', t.colors.text2, t.colors.bg, 4.5]].filter(([, a, b, m]) => contrast(a as string, b as string) < (m as number)) as [string, string, string, number][])
  const say = (s: string) => { msg = s; setTimeout(() => (msg = msg === s ? '' : msg), 3500) }
  const PARTS = { colors: 'Colours', finish: 'Materials', layout: 'Navigation and layout', type: 'Typography', details: 'Player details', motion: 'Motion' } as const
  function setFinish(f: Finish) { design.t.finish[slot] = f; design.t.colors[SLOT[slot].color] = FINISHES[f].color }
  const chip = (f: Finish) => { const x: Theme = { ...t, finish: { ...t.finish, body: f }, colors: { ...t.colors, bg: FINISHES[f].color } }; return `${cssVars(x)['--body']}` }
  async function exp() { const p = await save({ defaultPath: `${t.name}.vantor.json`, filters: [{ name: 'VANTOR theme', extensions: ['json'] }] }); if (!p) return; try { await invoke('write_theme', { path: p, text: JSON.stringify({ vantor: 1, ...t }, null, 2) }); say('Theme exported') } catch (e) { say(`Could not export: ${e}`) } }
  async function imp() { const p = await open({ multiple: false, filters: [{ name: 'VANTOR theme', extensions: ['json'] }] }); if (typeof p !== 'string') return; try { const x = design.add(JSON.parse(await invoke<string>('read_theme', { path: p }))); say(x ? `${x.name} imported` : 'That file is not a VANTOR theme') } catch { say('That file is not a VANTOR theme') } }
  const other = (c: Channel) => t.motion[c] ?? ''
</script>
<div class="ds">
  <header><div class="cut"><h2 class="display">Design Studio</h2><p class="dim cut">{t.name}{design.dirty ? ', edited' : ''}</p></div><button class="flat" aria-label="Close Design Studio" onclick={() => (nav.studio = false)}><Icon n="close" s={16} /></button></header>
  <div class="tabs"><Segmented label="Design Studio section" items={{ themes: 'Themes', colour: 'Colour', surface: 'Surface', layout: 'Layout', motion: 'Motion' } as Record<Tab, string>} value={tab} pick={(v) => (tab = v)} /></div>
  <div class="body scroll">
    {#if tab === 'themes'}
      <div class="tiles">{#each design.all as x (x.id)}<div class="tile"><button class="th" class:on={x.id === t.id} aria-pressed={x.id === t.id} aria-label="Use {x.name}" onclick={() => nav.change(() => design.use(x))}><Preview t={x} albums={good} /></button>
        {#if naming === x.id}<form onsubmit={(e) => { e.preventDefault(); design.rename(x.id, name); naming = null }}><!-- svelte-ignore a11y_autofocus --><input class="field" aria-label="Theme name" bind:value={name} autofocus onblur={() => { design.rename(x.id, name); naming = null }} /></form>
        {:else}<div class="tn"><span class="cut">{x.name}</span></div>{/if}
        <div class="ta">{#if sure === x.id}<button class="link" onclick={() => { design.remove(x.id); sure = null }}>Delete for good</button><button class="link" onclick={() => (sure = null)}>Keep</button>{:else}<button class="link" onclick={() => design.duplicate(x)}>Duplicate</button>{#if x.custom}<button class="link" onclick={() => { name = x.name; naming = x.id }}>Rename</button><button class="link" onclick={() => (sure = x.id)}>Delete</button>{/if}{/if}</div></div>{/each}</div>
      <button class="key text full" onclick={() => nav.go({ view: 'compare' })}><Icon n="compare" s={16} />Compare the four designs</button>
      <h3>Mix themes</h3><p class="dim">Take any part from another theme.</p>
      <div class="mix">{#each Object.entries(PARTS) as [k, n] (k)}<label><span>{n}</span><select class="field" value="" onchange={(e) => { const f = design.all.find((x) => x.id === e.currentTarget.value); if (f) nav.change(() => design.take(f, k as keyof typeof PARTS)); e.currentTarget.value = '' }}><option value="" disabled>Take from…</option>{#each design.all as x (x.id)}<option value={x.id}>{x.name}</option>{/each}</select></label>{/each}</div>
    {:else if tab === 'colour'}
      <div class="sw">{#each SWATCHES as s (s.name)}<button title={s.name} aria-label="Use {s.name} colours" onclick={() => (design.t.colors = { ...design.t.colors, ...s.colors })}>{#each ['bg', 'control', 'accent', 'text'] as const as c (c)}<i style:background={s.colors[c]}></i>{/each}</button>{/each}</div>
      <div class="cols">{#each COLOR_KEYS as c (c)}<label><span>{COLOR_LABEL[c]}</span><input class="field num hx" aria-label="{COLOR_LABEL[c]} hex value" value={t.colors[c]} maxlength="7" onchange={(e) => { const v = e.currentTarget.value.trim().toLowerCase(), h = v.startsWith('#') ? v : '#' + v; if (/^#[0-9a-f]{6}$/.test(h)) design.t.colors[c as ColorKey] = h; else e.currentTarget.value = t.colors[c] }} /><input type="color" aria-label="{COLOR_LABEL[c]} picker" bind:value={design.t.colors[c as ColorKey]} /></label>{/each}</div>
      {#each low as [n, a, b, m] (n)}<p class="warn">{n} has a contrast of {contrast(a, b).toFixed(1)}. Aim for {m} or more so it stays readable.</p>{/each}
      <label class="ck"><input type="checkbox" bind:checked={design.t.tint} /><span>Let the sleeve tint the room<small class="dim">Used sparingly, behind artwork only</small></span></label>
    {:else if tab === 'surface'}
      <Segmented label="Surface" items={{ body: 'Body', panel: 'Panels', control: 'Buttons' } as Record<Slot, string>} value={slot} pick={(v) => (slot = v)} />
      <div class="mats">{#each Object.entries(FINISHES) as [f, x] (f)}<button class:on={t.finish[slot] === f} aria-pressed={t.finish[slot] === f} onclick={() => setFinish(f as Finish)}><i style:background={chip(f as Finish)}></i><span>{x.name}</span></button>{/each}</div>
      <p class="dim">Each material brings its natural colour. Change the colour afterwards and the material stays.</p>
      <h3>Typography</h3><div class="opts">{#each Object.entries(TYPES) as [k, x] (k)}<button class:on={t.type === k} aria-pressed={t.type === k} onclick={() => (design.t.type = k as TypeSet)}><strong style:font-family={x.display} style:font-weight={x.weight} style:letter-spacing={x.track}>{x.name}</strong><span class="dim">{x.note}</span></button>{/each}</div>
    {:else if tab === 'layout'}
      <div class="opts">{#each Object.entries(LAYOUTS) as [k, x] (k)}<button class="lay" class:on={t.layout === k} aria-pressed={t.layout === k} onclick={() => nav.change(() => (design.t.layout = k as Layout))}><svg viewBox="0 0 48 32" aria-hidden="true">{#if k === 'minimal'}<path d="M16 4h16M4 28h40" /><rect x="18" y="9" width="12" height="12" />{:else if k === 'classic'}<path d="M4 7h40M12 7v23" /><rect x="22" y="10" width="10" height="9" /><path d="M16 23h26M16 27h26" />{:else if k === 'audiophile'}<path d="M9 3v18M4 21h40" /><circle cx="9" cy="26.500" r="3" /><path d="M16 26.500h26" />{:else if k === 'immersive'}<rect x="3" y="3" width="42" height="26" /><rect x="16" y="7" width="13" height="13" /><path d="M10 25h28" />{:else}<path d="M12 3v15M4 18h40M8 28v-4M13 28v-7M18 28v-3M23 28v-8M28 28v-5M33 28v-7M38 28v-3" />{/if}</svg><span><strong>{x.name}</strong><span class="dim">{x.note}</span></span></button>{/each}</div>
      <h3>Player details</h3>
      <label class="ln"><span>Now Playing</span><select class="field" bind:value={design.t.now}>{#each Object.entries(NOW) as [k, n] (k)}<option value={k as NowLayout}>{n}</option>{/each}</select></label>
      <label class="ln"><span>Progress bar</span><select class="field" bind:value={design.t.progress}>{#each Object.entries(PROGRESS) as [k, n] (k)}<option value={k}>{n}</option>{/each}</select></label>
      <label class="ln"><span>Meters</span><select class="field" bind:value={design.t.meter}>{#each Object.entries(METERS) as [k, n] (k)}<option value={k}>{n}</option>{/each}</select></label>
      <label class="ck"><input type="checkbox" bind:checked={design.t.reflections} /><span>Reflections under sleeves</span></label>
    {:else}
      {#if design.reduced}<p class="warn">Windows is set to show fewer animations, so these are paused.</p>{/if}
      <Segmented label="Overall motion" items={LEVELS as Record<Level, string>} value={t.motion.all} pick={(v) => (design.t.motion = { all: v })} />
      <p class="dim">Choosing an overall feel resets the individual ones below.</p>
      <div class="mix">{#each Object.entries(CHANNELS) as [c, n] (c)}<label><span>{n}</span><select class="field" value={other(c as Channel)} onchange={(e) => { const v = e.currentTarget.value; if (v) design.t.motion[c as Channel] = v as Level; else delete design.t.motion[c as Channel] }}><option value="">Same as overall</option>{#each Object.entries(LEVELS) as [k, l] (k)}<option value={k}>{l}</option>{/each}</select></label>{/each}</div>
    {/if}
  </div>
  <footer>{#if naming === 'new'}<form onsubmit={(e) => { e.preventDefault(); const x = design.saveNew(name); naming = null; say(`${x.name} saved`) }}><!-- svelte-ignore a11y_autofocus --><input class="field" placeholder="Theme name" aria-label="Theme name" bind:value={name} autofocus /><button class="key text">Save</button><button type="button" class="flat text" onclick={() => (naming = null)}>Cancel</button></form>
    {:else}<div class="ft">{#if t.custom && design.dirty}<button class="key text" onclick={() => { design.save(); say('Changes saved') }}>Save changes</button>{/if}<button class="key text" onclick={() => { name = t.custom ? t.name : `My ${t.name}`; naming = 'new' }}>Save as new</button><button class="flat text" disabled={!design.dirty} onclick={() => nav.change(() => design.reset())}>Reset</button><button class="flat text" onclick={exp}>Export</button><button class="flat text" onclick={imp}>Import</button></div>{/if}
    <p class="msg dim" role="status">{msg}</p></footer>
</div>
<style>
  .ds { height: 100%; display: flex; flex-direction: column; } header { display: flex; justify-content: space-between; padding: 18px 12px 12px 20px; } h2 { font-size: var(--x4); padding-bottom: 2px; } h3 { font-weight: 500; font-size: var(--x3); padding-top: 14px; } .tabs { padding: 0 16px 14px; } .tabs :global(.seg) { display: flex; } .tabs :global(button) { padding: 0 4px; }
  .body { flex: 1; min-height: 0; padding: 2px 9px 20px 20px; display: flex; flex-direction: column; gap: 12px; } .body > :global(*) { flex: none; }
  .tiles { display: grid; grid-template-columns: 1fr 1fr; gap: 16px 14px; } .tile { min-width: 0; } .th { display: block; width: 100%; height: 118px; border-radius: var(--r-m); overflow: hidden; box-shadow: 0 0 0 1px var(--line); } .th.on { box-shadow: 0 0 0 2px var(--bg2), 0 0 0 4px var(--accent); } .th :global(*) { pointer-events: none; } .tn { padding-top: 8px; } .ta { display: flex; gap: 12px; } .link { color: var(--ink2); font-size: var(--x1); } .link:hover { color: var(--ink); text-decoration: underline; text-underline-offset: 3px; } form { display: flex; gap: 6px; padding-top: 6px; } form .field { flex: 1; width: 100%; } .full { justify-content: center; }
  .mix, .cols { display: grid; gap: 8px; } .mix label, .ln { display: grid; grid-template-columns: 1fr 168px; align-items: center; gap: 10px; } .cols label { display: grid; grid-template-columns: 1fr 88px 36px; align-items: center; gap: 10px; } input[type=color] { width: 36px; height: 32px; padding: 0; border: 0; background: none; } input[type=color]::-webkit-color-swatch-wrapper { padding: 0; } input[type=color]::-webkit-color-swatch { border: 0; border-radius: var(--r-s); box-shadow: 0 0 0 1px var(--line); }
  .sw { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; } .sw button { display: flex; height: 36px; border-radius: var(--r-s); overflow: hidden; box-shadow: 0 0 0 1px var(--line); } .sw i { flex: 1; } .sw i:first-child { flex: 2; } .sw button:hover { box-shadow: 0 0 0 2px var(--accent); }
  .warn { padding: 10px 12px; border-radius: var(--r-s); background: var(--wash); box-shadow: inset 0 0 0 1px var(--line); } .ck { display: flex; gap: 10px; align-items: flex-start; padding-top: 4px; } .ck small { display: block; font-size: var(--x1); } .ck input { accent-color: var(--accent); width: 16px; height: 16px; margin: 1px 0 0; }
  .mats { display: grid; grid-template-columns: repeat(2, 1fr); gap: 10px; } .mats button { display: grid; gap: 6px; padding-bottom: 2px; } .mats i { display: block; height: 58px; border-radius: var(--r-s); box-shadow: 0 0 0 1px var(--line); } .mats .on i { box-shadow: 0 0 0 2px var(--bg2), 0 0 0 4px var(--accent); }
  .opts { display: grid; gap: 2px; margin: 0 -10px; } .opts button { display: grid; padding: 9px 10px; border-radius: var(--r-s); } .opts button:hover { background: var(--wash); } .opts .on { background: var(--wash); box-shadow: inset 0 0 0 1.500px var(--accent); } .opts strong { font-weight: 500; font-size: var(--x3); display: block; } .opts .lay { grid-template-columns: 48px 1fr; gap: 14px; align-items: center; } svg { width: 48px; fill: none; stroke: currentColor; stroke-width: 1.300; opacity: .8; }
  footer { padding: 12px 16px 8px; box-shadow: 0 -1px 0 var(--line); } .ft { display: flex; flex-wrap: wrap; gap: 6px; } .ft .flat { padding: 0 8px; } .msg { min-height: 1.500em; padding-top: 6px; font-size: var(--x1); }
</style>
