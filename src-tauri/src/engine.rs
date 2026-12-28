//! Playback engine. Runs on its own thread and knows nothing about the interface:
//! the UI can only send it commands and read its state.
use crate::decode::Source;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rand::seq::SliceRandom;
use rubato::{FftFixedIn, Resampler};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::*}, mpsc, Arc, Mutex},
    thread, time::{Duration, Instant},
};

pub const TAP: usize = 16384;

/// Written by the audio callback, read by everyone else. No locks on the audio path.
pub struct Tap {
    pub ring: Vec<[AtomicU32; 2]>,
    pub head: AtomicU64,
}

pub struct Rt {
    pub paused: AtomicBool,
    pub gain: AtomicU32,
    pub flush: AtomicBool,
    pub consumed: AtomicU64,
    pub underruns: AtomicU64,
    pub failed: AtomicBool,
    pub primed: AtomicBool,
    pub tap: Tap,
}

#[derive(Clone, Copy, Serialize)]
pub struct Item { pub uid: u64, pub id: i64 }

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Repeat { Off, All, One }

#[derive(Clone, Serialize, Default)]
pub struct Output { pub device: String, pub rate: u32, pub channels: u16, pub format: String, pub is_default: bool, pub exclusive: bool, pub bits: u16, pub bluetooth: bool }

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub queue: Vec<Item>, pub index: usize, pub playing: bool, pub pos: f64,
    pub volume: f32, pub shuffle: bool, pub repeat: Repeat, pub output: Output,
    pub source_rate: u32, pub resampling: bool, pub error: Option<String>, pub rev: u64,
    /// Exclusive output is wanted; `note` says why it is not in use right now.
    pub exclusive: bool, pub note: Option<String>,
}

pub enum Cmd {
    Play(Vec<i64>, usize, bool, f64), Toggle, SetPlaying(bool), Seek(f64), Next, Prev, Volume(f32),
    Shuffle(bool), Repeat(Repeat), Add(Vec<i64>, bool), Remove(u64), Move(u64, usize), Jump(u64), ClearNext,
    Device(Option<String>), Exclusive(bool),
}

pub struct Handle { pub tx: mpsc::Sender<Cmd>, pub state: Arc<Mutex<State>>, pub rt: Arc<Rt> }

pub trait Host: Send + 'static {
    fn path(&self, id: i64) -> Option<PathBuf>;
    fn changed(&self, s: &State);
    fn position(&self, pos: f64, playing: bool);
    fn played(&self, id: i64);
}

/// Turns the buffered music into device samples. Runs inside the audio callback, so it never locks or allocates.
pub struct Renderer { rt: Arc<Rt>, cons: rtrb::Consumer<f32>, g: f32, live: f32, smooth: f32 }

impl Renderer {
    pub fn new(rt: Arc<Rt>, cons: rtrb::Consumer<f32>, rate: u32) -> Self {
        Self { rt, cons, g: 0.0, live: 0.0, smooth: 1.0 - (-1.0 / (rate as f32 * 0.008)).exp() }
    }
    /// True once fades are over and the volume is full: samples then pass through exactly as decoded.
    pub fn untouched(&self) -> bool { self.g == 1.0 && self.live == 1.0 }

    pub fn render(&mut self, out: &mut [f32], ch: usize) {
        let rt = &*self.rt;
        if rt.flush.load(Acquire) {
            while self.cons.pop().is_ok() {}
            self.live = 0.0;
            rt.flush.store(false, Release);
        }
        let paused = rt.paused.load(Acquire);
        let (target, open) = (f32::from_bits(rt.gain.load(Acquire)), if paused { 0.0 } else { 1.0 });
        // A fade that only ever approaches its goal would leave every sample slightly wrong, so it lands.
        // At high rates the steps get too small for f32 about 1e-4 short of the goal, hence the margin.
        let ease = |x: f32, to: f32, k: f32| { let y = x + (to - x) * k; if (to - y).abs() < 2e-4 { to } else { y } };
        let mut head = rt.tap.head.load(Relaxed);
        let mut n = 0u64;
        for frame in out.chunks_exact_mut(ch) {
            self.live = ease(self.live, open, self.smooth);
            self.g = ease(self.g, target, self.smooth);
            let (live, g) = (self.live, self.g);
            let (mut l, mut r) = (0.0, 0.0);
            if !(paused && live < 1e-3) {
                if self.cons.slots() >= 2 {
                    l = self.cons.pop().unwrap_or(0.0); r = self.cons.pop().unwrap_or(0.0);
                    n += 1;
                } else if !paused && rt.primed.load(Relaxed) { rt.underruns.fetch_add(1, Relaxed); }
            }
            let slot = &rt.tap.ring[(head as usize) % TAP];
            slot[0].store((l * live).to_bits(), Relaxed); slot[1].store((r * live).to_bits(), Relaxed);
            head += 1;
            let k = g * live;
            if ch == 1 { frame[0] = (l + r) * 0.5 * k; } else {
                frame[0] = l * k; frame[1] = r * k;
                for x in &mut frame[2..] { *x = 0.0; }
            }
        }
        rt.tap.head.store(head, Release);
        rt.consumed.fetch_add(n, AcqRel);
    }
}

