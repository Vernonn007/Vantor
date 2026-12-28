export type RGB = [number, number, number]
export const rgb = (h: string): RGB => { const n = parseInt(h.slice(1), 16); return [n >> 16, (n >> 8) & 255, n & 255] }
export const hex = (c: RGB) => '#' + c.map((v) => Math.round(Math.min(255, Math.max(0, v))).toString(16).padStart(2, '0')).join('')
export const mix = (a: string, b: string, t: number) => { const x = rgb(a), y = rgb(b); return hex([0, 1, 2].map((i) => x[i] + (y[i] - x[i]) * t) as RGB) }
export const lum = (h: string) => { const [r, g, b] = rgb(h).map((v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4 }); return 0.2126 * r + 0.7152 * g + 0.0722 * b }
export const contrast = (a: string, b: string) => { const x = lum(a), y = lum(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05) }
/** `want` if it is readable on `on`; otherwise pushed towards white or black until it is. */
export function readable(want: string, on: string, min: number) {
  if (contrast(want, on) >= min) return want
  const end = lum(on) > 0.18 ? '#0b0b0b' : '#ffffff'
  for (let t = 0.1; t < 1; t += 0.1) { const c = mix(want, end, t); if (contrast(c, on) >= min) return c }
  return end
}
export const rgba = (h: string, a: number) => `rgba(${rgb(h).join(',')},${a})`
export const isHex = (s: unknown): s is string => typeof s === 'string' && /^#[0-9a-f]{6}$/i.test(s)
