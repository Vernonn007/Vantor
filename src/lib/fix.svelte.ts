import type { Track } from './api'
/** The "Fix details" window: one song, or every song of an album at once. */
class Fix {
  at = $state.raw<Track[] | null>(null)
  open(t: Track[]) { if (t.length) this.at = t }
  close() { this.at = null }
}
export const fix = new Fix()
