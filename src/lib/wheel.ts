/** The click wheel, drawn the way a photograph of one looks: a shaped surface under a large soft light, not a gradient.
 *  Drawn once for each size and colour, so it costs nothing while playing. */
import { contrast, lum, mix, readable } from './color'
import type { Theme } from './theme'

const rgb = (h: string) => [1, 3, 5].map((i) => (parseInt(h.slice(i, i + 2), 16) / 255) ** 2.2)
const step = (a: number, b: number, x: number) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t) }
export type WheelLook = { ring: string; hub: string; ink: string; hubInk: string; metal: boolean; gloss: boolean }

/** Dark players get a polished black ring with a black button, light ones a pale ring. A metal finish makes the button metal. */
export function wheelLook(t: Theme): WheelLook {
  const c = t.colors, dark = lum(c.surround) < 0.18, pale = lum(c.control) > 0.4, metal = ['gold', 'chrome', 'aluminium', 'titanium'].includes(t.finish.control)
  const ring = pale ? mix(mix(c.control, '#ffffff', 0.35), '#000000', dark ? 0.03 : 0.085) : mix(mix(c.surround, '#0b0b0c', 0.7), c.control, 0.06)
  const hub = metal ? c.control : pale ? mix(c.control, '#ffffff', 0.4) : mix(c.surround, '#08080a', 0.6)
  const ink = pale ? readable('#7d7c79', ring, 3.4) : readable('#e9e7e2', ring, 9)
  return { ring, hub, ink, hubInk: contrast(c.text, hub) > 5 ? c.text : readable(lum(hub) > 0.2 ? '#1b1a18' : '#f1efe9', hub, 6), metal, gloss: !pale }
}

/** The disc fills 1/1.06 of the canvas; what is left holds the gap and the lip of the case around it. */
/** The room a polished surface sees: a wide softbox overhead, a slim strip light to the right, a dim ceiling and a darker floor. */
function room(x: number, y: number) {
  const e = 0.035, box = step(-0.62 - e, -0.62 + e, x) * step(0.5 + e, 0.5 - e, x) * step(-0.74 - e, -0.74 + e, y) * step(-0.17 + e, -0.17 - e, y + 0.09 * x * x)
  const strip = step(0.60, 0.635, x) * step(0.72, 0.685, x) * step(-0.52, -0.44, y) * step(0.36, 0.2, y)
  return box * (0.3 + 0.8 * step(-0.2, -0.66, y) ** 1.4) + strip * 0.42 + 0.05 * step(0.35, -0.8, y) + 0.045 * step(0.25, 0.8, y)
}