/// An open device. Held only to keep it running; dropping it closes the device.
#[allow(dead_code)]
enum Stream { Shared(cpal::Stream), Exclusive(crate::exclusive::Stream) }

struct Segment { start: u64, uid: u64, id: i64, offset: f64, rate: u32, counted: bool }

struct Engine<H: Host> {
    host: H, rt: Arc<Rt>, state: Arc<Mutex<State>>, s: State, original: Vec<Item>, uid: u64,
    stream: Option<Stream>, prod: Option<rtrb::Producer<f32>>, wanted: Option<String>,
    src: Option<Source>, src_uid: u64, rs: Option<FftFixedIn<f32>>,
    pcm: Vec<f32>, pending: Vec<f32>, sent: usize, written: u64, segs: Vec<Segment>, ended: bool,
    /// Exclusive mode: the rate last asked for, the next track when it needs another rate, and when playback paused.
    asked: u32, after: Option<usize>, idle: Option<Instant>,
}

pub fn start<H: Host>(host: H) -> Handle {
    let (tx, rx) = mpsc::channel();
    let rt = Arc::new(Rt {
        paused: AtomicBool::new(true), gain: AtomicU32::new(0f32.to_bits()), flush: AtomicBool::new(false),
        consumed: AtomicU64::new(0), underruns: AtomicU64::new(0), failed: AtomicBool::new(false), primed: AtomicBool::new(false),
        tap: Tap { ring: (0..TAP).map(|_| [AtomicU32::new(0), AtomicU32::new(0)]).collect(), head: AtomicU64::new(0) },
    });
    let s = blank();
    let state = Arc::new(Mutex::new(s.clone()));
    let (rt2, st2) = (rt.clone(), state.clone());
    thread::Builder::new().name("vantor-audio".into()).spawn(move || {
        let mut e = Engine { host, rt: rt2, state: st2, s, original: vec![], uid: 1, stream: None, prod: None, wanted: None,
            src: None, src_uid: 0, rs: None, pcm: vec![], pending: vec![], sent: 0, written: 0, segs: vec![], ended: false, asked: 0, after: None, idle: None };
        e.open_shared();
        e.apply_gain();
        e.publish();
        e.run(rx);
    }).expect("audio thread");
    Handle { tx, state, rt }
}

/// A player with nothing in it yet.
pub fn blank() -> State {
    State { queue: vec![], index: 0, playing: false, pos: 0.0, volume: 0.7, shuffle: false, repeat: Repeat::Off,
        output: Output::default(), source_rate: 0, resampling: false, error: None, rev: 0, exclusive: false, note: None }
}

pub fn devices() -> Vec<String> {
    cpal::default_host().output_devices().map(|d| d.filter_map(|d| d.name().ok()).collect()).unwrap_or_default()
}

impl<H: Host> Engine<H> {
    fn run(&mut self, rx: mpsc::Receiver<Cmd>) {
        let mut last_pos = Instant::now();
        let mut wait = Duration::ZERO;
        loop {
            // Half a second of sound is queued ahead, so there is no hurry between top-ups. A command ends the wait at once.
            let first = if wait.is_zero() { rx.try_recv().ok() } else { rx.recv_timeout(wait).ok() };
            if let Some(c) = first { self.handle(c); while let Ok(c) = rx.try_recv() { self.handle(c); } }
            if self.rt.failed.swap(false, AcqRel) { self.reopen(); }
            let busy = self.s.playing && self.fill();
            self.track_position();
            if self.s.playing && last_pos.elapsed() > Duration::from_millis(400) {
                last_pos = Instant::now();
                self.host.position(self.s.pos, true);
            }
            self.release_when_idle();
            wait = Duration::from_millis(if busy { 0 } else if self.s.playing { 20 } else { 150 });
        }
    }

