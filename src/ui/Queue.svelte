<script lang="ts">
  import { flip } from 'svelte/animate'
  import { fly } from 'svelte/transition'
  import { cubicOut } from 'svelte/easing'
  import { span, time } from '../lib/api'
  import { design } from '../lib/design.svelte'
  import { lib } from '../lib/library.svelte'
  import { player } from '../lib/player.svelte'
  import Art from './Art.svelte'
  import Icon from './Icon.svelte'
  import Quality from './Quality.svelte'
  const LIMIT = 80
  const next = $derived(player.s.queue.slice(player.s.index + 1)), shown = $derived(next.filter((q) => lib.byId.has(q.id)).slice(0, LIMIT))
  const left = $derived(next.reduce((n, q) => n + (lib.byId.get(q.id)?.duration ?? 0), 0))
  const d = $derived(design.ms('nav', 300))
  let lift = $state<number | null>(null)
  function grab(e: PointerEvent, uid: number) {
    e.preventDefault(); lift = uid
    const mv = (ev: PointerEvent) => { const row = document.elementsFromPoint(ev.clientX, ev.clientY).map((x) => (x as HTMLElement).closest<HTMLElement>('[data-uid]')).find(Boolean); if (!row || +row.dataset.uid! === uid) return; const to = player.s.queue.findIndex((q) => q.uid === +row.dataset.uid!); if (to > player.s.index && !busy) { busy = true; player.cmd('move', { uid, to }); setTimeout(() => (busy = false), 120) } }
    const up = () => { lift = null; removeEventListener('pointermove', mv); removeEventListener('pointerup', up) }
    addEventListener('pointermove', mv); addEventListener('pointerup', up)
  }
  let busy = false
  const nudge = (e: KeyboardEvent, uid: number) => { const k = { ArrowUp: -1, ArrowDown: 1 }[e.key]; if (!k) return; e.preventDefault(); const i = player.s.queue.findIndex((q) => q.uid === uid); if (i + k > player.s.index && i + k < player.s.queue.length) player.cmd('move', { uid, to: i + k }) }
</script>
<section class="q" aria-label="Queue">
  <header><div><h2 class="display">Up next</h2><p class="dim">{next.length ? `${next.length} tracks, ${span(left)}` : 'Nothing after this track'}</p></div>{#if next.length}<button class="flat text" onclick={() => player.cmd('clear')}>Clear</button>{/if}</header>
  <ol class="scroll">
    {#each shown as q (q.uid)}{@const t = lib.byId.get(q.id)!}
      <li data-uid={q.uid} class:lift={lift === q.uid} animate:flip={{ duration: d, easing: cubicOut }} out:fly={{ x: 40, duration: d * 0.6 }}>
        <button class="go" onclick={() => player.cmd('jump', { uid: q.uid })}><div class="a"><Art id={t.art} size={240} /></div><div class="cut"><div class="cut">{t.title}</div><div class="dim cut">{t.artist}</div><div class="cut"><Quality {t} /></div></div><span class="num dim">{time(t.duration)}</span></button>
        <button class="flat" aria-label="Remove {t.title} from the queue" onclick={() => player.cmd('remove', { uid: q.uid })}><Icon n="close" s={14} /></button>
        <button class="flat grip" aria-label="Move {t.title}. Use the up and down arrow keys." onpointerdown={(e) => grab(e, q.uid)} onkeydown={(e) => nudge(e, q.uid)}><Icon n="grip" s={16} /></button>
      </li>
    {:else}<li class="empty dim">Right-click any track or album and choose “Add to queue”.</li>{/each}
    {#if next.length > LIMIT}<li class="empty dim">and {next.length - LIMIT} more</li>{/if}
  </ol>
</section>
<style>
  .q { display: flex; flex-direction: column; height: 100%; min-height: 0; } header { display: flex; justify-content: space-between; align-items: flex-start; padding: 20px 14px 14px 20px; } h2 { font-size: var(--x4); padding-bottom: 3px; }
  ol { flex: 1; min-height: 0; padding: 0 4px 16px 12px; } li { display: flex; align-items: center; border-radius: var(--r-s); } li:hover { background: var(--wash); } li.lift { background: var(--wash); box-shadow: 0 0 0 1px var(--line); }
  .go { flex: 1; min-width: 0; display: grid; grid-template-columns: 38px 1fr auto; gap: 11px; align-items: center; padding: 6px 4px 6px 8px; } li .flat { opacity: 0; min-width: 26px; } li:hover .flat, li .flat:focus-visible { opacity: 1; } .grip { cursor: grab; touch-action: none; } .empty { padding: 12px 8px; } .empty:hover { background: none; }
</style>
