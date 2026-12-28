/** The design system as data. Nothing here knows about audio. */
import { contrast, hex, isHex, lum, mix, readable, rgba } from './color'

export const COLOR_KEYS = ['bg', 'bg2', 'accent', 'text', 'text2', 'metal', 'surround', 'control'] as const
export type ColorKey = (typeof COLOR_KEYS)[number]
export const COLOR_LABEL: Record<ColorKey, string> = {
  bg: 'Main background', bg2: 'Panels and displays', accent: 'Accent', text: 'Text', text2: 'Secondary text',
  metal: 'Metal highlights', surround: 'Around artwork', control: 'Buttons and knobs',
}
export type Colors = Record<ColorKey, string>

export const FINISHES = {
  matte: { name: 'Matte black', color: '#0c0c0b' },
  aluminium: { name: 'Brushed aluminium', color: '#bfc3c8' },
  chrome: { name: 'Mirror chrome', color: '#c9ced4' },
  gold: { name: 'Champagne gold', color: '#c6ab74' },
  titanium: { name: 'Titanium', color: '#87847e' },
  frosted: { name: 'Frosted glass', color: '#24262a' },
  satin: { name: 'Satin metal', color: '#3a3b3d' },
  gloss: { name: 'Glossy black', color: '#0a0b0c' },
  ivory: { name: 'Warm ivory', color: '#efeae0' },
  walnut: { name: 'Dark walnut', color: '#2a1a11' },
} as const
export type Finish = keyof typeof FINISHES
export type Slot = 'body' | 'panel' | 'control'
export const SLOT: Record<Slot, { name: string; color: ColorKey }> = {
  body: { name: 'Body', color: 'bg' }, panel: { name: 'Panels and displays', color: 'bg2' }, control: { name: 'Buttons and knobs', color: 'control' },
}

export const LAYOUTS = {
  minimal: { name: 'Minimal luxury', note: 'Clean and spacious, navigation across the top' },
  classic: { name: 'Classic Apple', note: 'Source list, toolbar display, sleeves above the songs' },
  audiophile: { name: 'Audiophile', note: 'Faceplate with waveform and format details' },
  immersive: { name: 'Immersive', note: 'Artwork fills the window, controls step back' },
  studio: { name: 'Studio', note: 'Analyser always in view' },
} as const
export type Layout = keyof typeof LAYOUTS

const inter = "'Inter Variable','Segoe UI',sans-serif", jost = "'Jost Variable','Segoe UI',sans-serif", hanken = "'Hanken Grotesk Variable','Segoe UI',sans-serif"
export const TYPES = {
  system: { name: 'System', note: 'Inter', display: inter, text: inter, data: inter, weight: 600, track: '-0.022em', scale: 1 },
  geometric: { name: 'Geometric', note: 'Jost', display: jost, text: jost, data: jost, weight: 400, track: '-0.005em', scale: 1.06 },
  editorial: { name: 'Editorial', note: 'Spectral and Hanken Grotesk', display: "'Spectral',Georgia,serif", text: hanken, data: hanken, weight: 400, track: '-0.018em', scale: 1.05 },
  minimalist: { name: 'Minimalist', note: 'Hanken Grotesk', display: hanken, text: hanken, data: hanken, weight: 500, track: '-0.02em', scale: 1.02 },
  technical: { name: 'Technical', note: 'IBM Plex Sans and Plex Mono', display: "'IBM Plex Sans Condensed','Segoe UI',sans-serif", text: "'IBM Plex Sans','Segoe UI',sans-serif", data: "'IBM Plex Mono',Consolas,monospace", weight: 500, track: '-0.01em', scale: 1 },
} as const
export type TypeSet = keyof typeof TYPES

export const NOW = { artwork: 'Artwork', ipod: 'Click wheel', minimal: 'Minimal', lyrics: 'Lyrics' } as const
export type NowLayout = keyof typeof NOW
export const PROGRESS = { hairline: 'Hairline', fader: 'Machined fader', capsule: 'Silver capsule', dial: 'Tuning dial' } as const
export const METERS = { bars: 'Fine bars', ladder: 'Segment ladder', curve: 'Curve', needle: 'Needles' } as const

export const LEVELS = { subtle: 'Subtle', natural: 'Natural', expressive: 'Expressive', cinematic: 'Cinematic' } as const
export type Level = keyof typeof LEVELS
export const CHANNELS = { nav: 'Navigation', album: 'Album opening', flow: 'Cover Flow', button: 'Buttons', artwork: 'Artwork', lyrics: 'Lyrics', spectrum: 'Spectrum' } as const
export type Channel = keyof typeof CHANNELS
export type Motion = { all: Level } & Partial<Record<Channel, Level>>