    fn publish(&mut self) {
        self.s.rev += 1;
        *self.state.lock().unwrap() = self.s.clone();
        self.host.changed(&self.s);
    }

    /// Volume is perceptual: the slider's middle sounds like half.
    fn apply_gain(&self) { let v = self.s.volume; self.rt.gain.store((v * v * v).to_bits(), Release); }

    /// Exclusive mode silences every other app, so a paused player hands the device back after a few seconds.
    fn release_when_idle(&mut self) {
        if self.s.playing || !matches!(self.stream, Some(Stream::Exclusive(_))) { self.idle = None; return; }
        if self.idle.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(4) { self.stream = None; self.prod = None; self.asked = 0; self.idle = None; }
    }

    /// Exclusive output at the file's rate. Falls back to the shared mixer, with the reason, when the device refuses.
    fn open_exclusive(&mut self, rate: u32) {
        self.stream = None; self.prod = None; self.asked = rate;
        let (tx, rx) = mpsc::channel();
        let rt = self.rt.clone();
        let r = crate::exclusive::open(self.wanted.clone(), rate, self.rt.clone(), move |hz| {
            let (prod, cons) = rtrb::RingBuffer::<f32>::new(hz as usize);
            let _ = tx.send(prod);
            Renderer::new(rt, cons, hz)
        });
        match r {
            Ok((st, out)) => { self.stream = Some(Stream::Exclusive(st)); self.prod = rx.recv().ok(); self.s.output = out; self.s.note = None; self.s.error = None; }
            Err(e) => {
                self.open_shared();
                if self.stream.is_some() { self.s.note = Some(format!("{e}, so the Windows mixer is in use.")); }
                else { self.s.note = None; self.asked = 0; self.s.error = Some(format!("{e}. Close that app or pick another output in Settings.")); }
            }
        }
        self.written = self.rt.consumed.load(Acquire);
    }

    fn open_shared(&mut self) {
        self.stream = None; self.prod = None;
        let host = cpal::default_host();
        let default = host.default_output_device();
        let default_name = default.as_ref().and_then(|d| d.name().ok());
        let dev = self.wanted.as_ref()
            .and_then(|w| host.output_devices().ok()?.find(|d| d.name().ok().as_ref() == Some(w))).or(default);
        let Some(dev) = dev else { self.s.error = Some("No audio output found. Connect speakers or headphones.".into()); return };
        let name = dev.name().unwrap_or_default();
        let r = (|| -> Result<(), String> {
            let cfg = dev.default_output_config().map_err(|e| e.to_string())?;
            let (rate, ch) = (cfg.sample_rate().0, cfg.channels() as usize);
            let (prod, cons) = rtrb::RingBuffer::<f32>::new(rate as usize); // half a second of stereo
            let rt = self.rt.clone();
            let err_rt = self.rt.clone();
            let mut r = Renderer::new(rt, cons, rate);
            let render = move |out: &mut [f32], _: &cpal::OutputCallbackInfo| r.render(out, ch);
            let on_err = move |_| err_rt.failed.store(true, Release);
            let conf: cpal::StreamConfig = cfg.clone().into();
            if cfg.sample_format() != cpal::SampleFormat::F32 { return Err("The output does not accept 32-bit float audio".into()); }
            let st = dev.build_output_stream(&conf, render, on_err, None).map_err(|e| e.to_string())?;
            st.play().map_err(|e| e.to_string())?;
            self.s.output = Output { is_default: Some(&name) == default_name.as_ref(), device: name.clone(), rate, channels: ch as u16, format: "32-bit float".into(), exclusive: false, bits: 32, bluetooth: crate::exclusive::is_bluetooth(&name) };
            self.stream = Some(Stream::Shared(st)); self.prod = Some(prod);
            Ok(())
        })();
        self.s.error = r.err().map(|_| format!("{name} could not be opened. Another app may be using it on its own."));
    }

    fn reopen(&mut self) {
        let pos = self.s.pos;
        self.asked = 0; self.s.note = None;
        if self.s.exclusive { self.stream = None; self.prod = None; } else { self.open_shared(); }
        self.written = self.rt.consumed.load(Acquire);
        if !self.s.queue.is_empty() { self.load(pos); }
        self.publish();
    }

    fn flush(&mut self) {
        self.rt.primed.store(false, Release);
        if self.stream.is_some() {
            self.rt.flush.store(true, Release);
            let t = Instant::now();
            while self.rt.flush.load(Acquire) && t.elapsed() < Duration::from_millis(80) { thread::sleep(Duration::from_millis(1)); }
        }
        self.pending.clear(); self.sent = 0; self.pcm.clear();
        self.written = self.rt.consumed.load(Acquire);
        self.segs.clear(); self.ended = false; self.after = None;
    }

