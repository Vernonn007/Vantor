<script lang="ts">
  import { quality, artFor, artUrl, plural, span, time, type Album, type Track } from '../lib/api'
  import { lib } from '../lib/library.svelte'
  import { player } from '../lib/player.svelte'
  import { drag } from '../ui/slide'
  import Art from '../ui/Art.svelte'
  import Icon from '../ui/Icon.svelte'
  import Songs from '../ui/Songs.svelte'
  import Tile from '../ui/Tile.svelte'
  import Empty from './Empty.svelte'
  // Moods sit on one dial, ordered by measured energy. Tempo narrows each one.
  const MOODS = [
    { n: 'Sleep', e: 0.16, bpm: [55, 105], say: 'the quietest, slowest tracks' }, { n: 'Chill', e: 0.38, bpm: [60, 118], say: 'easy tempo, soft edges' }, { n: 'Focus', e: 0.55, bpm: [70, 135], say: 'steady and even, nothing sudden' },
    { n: 'Party', e: 0.76, bpm: [95, 132], say: 'loud, with a tempo you can dance to' }, { n: 'Workout', e: 0.9, bpm: [118, 190], say: 'the hardest, fastest tracks' },
  ]
  let i = $state(1), hold = $state<number | null>(null)
  const m = $derived(MOODS[i]), measured = $derived(lib.tracks.filter((t) => t.energy != null && t.duration > 60))
  // Rank within this library, so the dial works for a quiet collection as well as a loud one.
  const rank = $derived.by(() => { const s = [...measured].sort((a, b) => a.energy! - b.energy!), r = new Map<number, number>(); s.forEach((t, j) => r.set(t.id, j / Math.max(1, s.length - 1))); return r })
  const picks = $derived.by(() => measured.map((t) => { const b = t.bpm ?? 0, off = b < m.bpm[0] ? m.bpm[0] - b : b > m.bpm[1] ? b - m.bpm[1] : 0; return { t, d: Math.abs(rank.get(t.id)! - m.e) + off / 60 } }).sort((a, b) => a.d - b.d).slice(0, Math.min(60, Math.ceil(measured.length / 3))).map((x) => x.t))
  const X = (j: number) => 8 + j * 21
  const tune = (f: number, done: boolean) => { hold = f * 100; let b = 0; MOODS.forEach((_, j) => { if (Math.abs(X(j) - f * 100) < Math.abs(X(b) - f * 100)) b = j }); i = b; if (done) hold = null }
  const start = () => { const q = [...picks]; for (let j = q.length - 1; j > 0; j--) { const r = Math.floor(Math.random() * (j + 1)); [q[j], q[r]] = [q[r], q[j]] } player.play(q.map((t) => t.id)) }
  const fan = $derived.by(() => { const s = new Set<string>(), o: Track[] = []; for (const t of picks) if (t.art && !s.has(t.art)) { s.add(t.art); o.push(t); if (o.length === 5) break } return o })
  const uniq = (ts: (Track | undefined)[]) => { const s = new Set<Album>(); for (const t of ts) if (t) s.add(lib.albumOf.get(t.id)!); return [...s].slice(0, 12) }
  const recent = $derived(uniq(lib.history.map(([id]) => lib.byId.get(id)))), added = $derived([...lib.albums].sort((a, b) => b.added - a.added).slice(0, 12)), favs = $derived(lib.tracks.filter((t) => t.fav))
  const top = $derived.by(() => { const c = new Map<string, number>(); for (const t of lib.tracks) if (t.plays) c.set(t.albumArtist, (c.get(t.albumArtist) ?? 0) + t.plays); return [...c].sort((a, b) => b[1] - a[1]) })
  // Recommendations: unplayed albums closest in measured energy and tempo to the latest listening, or by the same artist.
  const seed = $derived(lib.history.length ? lib.byId.get(lib.history[0][0]) : undefined)
  const like = $derived.by(() => {
    if (!seed) return []
    const own = lib.albumOf.get(seed.id)!
    return lib.albums.filter((a) => a !== own && a.tracks.every((t) => !t.plays)).map((a) => { const t = a.tracks.find((x) => x.energy != null); return { a, d: a.tracks.some((x) => x.albumArtist === seed.albumArtist) ? -1 : t && seed.energy != null ? Math.abs(t.energy! - seed.energy) * 2 + Math.abs((t.bpm ?? 0) - (seed.bpm ?? 0)) / 50 : 9 } }).sort((x, y) => x.d - y.d).slice(0, 12).map((x) => x.a)
  })
  const heard = $derived(lib.history.reduce((n, [id]) => n + (lib.byId.get(id)?.duration ?? 0), 0)), hires = $derived(lib.tracks.filter((t) => quality(t).hi).length)
  const when = (s: number) => { const d = (Date.now() / 1000 - s) / 60; return d < 1 ? 'just now' : d < 60 ? `${Math.round(d)} min ago` : d < 1440 ? `${Math.round(d / 60)} h ago` : new Date(s * 1000).toLocaleDateString() }