export type Theme = {
  id: string; name: string; custom: boolean; colors: Colors; finish: Record<Slot, Finish>; layout: Layout; type: TypeSet
  now: NowLayout; progress: keyof typeof PROGRESS; meter: keyof typeof METERS; motion: Motion; tint: boolean; reflections: boolean
}

export const PRESETS: Theme[] = [
  { id: 'obsidian', name: 'Obsidian Gold', custom: false, layout: 'minimal', type: 'geometric', now: 'artwork', progress: 'hairline', meter: 'bars', motion: { all: 'natural' }, tint: false, reflections: true,
    finish: { body: 'matte', panel: 'gloss', control: 'satin' },
    colors: { bg: '#0a0908', bg2: '#13110f', accent: '#d0aa76', text: '#f0e9de', text2: '#a0978a', metal: '#e5cda4', surround: '#050404', control: '#25221e' } },
  { id: 'chrome', name: 'Liquid Chrome', custom: false, layout: 'audiophile', type: 'technical', now: 'minimal', progress: 'fader', meter: 'ladder', motion: { all: 'natural' }, tint: false, reflections: true,
    finish: { body: 'aluminium', panel: 'gloss', control: 'chrome' },
    colors: { bg: '#bdc1c6', bg2: '#0e1012', accent: '#16191d', text: '#101215', text2: '#43484f', metal: '#f2f5f8', surround: '#0a0b0d', control: '#ccd1d7' } },
  { id: 'ivory', name: 'Ivory & Titanium', custom: false, layout: 'classic', type: 'system', now: 'ipod', progress: 'capsule', meter: 'curve', motion: { all: 'natural' }, tint: false, reflections: true,
    finish: { body: 'ivory', panel: 'ivory', control: 'ivory' },
    colors: { bg: '#f0ece3', bg2: '#e7e0d3', accent: '#57534c', text: '#24221f', text2: '#6a655c', metal: '#a5a19a', surround: '#fbf9f4', control: '#f6f3ec' } },
  { id: 'nocturne', name: 'Nocturne', custom: false, layout: 'immersive', type: 'editorial', now: 'artwork', progress: 'dial', meter: 'needle', motion: { all: 'expressive' }, tint: true, reflections: true,
    finish: { body: 'matte', panel: 'walnut', control: 'gold' },
    colors: { bg: '#1a100a', bg2: '#2f1d13', accent: '#d09a5b', text: '#f3e8d6', text2: '#b8a38a', metal: '#dcbc8a', surround: '#110a06', control: '#8f6f47' } },
]

export const SWATCHES: { name: string; colors: Partial<Colors> }[] = [
  ...PRESETS.map((p) => ({ name: p.name, colors: p.colors })),
  { name: 'Midnight steel', colors: { bg: '#0b0e13', bg2: '#141a22', accent: '#9fb4cc', text: '#e8edf3', text2: '#8b97a6', metal: '#c8d3df', surround: '#07090c', control: '#222a35' } },
  { name: 'Racing green', colors: { bg: '#0a120e', bg2: '#132019', accent: '#c4b07a', text: '#ebeee3', text2: '#8fa093', metal: '#d8c896', surround: '#060c09', control: '#1e2f26' } },
  { name: 'Porcelain', colors: { bg: '#eceef0', bg2: '#dcdfe3', accent: '#2f4a6b', text: '#16191d', text2: '#5b636d', metal: '#9ea6af', surround: '#f7f8f9', control: '#f5f6f7' } },
  { name: 'Oxblood', colors: { bg: '#120808', bg2: '#22100f', accent: '#cf9f7c', text: '#f2e6df', text2: '#a98f87', metal: '#dcb99c', surround: '#0c0505', control: '#3a1d1b' } },
]

const w = (a: number) => `rgba(255,255,255,${a})`, k = (a: number) => `rgba(0,0,0,${a})`
const tx = (n: string, s = 512) => `var(--tx-${n}) 0 0/${s}px ${s}px`