    /// Start the current queue item at `pos`, dropping anything already buffered.
    fn load(&mut self, pos: f64) {
        self.flush();
        self.src = None;
        let mut tries = 0;
        while let Some(&it) = self.s.queue.get(self.s.index) {
            match self.open(it, pos) {
                Ok(()) => {
                    self.s.pos = pos;
                    // A track that opened is no use without a device: stop and say so, rather than play to nobody.
                    if self.stream.is_some() || !self.s.playing { self.s.error = None; } else {
                        self.s.playing = false; self.sync_paused();
                        self.s.error.get_or_insert_with(|| "No audio output is available right now.".into());
                    }
                    return;
                }
                Err(e) => {
                    self.s.error = Some(e); tries += 1;
                    if tries >= self.s.queue.len().min(8) || self.s.index + 1 >= self.s.queue.len() { self.s.playing = false; self.sync_paused(); return; }
                    self.s.index += 1;
                }
            }
        }
    }

    fn open(&mut self, it: Item, pos: f64) -> Result<(), String> {
        let path = self.host.path(it.id).ok_or("This track is no longer in the library")?;
        let mut src = Source::open(&path)?;
        if pos > 0.05 { src.seek(pos); }
        if self.s.exclusive && (self.stream.is_none() || self.asked != src.rate) {
            // Only take the device over when there is something to play.
            if self.s.playing { self.open_exclusive(src.rate); } else { self.stream = None; self.prod = None; self.asked = 0; self.s.output.rate = src.rate; }
        }
        // The device may have been unplugged or taken by another app since; pressing play is the moment to ask for it again.
        if !self.s.exclusive && self.stream.is_none() && self.s.playing { self.open_shared(); self.written = self.rt.consumed.load(Acquire); }
        let out = self.s.output.rate.max(8000);
        self.rs = if src.rate != out {
            Some(FftFixedIn::new(src.rate as usize, out as usize, 2048, 2, 2).map_err(|e| e.to_string())?)
        } else { None };
        self.segs.push(Segment { start: self.written + ((self.pending.len() - self.sent) / 2) as u64, uid: it.uid, id: it.id, offset: pos, rate: src.rate, counted: false });
        self.src_uid = it.uid; self.pcm.clear();
        self.src = Some(src);
        Ok(())
    }

    fn position_of(&self, uid: u64) -> Option<usize> { self.s.queue.iter().position(|q| q.uid == uid) }

    fn following(&self, i: usize, auto: bool) -> Option<usize> {
        if auto && self.s.repeat == Repeat::One { return Some(i); }
        if i + 1 < self.s.queue.len() { Some(i + 1) } else if self.s.repeat != Repeat::Off && !self.s.queue.is_empty() { Some(0) } else { None }
    }

    /// Keeps the ring buffer full. Returns true while there is more to do right now.
    fn fill(&mut self) -> bool {
        if self.sent < self.pending.len() {
            let Some(p) = self.prod.as_mut() else { return false };
            let n = p.slots().min(self.pending.len() - self.sent) & !1;
            if n == 0 { self.rt.primed.store(true, Release); return false; }
            if let Ok(chunk) = p.write_chunk_uninit(n) {
                chunk.fill_from_iter(self.pending[self.sent..self.sent + n].iter().copied());
                self.sent += n; self.written += (n / 2) as u64;
            }
            return self.sent < self.pending.len() || true;
        }
        self.pending.clear(); self.sent = 0;
        let Some(src) = self.src.as_mut() else { return false };
        if self.rs.is_none() {
            if src.next(&mut self.pending) { return true; }
        } else {
            let rs = self.rs.as_mut().unwrap();
            let need = rs.input_frames_next() * 2;
            let mut more = true;
            while self.pcm.len() < need && more { more = src.next(&mut self.pcm); }
            let take = self.pcm.len().min(need);
            if take > 0 {
                let mut ch = [Vec::with_capacity(need / 2), Vec::with_capacity(need / 2)];
                for f in self.pcm[..take].chunks_exact(2) { ch[0].push(f[0]); ch[1].push(f[1]); }
                self.pcm.drain(..take);
                let r = if take == need { rs.process(&ch, None) } else { rs.process_partial(Some(&ch), None) };
                if let Ok(o) = r { for i in 0..o[0].len() { self.pending.push(o[0][i]); self.pending.push(o[1][i]); } }
                if more || !self.pcm.is_empty() || !self.pending.is_empty() { return true; }
            }
        }
        // End of file: open the next track into the same buffer, so there is no gap.
        self.src = None;
        let next = self.position_of(self.src_uid).and_then(|i| self.following(i, true));
        match next.and_then(|n| self.s.queue.get(n).copied()) {
            // Another sample rate needs the device reopened, which has to wait until this track has been heard to the end.
            Some(it) if self.s.exclusive && self.host.path(it.id).and_then(|p| Source::open(&p).ok()).is_some_and(|s| s.rate != self.asked) => {
                self.after = next; self.ended = true; self.rt.primed.store(false, Release); true
            }
            Some(it) => { if let Err(e) = self.open(it, 0.0) { self.s.error = Some(e); self.ended = true; } true }
            None => { self.ended = true; self.rt.primed.store(false, Release); false }
        }
    }

