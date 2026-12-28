<script lang="ts">
  import { plural, span } from '../lib/api'
  import { fix } from '../lib/fix.svelte'
  import { leaf, read, sameDir, through, trail, type Folder } from '../lib/folders'
  import { lib } from '../lib/library.svelte'
  import { menu } from '../lib/menu.svelte'
  import { nav } from '../lib/nav.svelte'
  import { player } from '../lib/player.svelte'
  import Art from '../ui/Art.svelte'
  import Icon from '../ui/Icon.svelte'
  import Songs from '../ui/Songs.svelte'
  /** Without a folder this lists the folders chosen for the library; with one it opens that folder. */
  let { dir }: { dir?: string } = $props()
  let sure = $state(false), asking = $state<string | null>(null)
  const remove = (f: string) => { asking = null; void lib.setFolders(lib.folders.filter((x) => x !== f)) }
  const roots = $derived(dir ? [] : lib.folders.map((path): Folder => ({ path, name: leaf(path), tracks: through(path, lib.tracks) })))
  const at = $derived(dir ? read(dir, lib.tracks) : null), all = $derived(dir ? through(dir, lib.tracks) : []), steps = $derived(dir ? trail(dir, lib.folders) : [])
  const root = $derived(dir ? lib.folders.find((r) => sameDir(r, dir)) : undefined), away = $derived(root ? lib.folderInfo.get(root)?.there === false : false)
  const ids = (f: Folder) => (dir ? through(f.path, f.tracks) : f.tracks).map((t) => t.id)
  const covers = (f: Folder) => [...new Set(f.tracks.map((t) => t.art).filter(Boolean))].slice(0, 3) as string[]
  const open = (folder: string) => nav.go({ view: 'library', tab: 'folders', folder })
  function when(s: number) { const d = new Date(s * 1000), t = d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' }); return d.toDateString() === new Date().toDateString() ? `today at ${t}` : `${d.toLocaleDateString()} at ${t}` }
  const status = (f: string) => { const i = lib.folderInfo.get(f); return !i ? '' : !i.there ? 'Not connected' : i.at ? `Checked ${when(i.at)}` : 'Not read yet' }
</script>
{#snippet card(f: Folder)}
  <div class="card panel" role="group" aria-label={f.name} oncontextmenu={(e) => f.tracks.length && menu.open(e, f.tracks)}>
    <button class="open" aria-label="Open {f.name}" onclick={() => open(f.path)}></button>
    <span class="tab"><Icon n="folder" s={22} /></span>
    <span class="fan">{#each covers(f) as x, i (x)}<span style:--i={i}><Art id={x} size={240} /></span>{/each}</span>
    <strong class="cut">{f.name}</strong>
    {#if dir}<span class="dim">{plural(f.tracks.length, 'song')}</span>{:else}<span class="dim cut path" title={f.path}>{f.path}</span><span class="ft dim"><span>{plural(f.tracks.length, 'song')}</span><span class:gone={lib.folderInfo.get(f.path)?.there === false}>{lib.scan ? `Reading ${lib.scan.done} of ${lib.scan.total || '…'}` : status(f.path)}</span></span>{/if}
    {#if !dir}<button class="flat rm" aria-label="Remove {f.name} from the library" title="Remove from the library" onclick={() => (asking = f.path)}><Icon n="trash" s={16} /></button>{/if}
    {#if f.tracks.length}<button class="key pl" aria-label="Play {f.name}" title="Play this folder" onclick={() => player.play(ids(f))}><Icon n="play" s={15} /></button>{/if}
    {#if !dir && asking === f.path}<div class="ask panel" role="alertdialog" aria-label="Remove {f.name}?" tabindex="-1" onkeydown={(e) => { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); asking = null } }}>
      <strong class="cut">Remove {f.name}?</strong><p class="dim">Your files stay where they are. The songs leave the library, with their play counts and playlist entries.</p>
      <div class="row"><button class="key text" onclick={() => remove(f.path)}>Remove</button><button class="flat text" {@attach (b: HTMLElement) => b.focus()} onclick={() => (asking = null)}>Keep it</button></div></div>{/if}
  </div>
{/snippet}
{#if !dir}
  <div class="scroll fill list"><div class="cards">{#each roots as f (f.path)}{@render card(f)}{/each}</div>
    <p class="dim note">Everything in these folders is part of your library, including the folders inside them.</p></div>
{:else if at}
  <div class="page">
    <div class="top"><button class="flat text back" onclick={() => nav.back()}><Icon n="back" s={15} />Back</button>
      <nav class="dim" aria-label="Folder path"><button onclick={() => nav.go({ view: 'library', tab: 'folders' })}>Folders</button>{#each steps.slice(0, -1) as s (s.path)}<Icon n="fwd" s={12} /><button onclick={() => open(s.path)}>{s.name}</button>{/each}</nav></div>
    <div class="ph"><h1 class="display cut">{leaf(dir)}</h1>
      {#if all.length}<button class="key text" onclick={() => player.play(all.map((t) => t.id))}><Icon n="play" s={14} />Play folder</button><button class="key text" onclick={() => player.add(all.map((t) => t.id), true)}>Play next</button><button class="key text" onclick={() => fix.open(all)}>Fix details</button>{/if}
      {#if root}{#if sure}<button class="key text" onclick={() => { const f = root; nav.go({ view: 'library', tab: 'folders' }); remove(f) }}>Remove from library</button><button class="flat text" onclick={() => (sure = false)}>Keep it</button>{:else}<button class="flat" aria-label="Remove this folder from the library" title="Remove this folder from the library" onclick={() => (sure = true)}><Icon n="trash" /></button>{/if}{/if}</div>
    <p class="dim sum">{#if sure}Your files stay where they are. Songs only found in this folder leave the library, along with their play counts and playlist entries.{:else}{plural(all.length, 'song')}{all.length ? `, ${span(all.reduce((n, t) => n + t.duration, 0))}` : ''}{away ? '. This folder is not connected right now.' : ''}{/if}</p>
    {#if at.subs.length}<div class="scroll subs" class:only={!at.here.length}><div class="cards small">{#each at.subs as f (f.path)}{@render card(f)}{/each}</div></div>{/if}
    {#if at.here.length}<div class="fill songs"><Songs tracks={at.here} /></div>{:else if !at.subs.length}<p class="dim">{lib.scan ? `Reading ${lib.scan.done} of ${lib.scan.total || '…'}` : 'No music was found in this folder.'}</p>{/if}
  </div>
{/if}
<style>
  .fill { flex: 1; min-height: 0; } .list { padding: 6px 21px 32px 32px; } .note { padding: 18px 2px 0; }
  .page { height: 100%; display: flex; flex-direction: column; padding: 20px 32px 0; } .top { display: flex; align-items: center; gap: 10px; margin-bottom: 14px; min-width: 0; } .back { margin-left: -10px; padding-right: 14px; } nav { display: flex; align-items: center; gap: 6px; min-width: 0; } nav button { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; } nav button:hover { color: var(--ink); text-decoration: underline; text-underline-offset: 4px; text-decoration-thickness: 1px; }
  .ph { display: flex; align-items: center; gap: 12px; } h1 { font-size: var(--x5); flex: 1; min-width: 0; padding-bottom: 4px; } .sum { padding: 6px 0 18px; }
  .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 16px; } .small { grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 12px; }
  .subs { flex: none; max-height: 42%; margin: 0 -10px 14px; padding: 2px 10px 10px; } .only { flex: 1; max-height: none; min-height: 0; padding-bottom: 32px; } .songs { margin: 0 -10px; padding-bottom: 12px; }
  .card { position: relative; display: grid; grid-template-columns: auto 1fr; gap: 2px 12px; padding: 16px; border-radius: var(--r-m); box-shadow: var(--panel-edge); min-width: 0; transition: transform var(--d-button) var(--out), filter 120ms; } .card:hover { filter: brightness(1.07); } .card:has(.open:active) { transform: scale(var(--press)); }
  .open { position: absolute; inset: 0; border-radius: inherit; } .card > :not(.open, .pl, .rm, .ask) { pointer-events: none; }
  .rm { position: absolute; right: 9px; top: 70px; } .ask { position: absolute; inset: 0; z-index: 5; display: flex; flex-direction: column; padding: 14px 16px; border-radius: inherit; box-shadow: var(--panel-edge); outline: none; } .ask strong { padding: 0 0 4px; } .ask p { flex: 1; min-height: 0; line-height: 1.35; } .ask .row { display: flex; gap: 8px; }
  .tab { display: grid; place-items: center; width: 46px; height: 46px; border-radius: var(--r-s); background: var(--well); box-shadow: var(--well-edge); color: var(--accent); }
  .fan { position: relative; height: 46px; justify-self: end; width: 74px; } .fan > span { position: absolute; right: 0; top: 0; width: 46px; z-index: calc(3 - var(--i)); transform: translateX(calc(var(--i) * -14px)) scale(calc(1 - var(--i) * .12)); } .fan :global(.art) { box-shadow: 0 0 0 1px rgba(0,0,0,.25), 0 3px 8px rgba(0,0,0,.3); }
  strong, .card > .dim { grid-column: 1 / -1; } strong { font-weight: 600; font-size: var(--x3); padding-top: 12px; } .card:has(.rm) > strong { padding-right: 34px; } .path { font-size: var(--x1); } .ft { display: flex; justify-content: space-between; gap: 12px; padding-top: 10px; white-space: nowrap; } .gone { color: var(--ink); }
  .pl { position: absolute; right: 14px; top: 20px; width: 38px; height: 38px; border-radius: 50%; opacity: 0; z-index: 4; } .card:hover .pl, .pl:focus-visible { opacity: 1; }
</style>