export const PAD = 1.06, HUB = 0.38
let kept: { key: string; img: ImageData } | null = null
export function drawWheel(cv: HTMLCanvasElement, look: WheelLook, face: string, px: number) {
  cv.width = cv.height = px
  const g = cv.getContext('2d')!, key = JSON.stringify([look, face, px])
  // Coming back to the page shows the same wheel, so the last one is kept.
  if (kept?.key === key) return g.putImageData(kept.img, 0, 0)
  const img = g.createImageData(px, px), d = img.data, R = px / 2 / PAD, one = 1 / R
  const ring = rgb(look.ring), hub = rgb(look.hub), dark = lum(look.ring) < 0.18, fl = lum(face) < 0.18
  const gap = 0.0085, lx = -0.3, ly = -0.68, floor = dark ? 0.05 : 0.3
  let seed = 11; const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647) - 0.5
  const px4 = [0, 0, 0, 0]
  /** Adds one sample, in linear light and weighted by its alpha. */
  const sample = (u: number, v: number) => {
    const r = Math.hypot(u, v); if (r > PAD) return
    const ux = u / (r || 1), uy = v / (r || 1)
    // Slope along the radius: both edges of the ring are rolled over, the face between them is very slightly domed.
    const inHub = r < HUB + gap / 2
    let s: number
    if (inHub) { const q = r / HUB; s = -0.34 * q * (1 - step(0.9, 0.97, q)) + 1.25 * step(0.955, 1, q) }
    else s = 0.055 * (r - 0.68) + 1.35 * step(0.972, 1, r) ** 1.5 - 1.2 * (1 - step(HUB + gap, HUB + gap + 0.026, r)) ** 1.5
    // Polished, the ring is a shallow torus, which is what bends the reflections round it.
    if (look.gloss && !inHub) s += 0.62 * (r - 0.69)
    const nl = 1 / Math.sqrt(1 + s * s), nx = ux * s * nl, ny = uy * s * nl, nz = nl
    // The viewer is close, so the reflection of the lamp slides across even a flat face.
    const vx = -u * 0.24, vy = -v * 0.24, vz = Math.sqrt(1 - vx * vx - vy * vy), k = 2 * (nx * vx + ny * vy + nz * vz), rx = k * nx - vx, ry = k * ny - vy
    const lamp = (sx: number, sy: number) => Math.exp(-(((rx - lx) / sx) ** 2 + ((ry - ly) / sy) ** 2) / 2)
    const diff = Math.max(0, nx * -0.26 + ny * -0.6 + nz * 0.756), under = Math.max(0, ny * 0.8 + nz * 0.1) * (1 - nz) * 0.6
    const base = inHub ? hub : ring, metal = inHub && look.metal
    // Broad satin sheen, a tighter core inside it, and a faint return from the table below.
    const sheen = metal ? lamp(0.42, 0.36) * 0.55 + lamp(0.2, 0.17) * 0.25 : dark ? lamp(0.52, 0.4) * 0.052 + lamp(0.24, 0.16) * 0.05 : lamp(0.5, 0.4) * 0.13 + lamp(0.22, 0.16) * 0.12
    let shade = 0.34 + diff * 0.8 + under * (dark ? 1.4 : 0.35)
    // The button sits in a well: the ring's inner wall shades its upper rim.
    if (inHub) shade *= 1 - 0.3 * step(0.8, 1, r / HUB) * step(0.35, -0.9, uy)
    const seam = Math.min(1, Math.abs(r - HUB - gap / 2) / (gap / 2 + one * 0.5)), cut = step(0.35, 1, seam), n = 1 + rnd() * (dark ? 0.085 : 0.018)
    const out = [0, 1, 2].map((q) => (base[q] * shade * n + sheen * (metal ? base[q] * 1.1 + 0.05 : 1)) * (floor + (1 - floor) * cut))
    if (look.gloss && !metal) {
      // Black lacquer has almost no colour of its own: what is seen is the room, stronger where the surface turns away.
      const fr = 0.27 + 0.73 * (1 - Math.min(1, nx * vx + ny * vy + nz * vz)) ** 3, mir = room(rx, ry) * fr, wall = inHub ? 1 - 0.45 * step(0.82, 1, r / HUB) * step(0.35, -0.9, uy) : 1
      for (let q = 0; q < 3; q++) out[q] = (base[q] * (0.5 + diff * 0.6) + mir * wall * [1, 0.985, 0.955][q]) * (floor + (1 - floor) * cut)
    }
    let a = 1
    if (r > 1 - one * 0.5) {
      // Beyond the edge: a dark gap, then the lip of the case, which catches the light at the lower right.
      const e = step(1 - one * 0.5, 1 + one * 0.5, r), lip = Math.exp(-(((r - 1.0185) / Math.max(0.0035, one * 0.7)) ** 2)), gapA = 1 - step(1.008, 1.017, r), low = 0.5 + 0.5 * (ux * 0.42 + uy * 0.9), tone = fl ? 0.13 * low + 0.012 : 0.95
      const ga = gapA * (fl ? 1 : 0.62), la = lip * (fl ? 0.75 : 0.9) * (fl ? 1 : low), oa = Math.max(ga, la)
      for (let q = 0; q < 3; q++) out[q] = out[q] * (1 - e) + (la > ga ? tone : fl ? 0 : 0.02) * e
      a = 1 - e + oa * e
    }
    for (let q = 0; q < 3; q++) px4[q] += Math.min(1, Math.max(0, out[q])) * a
    px4[3] += a
  }
  // The rims are thinner than a pixel in places, so they get sixteen samples. The smooth faces need one.
  for (let y = 0; y < px; y++) for (let x = 0; x < px; x++) {
    const u = (x + 0.5 - px / 2) / R, v = (y + 0.5 - px / 2) / R, r = Math.hypot(u, v), i = (y * px + x) * 4; if (r > PAD + one) continue
    const m = r > 0.955 || Math.abs(r - HUB) < 0.045 ? 4 : 1
    px4.fill(0)
    for (let j = 0; j < m; j++) for (let k = 0; k < m; k++) sample(u + ((k + 0.5) / m - 0.5) * one, v + ((j + 0.5) / m - 0.5) * one)
    if (!px4[3]) continue
    for (let q = 0; q < 3; q++) d[i + q] = 255 * (px4[q] / px4[3]) ** (1 / 2.2) + rnd() * 1.1
    d[i + 3] = (255 * px4[3]) / (m * m)
  }
  g.putImageData(img, 0, 0); kept = { key, img }
}
