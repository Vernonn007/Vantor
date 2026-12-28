<script lang="ts">
  import { khz } from '../lib/api'
  import { lib } from '../lib/library.svelte'
  import { nav } from '../lib/nav.svelte'
  import { player } from '../lib/player.svelte'
  import Art from '../ui/Art.svelte'
  import Icon from '../ui/Icon.svelte'
  import Knob from '../ui/Knob.svelte'
  import Quality from '../ui/Quality.svelte'
  import Progress from '../ui/Progress.svelte'
  import Spectrum from '../ui/Spectrum.svelte'
  import Transport from '../ui/Transport.svelte'
  import Volume from '../ui/Volume.svelte'
  import Waveform from '../ui/Waveform.svelte'
  import { design } from '../lib/design.svelte'
  let { kind }: { kind: 'slim' | 'lcd' | 'faceplate' | 'plinth' } = $props()
  const t = $derived(player.track), here = $derived(nav.at.view === 'now')
  const open = () => (here ? (nav.stack.length ? nav.back() : nav.go({ view: 'flow' })) : nav.go({ view: 'now' }))
</script>
{#snippet art(s: number)}
  <button class="art" class:out={here && t} style:width="{s}px" aria-label={here ? 'Close Now Playing' : 'Open Now Playing'} title={here ? 'Close Now Playing' : 'Open Now Playing'} onclick={open}>{#if here && t}<i class="slot"></i>{:else}<Art id={t?.art} size={s > 100 ? 600 : 240} vt="now-art" fade={false} />{/if}<span><Icon n={here ? 'down' : 'full'} s={16} /></span></button>
{/snippet}
{#snippet words()}
  {#if t}{#key t.id}<div class="words"><button class="cut ti" onclick={open}>{t.title}</button><button class="cut dim" onclick={() => nav.go({ view: 'library', tab: 'albums', album: lib.albumOf.get(t.id)!.key })}>{t.artist}</button><span class="qs"><Quality {t} /></span></div>{/key}
  {:else}<div class="words"><span>Nothing playing</span><span class="dim">Pick a sleeve, or press play for everything</span></div>{/if}
{/snippet}
{#snippet extras()}
  {#if t}<button class="flat" class:on={t.fav} aria-pressed={t.fav} aria-label="Favourite" title="Favourite" onclick={() => lib.fav(t.id)}><Icon n={t.fav ? 'heartf' : 'heart'} /></button>{/if}
  <button class="flat" class:on={nav.queue} aria-pressed={nav.queue} aria-label="Queue" title="Queue" onclick={() => (nav.queue = !nav.queue)}><Icon n="queue" /></button>
{/snippet}

{#if kind === 'slim'}
  <div class="slim"><div class="l">{@render art(56)}{@render words()}{#if t}<span class="qw"><Quality {t} kind="stack" /></span>{/if}</div>
    <div class="c"><Transport size={44} /><Progress /></div>
    <div class="r">{@render extras()}<Knob size={52} /></div></div>
{:else if kind === 'lcd'}
  <div class="lcdbar"><Transport size={42} modes={false} /><Volume w={92} />
    <div class="lcd panel">{@render art(50)}<div class="mid">{@render words()}<Progress /></div>{#if t}<span class="qw"><Quality {t} kind="stack" /></span>{/if}<div class="col"><button class="flat" class:on={player.s.shuffle} aria-pressed={player.s.shuffle} aria-label="Shuffle" title="Shuffle" onclick={() => player.shuffle()}><Icon n="shuffle" s={15} /></button><button class="flat" class:on={player.s.repeat !== 'off'} aria-label="Repeat: {player.s.repeat}" title="Repeat: {player.s.repeat}" onclick={() => player.repeat()}><Icon n={player.s.repeat === 'one' ? 'one' : 'repeat'} s={15} /></button></div></div>
    <div class="r">{@render extras()}</div></div>
{:else if kind === 'faceplate'}
  <div class="face"><Knob size={92} /><Transport size={52} modes={false} />
    <div class="glass panel"><div class="top">{@render art(44)}{@render words()}<div class="fmt num">{#if t}<Quality {t} kind="line" />{/if}<span class="dim">{player.s.resampling ? `Output ${khz(player.s.output.rate)}, resampled` : player.s.output.rate ? `Output ${khz(player.s.output.rate)}` : 'No output'}</span></div><div class="mini"><Spectrum kind={design.t.meter === 'needle' ? 'bars' : design.t.meter} /></div></div><Waveform h={34} /></div>
    <div class="r2"><button class="flat" class:on={player.s.shuffle} aria-pressed={player.s.shuffle} aria-label="Shuffle" title="Shuffle" onclick={() => player.shuffle()}><Icon n="shuffle" /></button><button class="flat" class:on={player.s.repeat !== 'off'} aria-label="Repeat: {player.s.repeat}" title="Repeat: {player.s.repeat}" onclick={() => player.repeat()}><Icon n={player.s.repeat === 'one' ? 'one' : 'repeat'} /></button>{@render extras()}</div></div>
{:else}
  <div class="plinth panel"><div class="l">{@render art(64)}{@render words()}{#if t}<span class="qw"><Quality {t} kind="stack" /></span>{/if}</div><Transport size={48} /><div class="d"><Progress /></div><div class="r">{@render extras()}<Knob size={58} /></div></div>
{/if}
<style>
  .art { position: relative; flex: none; display: block; } .art :global(.art) { box-shadow: 0 0 0 1px rgba(0,0,0,.3), 0 3px 8px rgba(0,0,0,.3); } .art span { position: absolute; inset: 0; display: grid; place-items: center; background: rgba(0,0,0,.5); color: #fff; opacity: 0; transition: opacity 100ms; border-radius: var(--r-art); } .art:hover span, .art:focus-visible span { opacity: 1; }
  /* On Now Playing the sleeve has left the bar for the page. Its place stays, and sends it back. */
  .slot { display: block; aspect-ratio: 1; border-radius: var(--r-art); background: var(--well); box-shadow: var(--well-edge); } .out span { background: none; color: var(--ink2); opacity: 1; } .out:hover span { color: var(--ink); }
  .words { display: grid; min-width: 0; justify-items: start; animation: w calc(var(--d-artwork) * .6) var(--out); } .words > * { max-width: 100%; } .words .ti { font-size: var(--x3); font-weight: 500; } .words button:hover { text-decoration: underline; text-underline-offset: 3px; text-decoration-thickness: 1px; } @keyframes w { from { opacity: 0; transform: translateY(6px); } }
  /* Beside the title where there is room, under the artist where there is not. */
  .qw { margin-left: 6px; } .qs { display: none; } .l .words { flex: 0 1 auto; }
  .slim { display: grid; grid-template-columns: minmax(180px, 1fr) minmax(320px, 1.7fr) minmax(200px, 1fr); gap: 24px; align-items: center; height: 96px; padding: 0 24px; }
  .l { display: flex; align-items: center; gap: 14px; min-width: 0; } .c { display: grid; justify-items: center; gap: 4px; } .r { display: flex; align-items: center; justify-content: flex-end; gap: 6px; } .r :global(.knob) { margin-left: 10px; }
  .lcdbar { flex: 1; display: grid; grid-template-columns: auto auto minmax(240px, 1fr) auto; gap: 20px; align-items: center; min-width: 0; }
  .lcd { display: flex; align-items: center; gap: 12px; height: 66px; padding: 0 6px 0 8px; border-radius: var(--r-m); box-shadow: inset 0 1px 3px rgba(0,0,0,.3), inset 0 0 0 1px rgba(0,0,0,.14), 0 1px 0 rgba(255,255,255,.45); } .mid { flex: 1; min-width: 0; display: grid; } .mid .words { grid-template-columns: auto minmax(0, 1fr); gap: 8px; align-items: baseline; justify-content: start; } .mid .words .ti { font-size: var(--x2); } .mid :global(.wrap) { height: 24px; } .mid :global(.dial) { height: 24px; } .mid :global(.dial .rail i) { height: 22px; margin-top: -11px; } .col { display: grid; } .col .flat { height: 28px; }
  .face { display: grid; grid-template-columns: auto auto minmax(0, 1fr) auto; gap: 26px; align-items: center; height: 140px; padding: 0 26px; }
  .glass { height: 112px; padding: 9px 14px 10px 10px; border-radius: var(--r-m); box-shadow: var(--panel-edge); display: grid; align-content: space-between; min-width: 0; } .top { display: flex; align-items: center; gap: 12px; min-width: 0; } .top .words { flex: 1; } .fmt { display: grid; text-align: right; font-size: var(--x1); white-space: pre; } .mini { width: 150px; height: 40px; flex: none; }
  .r2 { display: grid; grid-template-columns: repeat(3, auto); gap: 4px; }
  .plinth { display: grid; grid-template-columns: minmax(170px, .9fr) auto minmax(220px, 1.4fr) auto; gap: 28px; align-items: center; height: 100px; padding: 0 28px; box-shadow: var(--panel-edge); }
  @media (max-width: 1080px) { .mini { display: none; } .face { gap: 16px; padding: 0 16px; } .plinth { gap: 16px; padding: 0 16px; } .lcdbar { gap: 12px; grid-template-columns: auto auto minmax(200px, 1fr) auto; } .slim { gap: 14px; padding: 0 16px; } }
  @media (max-width: 1180px) { .l .qw { display: none; } .l .qs { display: block; } }
  /* The small display has one line, and there the quality takes the artist's place. */
  @media (max-width: 1080px) { .lcd .qw, .mid .words .dim { display: none; } .mid .qs { display: block; } .mid .words { grid-template-columns: minmax(0, auto) auto; } }
  @media (max-width: 900px) { .fmt { display: none; } .top .qs { display: block; } }
</style>
