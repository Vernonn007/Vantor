<script lang="ts">
  import { onMount } from 'svelte'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { invoke, listen } from '../lib/api'
  import { textures } from '../lib/textures'
  import { PRESETS, styleOf } from '../lib/theme'
  import { drawWheel, PAD, wheelLook } from '../lib/wheel'
  import Icon from '../ui/Icon.svelte'
  type Info = { mode: 'install' | 'update' | 'same' | 'older' | 'remove'; version: string; installed: string | null; dir: string; start: boolean; desktop: boolean; running: boolean }
  const win = getCurrentWindow(), T = PRESETS.find((t) => t.id === 'obsidian')!, look = wheelLook(T), D = 292, R = 158, LEN = 2 * Math.PI * R
  let cv: HTMLCanvasElement, go = $state<HTMLButtonElement>()
  let i = $state<Info | null>(null), start = $state(true), desktop = $state(true), library = $state(false), at = $state(0), step = $state<'ask' | 'busy' | 'done'>('ask'), problem = $state('')
  const removing = $derived(i?.mode === 'remove'), had = $derived(!!i?.installed && !removing)
  const say = $derived.by(() => {
    if (!i) return { h: '', p: '', b: '' }
    const v = i.version
    if (step === 'done') return removing ? { h: 'VANTOR is removed', p: library ? 'Its library, playlists and settings are gone too. Your music files are where they were.' : 'Your library, playlists and settings are kept in case you come back. Your music files are where they were.', b: 'Close' }
      : { h: had ? `VANTOR ${v} is ready` : 'VANTOR is ready', p: had ? 'Your library, playlists and settings are as you left them.' : 'It will read your Music folder the first time it opens.', b: 'Open VANTOR' }
    switch (i.mode) {
      case 'install': return { h: 'Install VANTOR', p: `Version ${v}. It installs just for you, so Windows will not ask for an administrator.`, b: 'Install' }
      case 'update': return { h: 'Update VANTOR', p: `From ${i.installed} to ${v}. Your library, playlists and settings stay as they are.`, b: 'Update' }
      case 'same': return { h: 'Already installed', p: `You have version ${v}. Installing it again replaces the program and keeps your library.`, b: 'Install again' }
      case 'older': return { h: 'This is an older version', p: `You have ${i.installed}, and this file is ${v}. Your library stays either way.`, b: `Go back to ${v}` }
      default: return { h: 'Remove VANTOR', p: 'This removes the program and its shortcuts. Your music files are not touched.', b: 'Remove' }
    }
  })
  async function look_() { if (step === 'ask') i = await invoke<Info>('setup_info') }
  async function run() {
    if (step === 'done') { if (removing) return win.close(); try { await invoke('setup_open') } catch (e) { problem = String(e) } return }
    step = 'busy'; problem = ''; at = 0
    try { if (removing) await invoke('setup_remove', { library }); else await invoke('setup_install', { start, desktop }); at = 1; step = 'done' }
    catch (e) { problem = String(e); at = 0; step = 'ask'; await look_() }
  }
  onMount(() => {
    document.documentElement.setAttribute('style', styleOf(T)); textures()
    drawWheel(cv, look, T.colors.surround, Math.round(D * PAD * Math.max(1, devicePixelRatio)))
    void listen<number>('setup', (e) => (at = e.payload))
    ;(async () => { try { await look_(); start = i!.start; desktop = i!.desktop } catch (e) { problem = String(e) } requestAnimationFrame(() => requestAnimationFrame(async () => { await win.show(); await win.setFocus(); go?.focus({ preventScroll: true }) })) })()
    // Someone may close VANTOR themselves before continuing.
    addEventListener('focus', () => void look_())
  })