/** A finish is how a surface takes light. Colour always comes from the token, so both stay adjustable. */
function finish(f: Finish, c: string, large: boolean): { fill: string; edge: string; blur: string } {
  const up = (t: number) => mix(c, '#ffffff', t), dn = (t: number) => mix(c, '#000000', t)
  const dark = lum(c) < 0.18
  const lift = (hi: number, lo: number, ring: number, drop: number) =>
    `inset 0 1px 0 ${w(hi)}, inset 0 -1px 0 ${k(lo)}, 0 0 0 1px ${k(ring)}, 0 1px 2px ${k(drop)}, 0 5px 12px -3px ${k(drop * 0.8)}`
  const S = (fill: string, edge: string, blur = 'none') => ({ fill, edge, blur })
  switch (f) {
    case 'matte': return S(`${tx('grain', 256)}, ${c}`, lift(dark ? 0.06 : 0.4, 0.3, 0.5, 0.4))
    case 'aluminium': return S(large
      ? `${tx('brushed', 1024)}, linear-gradient(100deg, ${w(0.16)} 0%, ${w(0)} 22%, ${k(0.05)} 46%, ${w(0.12)} 68%, ${k(0.06)} 100%), ${c}`
      : `${tx('brushed', 1024)}, linear-gradient(180deg, ${up(0.35)}, ${up(0.05)} 45%, ${dn(0.12)})`, lift(0.7, 0.22, 0.32, 0.28))
    case 'chrome': return S(large
      ? `linear-gradient(180deg, ${up(0.45)} 0%, ${up(0.1)} 40%, ${dn(0.22)} 50%, ${dn(0.04)} 53%, ${up(0.35)} 100%)`
      : `linear-gradient(180deg, ${up(0.75)} 0%, ${up(0.25)} 30%, ${dn(0.05)} 47%, ${dn(0.38)} 50%, ${dn(0.16)} 62%, ${up(0.4)} 92%, ${up(0.75)} 100%)`, lift(0.95, 0.1, 0.42, 0.35))
    case 'gold': return S(`${tx('brushed', 1024)}, linear-gradient(${large ? '100deg' : '180deg'}, ${up(large ? 0.08 : 0.3)}, ${c} 46%, ${dn(large ? 0.08 : 0.24)})`, lift(0.42, 0.3, 0.5, 0.45))
    case 'titanium': return S(`${tx('blast', 256)}, linear-gradient(${large ? '100deg' : '180deg'}, ${up(large ? 0.07 : 0.16)}, ${c} 55%, ${dn(large ? 0.06 : 0.14)})`, lift(0.32, 0.25, 0.4, 0.35))
    case 'frosted': return S(`${tx('grain', 256)}, ${rgba(c, 0.62)}`, `inset 0 0 0 1px ${w(dark ? 0.09 : 0.35)}, 0 10px 30px -10px ${k(0.4)}`, 'blur(28px) saturate(1.25)')
    case 'satin': return S(`${tx('blast', 256)}, linear-gradient(180deg, ${up(large ? 0.03 : 0.13)}, ${up(large ? 0 : 0.03)} 45%, ${dn(large ? 0.05 : 0.24)})`, lift(dark ? 0.17 : 0.5, 0.4, 0.6, 0.5))
    case 'gloss': return S(large ? `${tx('grain', 256)}, radial-gradient(140% 120% at 18% -30%, ${w(dark ? 0.085 : 0.35)}, ${w(dark ? 0.02 : 0.08)} 46%, transparent 70%), linear-gradient(180deg, ${up(dark ? 0.012 : 0.1)}, ${dn(0.12)})`
      : `linear-gradient(180deg, ${w(0.2)} 0%, ${w(0.07)} 49%, transparent 50%), ${c}`, lift(dark ? 0.13 : 0.6, 0.5, 0.7, 0.4))
    case 'ivory': return S(large ? `${tx('grain', 256)}, linear-gradient(180deg, ${up(0.18)}, ${c} 40%, ${dn(0.025)})`
      : `${tx('blast', 256)}, linear-gradient(180deg, ${up(0.8)}, ${c} 55%, ${dn(0.07)})`, `inset 0 1px 0 ${w(dark ? 0.15 : 0.95)}, inset 0 -1px 0 ${k(0.04)}, 0 0 0 1px ${k(0.17)}, 0 1px 2px ${k(0.14)}, 0 4px 9px -4px ${k(0.16)}`)
    case 'walnut': return S(`${tx('walnut', 1024)}, linear-gradient(180deg, ${up(0.05)}, ${dn(0.14)}), ${c}`, lift(0.1, 0.5, 0.6, 0.5))
  }
}