    fn track_position(&mut self) {
        let c = self.rt.consumed.load(Acquire);
        while self.segs.len() > 1 && self.segs[1].start <= c { self.segs.remove(0); }
        let Some(seg) = self.segs.first_mut() else { return };
        let out = self.s.output.rate.max(1) as f64;
        self.s.pos = seg.offset + c.saturating_sub(seg.start) as f64 / out;
        let (uid, id, rate) = (seg.uid, seg.id, seg.rate);
        if !seg.counted && self.s.pos - seg.offset > 20.0 { seg.counted = true; self.host.played(id); }
        let idx = self.position_of(uid);
        let resampling = rate != self.s.output.rate;
        if idx.is_some_and(|i| i != self.s.index) || self.s.source_rate != rate || self.s.resampling != resampling {
            if let Some(i) = idx { self.s.index = i; }
            self.s.source_rate = rate; self.s.resampling = resampling;
            self.publish();
        }
        if self.ended && self.sent >= self.pending.len() && c >= self.written && self.s.playing {
            if let Some(n) = self.after.take() {
                thread::sleep(Duration::from_millis(40)); // the last buffer is still on its way out
                self.s.index = n; self.load(0.0); self.publish(); return;
            }
            self.s.playing = false; self.sync_paused();
            self.load(0.0);
            self.publish();
        }
        self.state.lock().unwrap().pos = self.s.pos;
    }

    fn sync_paused(&self) { self.rt.paused.store(!self.s.playing, Release); if !self.s.playing { self.rt.primed.store(false, Release); } }

    fn make(&mut self, ids: Vec<i64>) -> Vec<Item> { ids.into_iter().map(|id| { self.uid += 1; Item { uid: self.uid, id } }).collect() }

    fn shuffle_rest(&mut self) {
        if self.s.queue.is_empty() { return; }
        let cur = self.s.queue.remove(self.s.index.min(self.s.queue.len() - 1));
        self.s.queue.shuffle(&mut rand::thread_rng());
        self.s.queue.insert(0, cur); self.s.index = 0;
    }

    /// After the queue changes, make sure a pre-opened next track is still the right one.
    fn requeue(&mut self) {
        let cur = self.s.queue.get(self.s.index).map(|q| q.uid);
        if cur.is_some() && (self.src_uid != cur.unwrap() || self.ended) { let p = self.s.pos; self.load(p); }
    }

