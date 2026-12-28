<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, khz, quality, time, type Analysis } from '../lib/api'
  import { design } from '../lib/design.svelte'
  import { player } from '../lib/player.svelte'
  import Meters from '../ui/Meters.svelte'
  import Spectrum from '../ui/Spectrum.svelte'
  import Waveform from '../ui/Waveform.svelte'
  const t = $derived(player.track), o = $derived(player.s.output)
  let a = $state.raw<Analysis | null>(null), busy = $state(false), fail = $state(''), diag = $state.raw<any>(null)
  $effect(() => { const id = t?.id; a = null; fail = ''; if (id == null) return; busy = true; invoke<Analysis>('analysis', { id }).then((x) => { if (id === t?.id) a = x }, (e) => (fail = String(e))).finally(() => (busy = false)) })
  onMount(() => { const f = () => invoke('diagnostics').then((d) => (diag = d)); f(); const i = setInterval(f, 1000); return () => clearInterval(i) })
  const n = (x: number | undefined, d = 1) => (x == null ? '' : x.toFixed(d))
</script>
<div class="st scroll">
  <section class="an panel" aria-label="Spectrum"><header><h2>Spectrum</h2><span class="dim num">25 Hz to 20 kHz, dBFS</span></header><Spectrum kind={design.t.meter === 'needle' ? 'bars' : design.t.meter} axis /></section>
  <section class="lv panel" aria-label="Level"><header><h2>Level</h2><span class="dim num">{design.t.meter === 'needle' ? '0 VU at −14 dBFS' : 'Peak, dBFS'}</span></header><div class="mt"><Meters needle={design.t.meter === 'needle'} /></div></section>
  <section class="wv panel" aria-label="Waveform"><header><h2 class="cut">{t ? t.title : 'Waveform'}</h2><span class="num dim">{t ? `${time(player.sec)} of ${time(t.duration)}` : 'Nothing playing'}</span></header><Waveform h={58} /></section>
  <section class="me panel" aria-label="Measurements">
    {#if t}<dl class="num">
      <div><dt>Tempo</dt><dd>{a?.bpm ? n(a.bpm) : ''}<small>BPM</small></dd></div><div><dt>Loudness</dt><dd>{n(a?.lufs)}<small>LUFS</small></dd></div><div><dt>Loudness range</dt><dd>{n(a?.lra)}<small>LU</small></dd></div>
      <div><dt>True peak</dt><dd class:hot={(a?.true_peak ?? -9) >= 0.05}>{a ? (a.true_peak >= 0.05 ? '+' : '') + n(a.true_peak) : ''}<small>dBTP</small></dd></div><div><dt>Sample rate</dt><dd>{+(t.rate / 1000).toFixed(1)}<small>kHz</small></dd></div><div><dt>Bit depth</dt><dd>{t.bits ?? 'n/a'}<small>{t.bits ? 'bit' : ''}</small></dd></div>
    </dl>{#if busy || fail}<p class="dim">{fail || 'Measuring the whole file…'}</p>{/if}{:else}<p class="dim">Play something to see its measurements.</p>{/if}
  </section>
  <section class="pa panel" aria-label="Signal path"><header><h2>Signal path</h2></header>
    <ol><li><strong>File</strong><span class="num">{t ? `${t.codec}, ${quality(t).name}, ${quality(t).detail}` : 'None'}</span></li>
      <li class:ch={player.s.resampling}><strong>Conversion</strong><span class="num">{!t ? 'Idle' : player.s.resampling ? `Resampled to ${khz(o.rate)}` : 'None, rates match'}</span></li>
      <li class:ch={player.s.volume < 1}><strong>Volume</strong><span class="num">{player.s.volume >= 1 ? 'Full, untouched' : player.s.volume < 0.005 ? 'Muted' : `${(60 * Math.log10(Math.max(player.s.volume, 0.001))).toFixed(1)} dB, in software`}</span></li>
      <li class:ch={!o.exclusive}><strong>Windows mixer</strong><span class="num">{o.exclusive ? `Bypassed, ${khz(o.rate)}, ${o.format}` : `Shared, ${khz(o.rate)}, ${o.format}`}</span></li><li><strong>Output</strong><span class="cut">{o.device || 'No device'}{o.is_default ? ', Windows default' : ''}</span></li></ol></section>
  <section class="bp panel" aria-label="Status"><header><h2>Bit-perfect</h2>{#if !player.wanted.exclusive}<button class="key text" onclick={() => player.output({ exclusive: true })}>Use exclusive mode</button>{/if}</header>
    <p class="big display">{!t ? 'Idle' : player.changes.length ? 'No' : o.bluetooth ? 'Up to Bluetooth' : 'Yes'}</p><p class="dim">{!t ? 'Play something to see how it reaches your device.' : player.changes.length ? player.changes.join(' ') : o.bluetooth ? 'Every sample leaves this computer unchanged. Bluetooth then compresses them on the way to your headphones.' : 'Every sample reaches the device exactly as it is in the file.'}</p>
    <dl class="dg num"><dt>Dropouts</dt><dd>{diag?.underruns ? `${(diag.underruns / (o.rate || 48000) * 1000).toFixed(0)} ms in total` : 'None'}</dd><dt>Buffer</dt><dd>500 ms</dd><dt>Channels</dt><dd>{o.channels}</dd></dl></section>
</div>
<style>
  .st { height: 100%; overflow-x: hidden; padding: 12px 13px 14px 24px; display: grid; grid-template-columns: repeat(12, 1fr); grid-template-rows: minmax(188px, 1.6fr) auto auto minmax(max-content, 1fr); gap: 12px; }
  section { border-radius: var(--r-m); box-shadow: var(--panel-edge); padding: 12px 18px 14px; display: flex; flex-direction: column; min-width: 0; } header { display: flex; justify-content: space-between; align-items: baseline; gap: 12px; padding-bottom: 9px; } header span { font-size: var(--x1); white-space: nowrap; } h2 { font-weight: 500; }
  .an { grid-column: span 7; } .lv { grid-column: span 5; } .mt { flex: 1; display: grid; align-content: center; } .wv, .me { grid-column: 1 / -1; } .pa { grid-column: span 7; } .bp { grid-column: span 5; }
  dl { margin: 0; } .me dl { display: grid; grid-template-columns: repeat(6, auto); justify-content: space-between; gap: 16px; } dt { color: var(--ink2); font-family: var(--f-text); } dd { margin: 0; } .me dd { font-size: calc(var(--x5) * 1.080); line-height: 1.25; min-height: 1.250em; white-space: nowrap; } small { font-size: var(--x1); color: var(--ink2); margin-left: 6px; } .hot { color: #e2694f; }
  ol { display: grid; gap: 0; } li { position: relative; display: grid; grid-template-columns: 150px 1fr; gap: 12px; padding: 4px 0 4px 24px; } li strong { font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } li span { color: var(--ink2); } li::before { content: ''; position: absolute; left: 4px; top: 10px; width: 7px; height: 7px; border-radius: 50%; background: var(--accent); } li.ch::before { background: none; box-shadow: inset 0 0 0 1.500px var(--accent); } li:not(:last-child)::after { content: ''; position: absolute; left: 7px; top: 20px; bottom: -7px; width: 1px; background: var(--ink2); opacity: .5; }
  .bp header .key { margin: -6px 0; } .big { font-size: var(--x5); padding-bottom: 6px; } .dg { display: grid; grid-template-rows: auto auto; grid-auto-flow: column; justify-content: start; gap: 0 36px; margin-top: auto; padding-top: 10px; }
  @media (max-width: 1150px) { .me dl { grid-template-columns: repeat(3, auto); } }
</style>