</script>
{#if !lib.tracks.length}<Empty />{:else}
<div class="di scroll">
  <section class="radio">
    <div class="rt"><h1 class="display">Mood Radio</h1>{#key i}<p class="say">{m.n}: {m.say}.</p>{/key}
      <div class="dial" role="slider" tabindex="0" aria-label="Mood" aria-valuemin="0" aria-valuemax="4" aria-valuenow={i} aria-valuetext={m.n} use:drag={{ move: tune }} onkeydown={(e) => { const d = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (d) { e.preventDefault(); e.stopPropagation(); i = Math.min(4, Math.max(0, i + d)) } }}>
        <div class="ticks"></div>{#each MOODS as x, j (x.n)}<span class:on={j === i} style:left="{X(j)}%">{x.n}</span>{/each}<i class:free={hold != null} style:transform="translateX({hold ?? X(i)}%)"><b></b></i></div>
      <div class="go"><button class="key text" disabled={!picks.length} onclick={start}><Icon n="play" s={14} />Play {m.n.toLowerCase()}</button><span class="dim">{measured.length < lib.tracks.length * 0.95 ? `Measuring your music: ${lib.measured} of ${lib.tracks.length} done` : `${plural(picks.length, 'track')} chosen by measured loudness, attack and tempo`}</span></div></div>
    <div class="fan" aria-hidden="true">{#each fan as t, j (j)}<div style:--j={j - 2}>{#key t.art}<img src={artUrl(t.art, artFor(218))} alt="" />{/key}</div>{/each}</div>
  </section>
  {#snippet shelf(name: string, l: Album[])}<section><h2 class="display">{name}</h2><div class="shelf">{#each l as a (a.key)}<div><Tile {a} /></div>{/each}</div></section>{/snippet}
  <!-- A shelf with two sleeves on it looks abandoned, so it leads only once it is filled. -->
  {#if recent.length > 4}{@render shelf('Recently played', recent)}{/if}
  {@render shelf('Recently added', added)}
  {#if recent.length && recent.length <= 4}{@render shelf('Recently played', recent)}{/if}
  {#if seed && like.length}{@render shelf(`Unplayed, and close to ${seed.title}`, like)}{/if}
  <section class="two"><div><h2 class="display">Favourites</h2>{#if favs.length}<Songs tracks={favs.slice(0, 8)} numbers plain />{:else}<p class="dim">Tap the heart on any track and it will be kept here.</p>{/if}</div>
    <div><h2 class="display">Listening history</h2>{#if lib.history.length}<ul>{#each lib.history.slice(0, 8) as [id, at], j (j)}{@const t = lib.byId.get(id)}{#if t}<li><button onclick={() => player.play([id])}><span class="sm"><Art id={t.art} size={240} /></span><span class="cut">{t.title}<span class="dim">, {t.artist}</span></span><span class="dim num">{when(at)}</span></button></li>{/if}{/each}</ul>{:else}<p class="dim">Tracks appear here after 20 seconds of playing.</p>{/if}</div></section>
  <section><h2 class="display">Your library in numbers</h2><dl><div><dt>Music</dt><dd class="num">{span(lib.total)}</dd></div><div><dt>Hi-Res Lossless</dt><dd class="num">{hires} of {lib.tracks.length}</dd></div><div><dt>Tracks played</dt><dd class="num">{lib.history.length}</dd></div><div><dt>Time listened</dt><dd class="num">{span(heard)}</dd></div>{#if top[0]}<div><dt>Most played artist</dt><dd>{top[0][0]}</dd></div>{/if}</dl></section>
</div>{/if}
<style>
  .di { height: 100%; padding: 24px 29px 48px 40px; display: flex; flex-direction: column; gap: 42px; } section { min-width: 0; flex: none; } h2 { font-size: var(--x4); padding-bottom: 16px; }
  .radio { display: grid; grid-template-columns: minmax(380px, 1.1fr) minmax(300px, 1fr); gap: 40px; align-items: center; min-height: 320px; } h1 { font-size: var(--x6); } .say { font-size: var(--x3); color: var(--ink2); padding: 8px 0 24px; animation: s calc(var(--d-nav) * .7) var(--out); } @keyframes s { from { opacity: 0; transform: translateX(8px); } }
  .dial { position: relative; height: 74px; border-radius: var(--r-m); background: var(--panel); box-shadow: var(--panel-edge); color: var(--p-ink2); touch-action: none; overflow: hidden; } .ticks { position: absolute; left: 0; right: 0; bottom: 12px; height: 14px; background: repeating-linear-gradient(90deg, var(--p-ink2) 0 1px, transparent 1px 5.250%) 8% 0/100% 14px, repeating-linear-gradient(90deg, var(--p-line) 0 1px, transparent 1px 1.050%) 8% 100%/100% 7px no-repeat; opacity: .8; } .dial span { position: absolute; top: 14px; transform: translateX(-50%); transition: color 150ms; } .dial .on { color: var(--p-ink); }
  .dial i { position: absolute; inset: 0; transition: transform calc(var(--d-nav) * .9) var(--out); pointer-events: none; } .dial i.free { transition: none; } .dial b { position: absolute; left: -1px; top: 38px; bottom: 6px; width: 2px; background: var(--p-accent); }
  .go { display: flex; align-items: center; gap: 16px; padding-top: 20px; }
  .fan { position: relative; height: 290px; perspective: 1100px; } .fan div { position: absolute; left: 50%; top: 50%; width: 218px; height: 218px; margin: -109px; z-index: calc(5 - max(var(--j), -1 * var(--j))); transform: translateX(calc(var(--j) * 62px)) translateZ(calc(max(var(--j), -1 * var(--j)) * -90px)) rotateY(calc(var(--j) * -14deg)); box-shadow: 0 0 0 1px rgba(0,0,0,.25), 0 20px 34px -16px rgba(0,0,0,var(--shadow)); border-radius: var(--r-art); overflow: hidden; background: var(--surround); } .fan img { width: 100%; height: 100%; object-fit: cover; display: block; animation: f calc(var(--d-artwork) * .8) var(--std); } @keyframes f { from { opacity: 0; } }
  .shelf { display: grid; grid-auto-flow: column; grid-auto-columns: 158px; gap: 20px; overflow-x: auto; padding: 4px 4px 12px; margin: -4px; scroll-snap-type: x proximity; scroll-padding: 4px; } .shelf > div { scroll-snap-align: start; min-width: 0; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 48px; } .two > div { min-width: 0; } li button { display: grid; grid-template-columns: 30px 1fr auto; gap: 12px; align-items: center; width: 100%; height: 40px; padding: 0 8px; border-radius: var(--r-s); } li button:hover { background: var(--wash); }
  dl { display: flex; flex-wrap: wrap; gap: 16px 56px; margin: 0; } dt { color: var(--ink2); } dd { margin: 0; font-size: var(--x4); }
  @media (max-width: 1100px) { .two { grid-template-columns: 1fr; } }
</style>