    fn handle(&mut self, c: Cmd) {
        match c {
            Cmd::Play(ids, i, play, pos) => {
                self.s.queue = self.make(ids);
                self.original = self.s.queue.clone();
                self.s.index = i.min(self.s.queue.len().saturating_sub(1));
                if self.s.shuffle { self.shuffle_rest(); }
                self.s.playing = play && !self.s.queue.is_empty();
                self.load(pos); self.sync_paused();
            }
            Cmd::Toggle => { let p = !self.s.playing; return self.handle(Cmd::SetPlaying(p)); }
            Cmd::SetPlaying(p) => { self.s.playing = p && !self.s.queue.is_empty(); if self.s.playing && ((self.src.is_none() && self.segs.is_empty()) || self.stream.is_none()) { let p = self.s.pos; self.load(p); } self.sync_paused(); }
            Cmd::Seek(p) => { self.load(p.max(0.0)); }
            Cmd::Next => match self.following(self.s.index, false) {
                Some(n) => { self.s.index = n; self.load(0.0); }
                None => { self.s.playing = false; self.sync_paused(); self.load(0.0); }
            },
            Cmd::Prev => { if self.s.pos < 3.0 && self.s.index > 0 { self.s.index -= 1; } self.load(0.0); }
            Cmd::Volume(v) => { self.s.volume = v.clamp(0.0, 1.0); self.apply_gain(); }
            Cmd::Shuffle(on) => {
                if on == self.s.shuffle { return; }
                self.s.shuffle = on;
                if on { self.original = self.s.queue.clone(); self.shuffle_rest(); } else {
                    let cur = self.s.queue.get(self.s.index).map(|q| q.uid);
                    let mut q: Vec<Item> = self.original.iter().copied().filter(|o| self.s.queue.iter().any(|x| x.uid == o.uid)).collect();
                    q.extend(self.s.queue.iter().copied().filter(|x| !self.original.iter().any(|o| o.uid == x.uid)));
                    self.s.queue = q;
                    self.s.index = cur.and_then(|u| self.position_of(u)).unwrap_or(0);
                }
                self.requeue();
            }
            Cmd::Repeat(r) => { self.s.repeat = r; self.requeue(); }
            Cmd::Add(ids, next) => {
                let items = self.make(ids);
                let empty = self.s.queue.is_empty();
                let at = if next && !empty { self.s.index + 1 } else { self.s.queue.len() };
                self.original.extend(items.iter().copied());
                self.s.queue.splice(at..at, items);
                if empty { self.load(0.0); } else { self.requeue(); }
            }
            Cmd::Remove(uid) => if let Some(i) = self.position_of(uid) {
                if i == self.s.index { return; }
                self.s.queue.remove(i); self.original.retain(|q| q.uid != uid);
                if i < self.s.index { self.s.index -= 1; }
                self.requeue();
            },
            Cmd::Move(uid, to) => if let Some(i) = self.position_of(uid) {
                let cur = self.s.queue[self.s.index].uid;
                let it = self.s.queue.remove(i);
                self.s.queue.insert(to.min(self.s.queue.len()), it);
                self.s.index = self.position_of(cur).unwrap_or(0);
                self.requeue();
            },
            Cmd::Jump(uid) => if let Some(i) = self.position_of(uid) { self.s.index = i; self.s.playing = true; self.load(0.0); self.sync_paused(); },
            Cmd::ClearNext => { self.s.queue.truncate(self.s.index + 1); let q = self.s.queue.clone(); self.original.retain(|o| q.iter().any(|x| x.uid == o.uid)); self.requeue(); }
            Cmd::Device(d) => { self.wanted = d; self.reopen(); return; }
            Cmd::Exclusive(on) => { if on != self.s.exclusive { self.s.exclusive = on; self.reopen(); } return; }
        }
        self.publish();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exclusive::pack;

    /// Decode a real file, run it through the renderer at full volume and pack it as the device would get it.
    /// VANTOR_FLAC=<file> VANTOR_OUT=<raw s24le> VANTOR_BITS=<16|24>; the script beside this compares it with ffmpeg.
    #[test]
    fn exact_samples() {
        let (Ok(f), Ok(o)) = (std::env::var("VANTOR_FLAC"), std::env::var("VANTOR_OUT")) else { return };
        let bits: u16 = std::env::var("VANTOR_BITS").unwrap().parse().unwrap();
        let mut src = Source::open(f.as_ref()).unwrap();
        let mut pcm = vec![];
        while pcm.len() < src.rate as usize * 2 * 20 && src.next(&mut pcm) {}
        let (mut p, c) = rtrb::RingBuffer::new(pcm.len());
        for x in &pcm { p.push(*x).unwrap(); }
        let rt = Arc::new(Rt { paused: AtomicBool::new(false), gain: AtomicU32::new(1f32.to_bits()), flush: AtomicBool::new(false), consumed: AtomicU64::new(0), underruns: AtomicU64::new(0),
            failed: AtomicBool::new(false), primed: AtomicBool::new(false), tap: Tap { ring: (0..TAP).map(|_| [AtomicU32::new(0), AtomicU32::new(0)]).collect(), head: AtomicU64::new(0) } });
        let mut r = Renderer::new(rt, c, src.rate);
        let mut buf = vec![0f32; pcm.len()];
        for b in buf.chunks_mut(882) { let n = b.len() & !1; r.render(&mut b[..n], 2); }
        assert!(r.untouched());
        let n = bits as usize / 8;
        let mut raw = vec![0u8; buf.len() * n];
        pack(&buf, bits, bits, None, &mut raw);
        std::fs::write(o, raw).unwrap();
    }
}
