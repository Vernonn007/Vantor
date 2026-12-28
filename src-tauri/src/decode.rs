//! File decoding. Yields interleaved stereo f32 at the file's own sample rate.
use std::{fs::File, io::{self, Read, Seek, SeekFrom}, path::Path};
use symphonia::core::{
    audio::SampleBuffer, codecs::{Decoder, DecoderOptions, CODEC_TYPE_NULL}, errors::Error,
    formats::{FormatOptions, FormatReader, SeekMode, SeekTo}, io::{MediaSource, MediaSourceStream},
    meta::MetadataOptions, probe::Hint, units::Time,
};

pub struct Source {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track: u32,
    pub rate: u32,
    buf: Option<SampleBuffer<f32>>,
}

impl Source {
    pub fn open(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("Could not open the file: {e}"))?;
        Self::read(Box::new(file), path).or_else(|e| match Repaired::flac(path) { Some(f) => Self::read(Box::new(f), path), None => Err(e) })
    }

    fn read(file: Box<dyn MediaSource>, path: &Path) -> Result<Self, String> {
        let mss = MediaSourceStream::new(file, Default::default());
        let mut hint = Hint::new();
        if let Some(x) = path.extension().and_then(|x| x.to_str()) { hint.with_extension(x); }
        let opts = FormatOptions { enable_gapless: true, ..Default::default() };
        let p = symphonia::default::get_probe()
            .format(&hint, mss, &opts, &MetadataOptions::default())
            .map_err(|e| format!("Unsupported file: {e}"))?;
        let t = p.format.tracks().iter().find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
            .ok_or("No audio in this file")?;
        let decoder = symphonia::default::get_codecs().make(&t.codec_params, &DecoderOptions::default())
            .map_err(|e| format!("No decoder for this file: {e}"))?;
        let (track, rate) = (t.id, t.codec_params.sample_rate.unwrap_or(44100));
        Ok(Self { format: p.format, decoder, track, rate, buf: None })
    }

    /// Appends the next packet to `out`. Returns false at the end of the file.
    pub fn next(&mut self, out: &mut Vec<f32>) -> bool {
        loop {
            let packet = match self.format.next_packet() { Ok(p) => p, Err(_) => return false };
            if packet.track_id() != self.track { continue; }
            match self.decoder.decode(&packet) {
                Ok(a) => {
                    let (spec, frames) = (*a.spec(), a.frames());
                    if frames == 0 { continue; }
                    let cap = a.capacity() as u64;
                    if self.buf.as_ref().map_or(true, |b| b.capacity() < a.capacity() * spec.channels.count()) {
                        self.buf = Some(SampleBuffer::new(cap, spec));
                    }
                    let b = self.buf.as_mut().unwrap();
                    b.copy_interleaved_ref(a);
                    let ch = spec.channels.count().max(1);
                    for f in b.samples().chunks_exact(ch) {
                        out.push(f[0]);
                        out.push(if ch > 1 { f[1] } else { f[0] });
                    }
                    return true;
                }
                Err(Error::DecodeError(_)) => continue,
                Err(_) => return false,
            }
        }
    }

    pub fn seek(&mut self, secs: f64) {
        let time = Time::new(secs.max(0.0) as u64, secs.max(0.0).fract());
        let _ = self.format.seek(SeekMode::Accurate, SeekTo::Time { time, track_id: Some(self.track) });
        self.decoder.reset();
    }
}

/// A FLAC whose cover is larger than the 16 MB a metadata block can describe: the block's length wraps around and
/// points into the middle of the picture. The picture's own header still holds the true length, so the audio can be found.
/// Reads as a clean file with the stream header followed directly by the audio. The file on disk is not touched.
struct Repaired { file: File, head: Vec<u8>, audio: u64, len: u64, pos: u64 }

impl Repaired {
    fn flac(path: &Path) -> Option<Self> {
        let mut file = File::open(path).ok()?;
        let total = file.metadata().ok()?.len();
        let mut head = vec![0u8; 42];
        file.read_exact(&mut head).ok()?;
        if &head[..4] != b"fLaC" || head[4] & 127 != 0 { return None; }
        let mut last = head[4] & 128 != 0;
        head[4] |= 128;
        let mut at = 42u64;
        while !last {
            let mut h = [0u8; 4];
            file.seek(SeekFrom::Start(at)).ok()?; file.read_exact(&mut h).ok()?;
            last = h[0] & 128 != 0;
            let mut len = u32::from_be_bytes([0, h[1], h[2], h[3]]) as u64;
            if h[0] & 127 == 6 {
                let mut word = || { let mut b = [0u8; 4]; file.read_exact(&mut b).ok().map(|_| u32::from_be_bytes(b) as u64) };
                word()?; let mime = word()?;
                file.seek(SeekFrom::Current(mime as i64)).ok()?;
                let mut b = [0u8; 4]; file.read_exact(&mut b).ok()?; let desc = u32::from_be_bytes(b) as u64;
                file.seek(SeekFrom::Current(desc as i64 + 16)).ok()?;
                file.read_exact(&mut b).ok()?;
                len = len.max(32 + mime + desc + u32::from_be_bytes(b) as u64);
            }
            at += 4 + len;
            if at >= total { return None; }
        }
        let mut sync = [0u8; 2];
        file.seek(SeekFrom::Start(at)).ok()?; file.read_exact(&mut sync).ok()?;
        if sync[0] != 0xff || sync[1] & 0xfe != 0xf8 { return None; }
        let len = head.len() as u64 + total - at;
        Some(Self { file, head, audio: at, len, pos: 0 })
    }
}
impl Read for Repaired {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let h = self.head.len() as u64;
        let n = if self.pos < h { let s = &self.head[self.pos as usize..]; let n = s.len().min(out.len()); out[..n].copy_from_slice(&s[..n]); n }
            else { self.file.seek(SeekFrom::Start(self.audio + self.pos - h))?; self.file.read(out)? };
        self.pos += n as u64;
        Ok(n)
    }
}
impl Seek for Repaired {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let p = match to { SeekFrom::Start(p) => p as i64, SeekFrom::End(d) => self.len as i64 + d, SeekFrom::Current(d) => self.pos as i64 + d };
        if p < 0 { return Err(io::ErrorKind::InvalidInput.into()); }
        self.pos = p as u64;
        Ok(self.pos)
    }
}
impl MediaSource for Repaired { fn is_seekable(&self) -> bool { true } fn byte_len(&self) -> Option<u64> { Some(self.len) } }
