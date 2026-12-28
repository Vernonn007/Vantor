import { Channel, invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
export { Channel, invoke, listen }
export type Track = { id: number; path: string; title: string; artist: string; album: string; albumArtist: string; year: number | null; genre: string | null; no: number | null; disc: number | null; duration: number; rate: number; bits: number | null; channels: number; bitrate: number; codec: string; art: string | null; added: number; single: boolean; fav: boolean; plays: number; last: number | null; bpm: number | null; lufs: number | null; energy: number | null; hasLyrics: boolean; fixed: boolean }
export type ArtInfo = { id: string; w: number; h: number; colors: string[] }
export type Playlist = { id: number; name: string; tracks: number[] }
export type Album = { key: string; title: string; artist: string; art: string | null; year: number | null; tracks: Track[]; added: number }
export type Analysis = { bpm: number; lufs: number; lra: number; true_peak: number; sample_peak: number; energy: number; wave: number[] }
export type QItem = { uid: number; id: number }
export type PlayerState = { queue: QItem[]; index: number; playing: boolean; pos: number; volume: number; shuffle: boolean; repeat: 'off' | 'all' | 'one'; output: { device: string; rate: number; channels: number; format: string; is_default: boolean; exclusive: boolean; bits: number; bluetooth: boolean }; exclusive: boolean; note: string | null; sourceRate: number; resampling: boolean; error: string | null; rev: number }
/** Covers are asked for at the size they are shown: decoded pictures are most of what a music player keeps in memory. */
export type ArtSize = 'full' | 600 | 400 | 240
export const artFor = (px: number): ArtSize => { const n = px * (devicePixelRatio || 1); return n <= 250 ? 240 : n <= 420 ? 400 : n <= 620 ? 600 : 'full' }
export const artUrl = (id: string | null, size: ArtSize = 600) => (id ? `http://vart.localhost/${id}/${size}` : '')
export const time = (s: number) => { s = Math.max(0, Math.floor(s || 0)); const h = (s / 3600) | 0, m = ((s % 3600) / 60) | 0, x = String(s % 60).padStart(2, '0'); return h ? `${h}:${String(m).padStart(2, '0')}:${x}` : `${m}:${x}` }
export const khz = (r: number) => (r ? `${+(r / 1000).toFixed(1)} kHz` : '')
/** What the file itself holds. Hi-Res Lossless means 24-bit and above 48 kHz, the line streaming services draw too. */
export type Quality = { name: string; hi: boolean; spec: string; detail: string }
export function quality(t: Pick<Track, 'codec' | 'bits' | 'rate' | 'bitrate'>): Quality {
  const exact = /FLAC|ALAC|WAV|AIF/i.test(t.codec) || (/M4A/i.test(t.codec) && !!t.bits), bits = t.bits ?? 16, k = +(t.rate / 1000).toFixed(1)
  if (!exact) { const n = /M4A|AAC/i.test(t.codec) ? 'AAC' : t.codec === 'OGG' ? 'Ogg' : t.codec, d = t.bitrate ? `${t.bitrate} kbps` : khz(t.rate); return { name: n, hi: false, spec: d, detail: d } }
  const hi = bits >= 24 && t.rate > 48000
  return { name: hi ? 'Hi-Res Lossless' : 'Lossless', hi, spec: `${bits}/${k}`, detail: `${bits}-bit / ${k} kHz` }
}
export const bestOf = (l: Track[]) => l.reduce((m, t) => (t.rate * (t.bits ?? 16) > m.rate * (m.bits ?? 16) ? t : m))
export const plural = (n: number, w: string) => `${n.toLocaleString()} ${w}${n === 1 ? '' : 's'}`
export const span = (s: number) => { const h = Math.floor(s / 3600), m = Math.round((s % 3600) / 60); return h ? `${plural(h, 'hour')}${m ? ` ${m} min` : ''}` : `${m} min` }