</script>
<svelte:window onkeydown={(e) => { if (e.key === 'Escape' && step !== 'busy') void win.close() }} />
<main>
  <header data-tauri-drag-region><span class="display mark" data-tauri-drag-region>VANTOR</span>
    <span class="wb"><button aria-label="Minimise" onclick={() => win.minimize()}><Icon n="min" s={14} /></button><button class="x" aria-label="Close" disabled={step === 'busy'} onclick={() => win.close()}><Icon n="close" s={14} /></button></span></header>
  <div class="body" data-tauri-drag-region>
    <div class="wheel" style:--d="{D}px" style:--hi={look.hubInk} aria-hidden="true">
      <canvas bind:this={cv}></canvas>
      <svg viewBox="-170 -170 340 340"><circle r={R} class="groove" /><circle r={R} class="arc" stroke-dasharray="{LEN * at} {LEN}" transform="rotate(-90)" style:opacity={at ? 1 : 0} /></svg>
      <span class="hub num">{#if step === 'busy' && !removing}{Math.round(at * 100)}{:else if step === 'done'}<Icon n="check" s={30} />{/if}</span>
    </div>
    <div class="side" data-tauri-drag-region>
      <h1 class="display">{say.h}</h1>
      <p class="dim" role="status">{say.p}</p>
      {#if i && step !== 'done'}
        {#if removing}<label><input type="checkbox" bind:checked={library} disabled={step === 'busy'} /><i><Icon n="check" s={12} /></i><span>Also delete my library, playlists and settings{#if library}<small>This cannot be undone.</small>{/if}</span></label>
        {:else}<label><input type="checkbox" bind:checked={desktop} disabled={step === 'busy'} /><i><Icon n="check" s={12} /></i><span>Shortcut on the desktop</span></label>
          <label><input type="checkbox" bind:checked={start} disabled={step === 'busy'} /><i><Icon n="check" s={12} /></i><span>Shortcut in the Start menu</span></label>{/if}
      {/if}
      {#if problem}<p class="bad" role="alert">{problem}</p>{:else if i?.running && step === 'ask'}<p class="note">VANTOR is open. It will close first, which stops the music.</p>{/if}
    </div>
  </div>
  <footer><span class="cut dim">{i && !(removing && step === 'done') ? i.dir : ''}</span>
    <span class="acts">{#if step === 'ask' || (step === 'done' && !removing)}<button class="flat text" onclick={() => win.close()}>{step === 'done' ? 'Close' : 'Cancel'}</button>{/if}
      <button class="key text big" bind:this={go} disabled={!i || step === 'busy'} onclick={run}>{step === 'busy' ? (removing ? 'Removing' : 'Installing') : say.b}</button></span></footer>
</main>
<style>
  main { height: 100%; display: grid; grid-template: 44px 1fr 84px / minmax(0, 1fr); background: radial-gradient(70% 90% at 27% 40%, #15140f, transparent 70%), #050505; box-shadow: inset 0 0 0 1px rgba(255,255,255,.07); }
  header { display: flex; justify-content: space-between; padding-left: 24px; align-items: center; } .mark { font-size: 19px; letter-spacing: 0; }
  .wb { display: flex; align-self: flex-start; } .wb button { width: 42px; height: 32px; display: grid; place-items: center; color: var(--ink2); } .wb button:hover { background: var(--wash); color: var(--ink); } .wb .x:hover { background: #c42b1c; color: #fff; } .wb button:disabled { opacity: .35; pointer-events: none; }
  .body { display: grid; grid-template-columns: 340px 1fr; gap: 44px; padding: 0 44px 0 36px; align-items: center; overflow: hidden; }
  .wheel { position: relative; width: var(--d); height: var(--d); margin: 0 auto; pointer-events: none; } canvas { position: absolute; inset: -3%; width: 106%; height: 106%; }
  svg { position: absolute; left: 50%; top: 50%; width: 340px; height: 340px; transform: translate(-50%, -50%); fill: none; } .groove { stroke: rgba(255,255,255,.06); stroke-width: 2; } .arc { stroke: var(--accent); stroke-width: 2.5; stroke-linecap: round; transition: stroke-dasharray 380ms var(--out), opacity 120ms; }
  .hub { position: absolute; inset: 31%; display: grid; place-items: center; color: var(--hi); font-size: 28px; }
  .side { display: grid; gap: 14px; justify-items: start; } h1 { font-size: 32px; line-height: 1.12; } .side p { font-size: 15px; line-height: 1.5; max-width: 38ch; } .side p + label { margin-top: 8px; }
  label { display: flex; align-items: flex-start; gap: 12px; font-size: 14px; line-height: 20px; position: relative; } label input { position: absolute; opacity: 0; width: 20px; height: 20px; margin: 0; }
  label i { width: 20px; height: 20px; flex: none; display: grid; place-items: center; border-radius: 5px; background: var(--well); box-shadow: var(--well-edge); color: transparent; transition: background 90ms; } input:checked + i { background: var(--accent); color: #14110a; } input:focus-visible + i { outline: 2px solid var(--accent); outline-offset: 2px; } small { display: block; font-size: 13px; color: #e39a86; }
  .note { color: var(--accent); } .bad { color: #e39a86; }
  footer { display: flex; align-items: center; justify-content: space-between; gap: 24px; padding: 0 28px; background: var(--plinth); box-shadow: inset 0 1px 0 rgba(255,255,255,.08), inset 0 0 0 1px rgba(255,255,255,.05); } footer .cut { min-width: 0; font-size: 13px; } .acts { display: flex; gap: 10px; flex: none; }
  .big { height: 40px !important; padding: 0 26px !important; font-size: 15px; min-width: 128px; justify-content: center; color: #171309 !important; background: linear-gradient(180deg, #ecd3a0, #d0aa76 48%, #b38d58) !important; box-shadow: inset 0 1px 0 rgba(255,255,255,.55), inset 0 -1px 0 rgba(0,0,0,.25), 0 0 0 1px #0b0905, 0 2px 6px rgba(0,0,0,.5) !important; } .big:disabled { opacity: .55; } .acts .flat { height: 40px; padding: 0 16px; font-size: 14px; }
</style>
