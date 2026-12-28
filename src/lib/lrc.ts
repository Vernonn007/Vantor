export type Line = { at: number | null; text: string }
/** Reads LRC timestamps; anything without them is kept as plain lines. */
export function parse(raw: string): { synced: boolean; lines: Line[] } {
  const out: Line[] = []; let off = 0
  for (const l of raw.split(/\r?\n/)) {
    const o = /^\[offset:([+-]?\d+)\]/i.exec(l); if (o) { off = +o[1] / 1000; continue }
    if (/^\[(ar|ti|al|by|length|re|ve|au|la|tool|#)[:\]]/i.test(l)) continue
    const ts = [...l.matchAll(/\[(\d+):(\d+(?:[.:]\d+)?)\]/g)], text = l.replace(/\[[\d:.]+\]/g, '').replace(/<[\d:.]+>/g, '').trim()
    if (ts.length) for (const t of ts) out.push({ at: +t[1] * 60 + parseFloat(t[2].replace(':', '.')) - off, text }); else out.push({ at: null, text })
  }
  const timed = out.filter((x) => x.at != null)
  if (timed.length > 1) return { synced: true, lines: timed.sort((a, b) => a.at! - b.at!) }
  return { synced: false, lines: out.filter((x, i) => x.text || out[i - 1]?.text) }
}