const RADII: Record<Layout, [number, number, number]> = { minimal: [3, 6, 2], classic: [5, 8, 3], audiophile: [4, 6, 2], immersive: [4, 10, 2], studio: [3, 5, 2] }

export function cssVars(t: Theme): Record<string, string> {
  const c = t.colors, v: Record<string, string> = {}
  for (const key of COLOR_KEYS) v['--' + key] = c[key]
  const on = (bg: string, pre: string) => {
    const ink = contrast(c.text, bg) >= 5 ? c.text : readable(lum(bg) > 0.18 ? '#141414' : '#f2f0ec', bg, 7)
    v[`--${pre}ink`] = ink
    v[`--${pre}ink2`] = readable(contrast(c.text2, bg) >= 3 ? c.text2 : mix(ink, bg, 0.36), bg, 4.5)
    v[`--${pre}accent`] = contrast(c.accent, bg) >= 3 ? c.accent : contrast(c.metal, bg) >= 3 ? c.metal : ink
    v[`--${pre}line`] = rgba(ink, 0.13)
    v[`--${pre}wash`] = rgba(ink, 0.065)
  }
  on(c.bg, ''); on(c.bg2, 'p-'); on(c.control, 'c-'); on(c.surround, 's-')
  for (const s of ['body', 'panel', 'control'] as Slot[]) {
    const f = finish(t.finish[s], c[SLOT[s].color], s !== 'control')
    v[`--${s}`] = f.fill; v[`--${s}-edge`] = f.edge; v[`--${s}-blur`] = f.blur
  }
  // Mirror chrome carries a dark horizon. It belongs on round keys; behind words it is lifted so the text stays clear.
  const cr = c.control
  v['--control-t'] = t.finish.control === 'chrome' ? `linear-gradient(180deg, ${mix(cr, '#ffffff', 0.8)}, ${mix(cr, '#ffffff', 0.34)} 46%, ${mix(cr, '#ffffff', 0.08)} 54%, ${mix(cr, '#ffffff', 0.5)})` : v['--control']
  // A hairline of the metal colour around the main button, on dark controls only: one fine edge, not trim everywhere.
  v['--bezel'] = lum(c.control) < 0.1 ? `0 0 0 3px ${c.bg}, 0 0 0 4px ${rgba(c.metal, 0.62)}` : '0 0 0 0 transparent'
  // Round keys are turned from the same metal as the knobs, and catch the light in the same direction.
  const turned = `var(--tx-spun) center/100% 100% no-repeat`, metal = ['satin', 'gold', 'titanium', 'aluminium'].includes(t.finish.control), dk = lum(cr) < 0.1
  v['--key'] = metal ? `${turned}, linear-gradient(160deg, ${mix(cr, '#ffffff', dk ? 0.13 : 0.24)}, ${cr} 48%, ${mix(cr, '#000000', dk ? 0.3 : 0.2)})` : v['--control']
  // A chamfer: the turned edge of a key is polished, bright above and dark below.
  v['--chamfer'] = `inset 0 1.5px 1px -0.5px ${w(dk ? 0.3 : 0.75)}, inset 0 -1.5px 1.5px -0.5px ${k(dk ? 0.6 : 0.26)}, inset 0 0 0 1px ${w(dk ? 0.035 : 0.12)}`
  // Wells are cut into the surface: dark at the upper lip, with light on the lower one.
  for (const [pre, on] of [['', c.bg], ['p-', c.bg2]]) { const d = lum(on) < 0.18; v[`--${pre}well`] = d ? `linear-gradient(180deg, ${k(0.42)}, ${k(0.24)})` : `linear-gradient(180deg, ${k(0.11)}, ${k(0.05)})`
    v[`--${pre}well-edge`] = d ? `inset 0 1px 3px ${k(0.75)}, inset 0 0 0 1px ${k(0.4)}, 0 0 0 1px ${w(0.055)}, 0 1px 0 1px ${w(0.06)}` : `inset 0 1px 3px ${k(0.2)}, inset 0 0 0 1px ${k(0.09)}, 0 1px 0 ${w(0.62)}` }
  v['--plinth'] = lum(c.bg) < 0.1 ? `linear-gradient(${rgba(mix(c.bg, '#ffffff', 0.03), 0.42)}, ${rgba(mix(c.bg, '#ffffff', 0.03), 0.42)}), ${tx('brushed', 1024)}, linear-gradient(100deg, transparent 12%, ${w(0.03)} 34%, transparent 58%, ${w(0.022)} 82%, transparent), linear-gradient(180deg, ${mix(c.bg, '#ffffff', 0.065)}, ${mix(c.bg, '#ffffff', 0.03)} 55%, ${mix(c.bg, '#000000', 0.12)})` : 'none'
  // Knobs: spun metal for metallic finishes, a convex cap for the rest.
  const cc = c.control, up = (x: number) => mix(cc, '#ffffff', x), dn = (x: number) => mix(cc, '#000000', x)
  const spun = ['chrome', 'aluminium', 'gold', 'titanium', 'satin'].includes(t.finish.control), s = t.finish.control === 'chrome' ? 1 : lum(cc) < 0.1 ? 0.4 : 0.62
  v['--knob'] = spun
    ? `${turned}, conic-gradient(from 20deg, ${up(0.5 * s)}, ${dn(0.25 * s)} 11%, ${up(0.08 * s)} 20%, ${dn(0.32 * s)} 29%, ${up(0.62 * s)} 38%, ${dn(0.2 * s)} 49%, ${up(0.42 * s)} 55%, ${dn(0.28 * s)} 64%, ${up(0.1 * s)} 72%, ${dn(0.32 * s)} 80%, ${up(0.6 * s)} 91%, ${up(0.5 * s)})`
    : `radial-gradient(circle at 42% 30%, ${up(lum(cc) > 0.4 ? 0.9 : 0.14)}, ${cc} 58%, ${dn(0.16)})`
  // The grip around a knob: fine ridges, lit from above.
  v['--grip'] = `linear-gradient(180deg, ${w(dk ? 0.16 : 0.4)}, transparent 42%, ${k(0.38)}), repeating-conic-gradient(${mix(cr, '#ffffff', dk ? 0.26 : 0.5)} 0 2.5deg, ${mix(cr, '#000000', dk ? 0.62 : 0.42)} 3.5deg 5deg, ${mix(cr, '#ffffff', dk ? 0.26 : 0.5)} 6deg)`
  v['--knob-mark'] = readable(c.accent, cc, 2.6)
  const ty = TYPES[t.type]
  v['--f-display'] = ty.display; v['--f-text'] = ty.text; v['--f-data'] = ty.data
  v['--w-display'] = String(ty.weight); v['--t-display'] = ty.track; v['--fs'] = String(ty.scale)
  const [a, b, art] = RADII[t.layout]
  v['--r-s'] = a + 'px'; v['--r-m'] = b + 'px'; v['--r-art'] = art + 'px'
  v['color-scheme'] = lum(c.bg) > 0.18 ? 'light' : 'dark'
  v['--shadow'] = lum(c.surround) > 0.3 ? '0.28' : '0.6'
  return v
}
export const styleOf = (t: Theme) => Object.entries(cssVars(t)).map(([a, b]) => `${a}:${b}`).join(';')

