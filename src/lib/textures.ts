/** Surface grain, drawn once at start and reused as plain bitmaps, so it costs nothing while playing. */
let seed = 7
const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647)
function make(n: number, px: (x: number, y: number) => number) {
  const c = document.createElement('canvas'); c.width = c.height = n
  const g = c.getContext('2d')!, d = g.createImageData(n, n)
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    const v = px(x, y), i = (y * n + x) * 4, s = v > 0 ? 255 : 0
    d.data[i] = d.data[i + 1] = d.data[i + 2] = s; d.data[i + 3] = Math.min(255, Math.abs(v) * 255)
  }
  g.putImageData(d, 0, 0)
  return `url(${c.toDataURL()})`
}
export function textures() {
  const grain = make(256, () => (rnd() - 0.5) * 0.045)
  // Brushed metal: long horizontal scratches of uneven length, wrapped so the tile has no seam.
  const N = 1024, b = new Float32Array(N * N)
  for (let y = 0; y < N; y++) {
    const row = (rnd() - 0.5) * 0.03
    for (let x = 0; x < N; x++) b[y * N + x] = row
    for (let s = 0; s < 16; s++) { const st = (rnd() * N) | 0, len = 80 + rnd() * 700, a = (rnd() - 0.5) * 0.052; for (let i = 0; i < len; i++) b[y * N + ((st + i) % N)] += a * Math.sin((Math.PI * i) / len) }
  }
  const brushed = make(N, (x, y) => b[y * N + x])
  // Walnut: slow figure bent by low-frequency noise plus short pores along the grain.
  const M = 1024, T = Math.PI * 2, ph = Array.from({ length: 12 }, () => rnd() * T)
  const bend = (x: number, y: number) => Math.sin(T * x + ph[0]) * 0.9 + Math.sin(T * 2 * x + T * y + ph[1]) * 0.5 + Math.sin(T * 3 * x - T * 2 * y + ph[2]) * 0.22
  const p = new Float32Array(M * M)
  for (let i = 0; i < 5200; i++) { const y = (rnd() * M) | 0, x = (rnd() * M) | 0, l = 8 + rnd() * 46, a = -0.05 - rnd() * 0.1; for (let j = 0; j < l; j++) p[y * M + ((x + j) % M)] += a }
  const walnut = make(M, (px, py) => {
    const x = px / M, y = py / M, q = bend(x, y), r = Math.sin(T * 9 * y + q * 1.7) * 0.5 + Math.sin(T * 23 * y + q * 3.1 + ph[3]) * 0.3 + Math.sin(T * 61 * y + q * 4 + ph[4]) * 0.2
    return -0.13 + r * 0.13 + p[py * M + px]
  })
  // Bead-blasted metal: pits a single pixel wide, lit from above, so it reads as a fine tooth and never as a pattern.
  const B = 256, hgt = Float32Array.from({ length: B * B }, () => rnd()), at = (x: number, y: number) => hgt[((y + B) % B) * B + ((x + B) % B)]
  const blast = make(B, (x, y) => (at(x, y) - at(x, y - 1)) * 0.034 + (at(x, y) + at(x + 1, y) - at(x, y - 1) - at(x + 1, y - 1)) * 0.012)
  // Turned metal: concentric cuts of uneven depth. Light gathers in two fans across them, as it does on a real knob.
  const D = 640, cut = Float32Array.from({ length: D }, () => rnd() - 0.5), ring = (r: number) => { const i = r | 0, f = r - i; return cut[i % D] * (1 - f) + cut[(i + 1) % D] * f }
  const fan = (a: number, c: number, p: number) => Math.pow(Math.abs(Math.cos(a - c)), p)
  const spun = make(D, (x, y) => {
    const dx = x - D / 2 + 0.5, dy = y - D / 2 + 0.5, r = Math.hypot(dx, dy), a = Math.atan2(dy, dx), g = ring(r * 0.75) * 0.7 + ring(r * 0.21 + 90) * 0.5
    const hi = fan(a, -1.02, 9) * 0.62 + fan(a, -1.02, 60) * 0.38 + fan(a, 0.42, 26) * 0.3, lo = fan(a, 0.42 + 0.62, 7) * 0.34
    return hi * 0.2 * (1 + g * 0.9) - lo * 0.17 + g * 0.055
  })
  const s = document.documentElement.style
  s.setProperty('--tx-blast', blast); s.setProperty('--tx-spun', spun)
  s.setProperty('--tx-grain', grain); s.setProperty('--tx-brushed', brushed); s.setProperty('--tx-walnut', walnut)
}
