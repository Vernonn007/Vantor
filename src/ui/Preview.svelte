<script lang="ts">
  import { artUrl, type Album } from '../lib/api'
  import { styleOf, type Theme } from '../lib/theme'
  import { player } from '../lib/player.svelte'
  import Icon from './Icon.svelte'
  import Knob from './Knob.svelte'
  import Progress from './Progress.svelte'
  /** A small working model of the player wearing one theme: real tokens, real finishes, real sleeves. */
  let { t, albums, big = false }: { t: Theme; albums: Album[]; big?: boolean } = $props()
  let i = $state(2)
  const a = $derived(albums[i]), mine = $derived(!!a && a.tracks.some((x) => x.id === player.track?.id)), play = $derived(mine && player.s.playing)
  const toggle = () => { if (mine) player.toggle(); else if (a) player.play(a.tracks.map((x) => x.id)) }
</script>
<div class="pv {t.layout}" class:big style={styleOf(t)}>
  {#if t.layout === 'immersive' && a}<img class="wall" src={artUrl(a.art, 240)} alt="" />{/if}
  <div class="st" class:clear={t.layout === 'immersive'}>
    <div class="fl">{#each albums as x, j (x.key)}{@const d = j - i}<svelte:element this={big ? 'button' : 'span'} class="slv" role={big ? 'button' : undefined} aria-label={big ? `Bring ${x.title} forward` : undefined} style:transform="translateX({Math.sign(d) * (d ? 74 : 0) + (Math.abs(d) > 1 ? Math.sign(d) * (Math.abs(d) - 1) * 26 : 0)}%) translateZ({d ? -90 : 0}px) rotateY({-Math.sign(d) * 58}deg)" style:z-index={9 - Math.abs(d)} onclick={big ? () => (i = j) : undefined}><img src={artUrl(x.art, big ? 600 : 240)} alt="" />{#if t.reflections}<span class="rf"><img src={artUrl(x.art, 240)} alt="" /></span>{/if}</svelte:element>{/each}</div>
    {#if big && a}{#key i}<p class="cap"><span class="display">{a.title}</span><span class="sub">{a.artist}</span></p>{/key}{/if}
  </div>
  {#if !big}<div class="sm" class:pan={t.layout === 'immersive'}><i class="k1"></i><i class="k2 key"></i><i class="ln"></i></div>{/if}
  {#if big}<div class="ct" class:pan={t.layout === 'immersive'}><Knob size={56} />
    <div class="tr"><button class="key" aria-label="Previous sleeve" onclick={() => (i = Math.max(0, i - 1))}><Icon n="prev" s={16} /></button><button class="key m" aria-label={play ? 'Pause' : `Play ${a?.title ?? ''}`} onclick={toggle}><Icon n={play ? 'pause' : 'play'} s={20} /></button><button class="key" aria-label="Next sleeve" onclick={() => (i = Math.min(albums.length - 1, i + 1))}><Icon n="next" s={16} /></button></div>
    <Progress times={false} kind={t.progress} /></div>{/if}
</div>
<style>
  .pv { position: relative; height: 100%; width: 100%; overflow: hidden; background: var(--body); color: var(--ink); font-family: var(--f-text); display: flex; flex-direction: column; isolation: isolate; }
  .wall { position: absolute; inset: -20%; width: 140%; height: 140%; object-fit: cover; filter: blur(40px) brightness(.5) saturate(1.2); opacity: .55; z-index: -1; }
  .st { flex: 1; min-height: 0; background: var(--surround); position: relative; display: flex; flex-direction: column; container-type: size; color: var(--s-ink); } .clear { background: none; color: var(--ink); } .audiophile .st { margin: 7px 7px 0; border-radius: 4px; box-shadow: var(--panel-edge); overflow: hidden; } .big.audiophile .st { margin: 16px 16px 0; } .classic .st { margin-top: 9px; } .big.classic .st { margin-top: 0; }
  .fl { position: relative; flex: 1; perspective: 700px; } .fl .slv { position: absolute; left: 50%; top: 14%; width: min(70cqh, 40cqw); aspect-ratio: 1; margin-left: calc(min(70cqh, 40cqw) / -2); transition: transform 520ms var(--out); } .fl .slv > img { width: 100%; height: 100%; object-fit: cover; border-radius: var(--r-art); display: block; box-shadow: 0 10px 22px -10px rgba(0,0,0,var(--shadow)); } .big .fl .slv { width: min(62cqh, 34cqw); margin-left: calc(min(62cqh, 34cqw) / -2); top: 7%; }
    .rf { position: absolute; left: 0; right: 0; top: calc(100% + 1px); height: 34%; overflow: hidden; mask-image: linear-gradient(rgba(0,0,0,.28), transparent); } .rf img { width: 100%; aspect-ratio: 1; transform: scaleY(-1); object-fit: cover; }
  .big .rf { height: 13%; }
  .cap { position: absolute; left: 24px; right: 24px; bottom: 9px; display: grid; justify-items: center; gap: 0; text-align: center; animation: c 320ms var(--out); } @keyframes c { from { opacity: 0; transform: translateY(5px); } } .cap .display { font-size: calc(var(--x4) * .9); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-bottom: 2px; } .sub { color: var(--s-ink2); }
  .ct { display: flex; align-items: center; gap: 22px; height: 78px; padding: 0 24px; flex: none; } .pan { background: var(--panel); box-shadow: var(--panel-edge); --line: var(--p-line); --accent: var(--p-accent); }
  .sm { display: flex; align-items: center; gap: 7px; height: 30px; padding: 0 10px; flex: none; } .k1 { width: 18px; height: 18px; border-radius: 50%; background: var(--knob); box-shadow: 0 0 0 1px rgba(0,0,0,.4), 0 2px 3px rgba(0,0,0,.35); } .k2 { width: 14px; height: 14px; border-radius: 50%; } .ln { flex: 1; height: 2px; background: linear-gradient(90deg, var(--accent) 40%, var(--line) 0); }
  .tr { display: flex; gap: 10px; align-items: center; } .tr .key { width: 36px; height: 36px; border-radius: 50%; } .tr .m { width: 46px; height: 46px; }
  @media (prefers-reduced-motion: reduce) { .fl .slv, .cap { transition: none; animation: none; } }
</style>