/** Accepts only what a theme may contain, so an imported file cannot inject anything. */
export function parseTheme(raw: unknown): Theme | null {
  if (!raw || typeof raw !== 'object') return null
  const r = raw as Record<string, any>, base = PRESETS[0]
  if (!r.colors || !r.finish || !COLOR_KEYS.every((x) => isHex(r.colors[x]))) return null
  const pick = <T extends string>(o: Record<T, unknown>, x: unknown, d: T) => (typeof x === 'string' && Object.hasOwn(o, x) ? (x as T) : d)
  const motion: Motion = { all: pick(LEVELS, r.motion?.all, 'natural') }
  for (const ch of Object.keys(CHANNELS) as Channel[]) if (r.motion?.[ch] && Object.hasOwn(LEVELS, r.motion[ch])) motion[ch] = r.motion[ch]
  return {
    id: typeof r.id === 'string' ? r.id.slice(0, 60) : 'x', name: String(r.name ?? 'Imported theme').slice(0, 60), custom: true,
    colors: Object.fromEntries(COLOR_KEYS.map((x) => [x, r.colors[x].toLowerCase()])) as Colors,
    finish: { body: pick(FINISHES, r.finish.body, base.finish.body), panel: pick(FINISHES, r.finish.panel, base.finish.panel), control: pick(FINISHES, r.finish.control, base.finish.control) },
    layout: pick(LAYOUTS, r.layout, 'minimal'), type: pick(TYPES, r.type, 'system'), now: pick(NOW, r.now, 'artwork'),
    progress: pick(PROGRESS, r.progress, 'hairline'), meter: pick(METERS, r.meter, 'bars'), motion, tint: !!r.tint, reflections: r.reflections !== false,
  }
}
export { hex }
