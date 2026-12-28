//! The small click under your finger in Cover Flow, on the click wheel and on the volume knob.
//! It has an output of its own beside the music, so the music's samples are never touched. Nothing is queued between clicks,
//! so each one leaves with the very next cycle of the Windows mixer, and the thread sleeps the rest of the time.
use crate::{engine::State, exclusive};
use std::{f32::consts::TAU, sync::{atomic::{AtomicBool, AtomicU64, Ordering::*}, mpsc, Arc, Mutex}, thread, time::{Duration, Instant}};
use windows::{
    core::{w, Interface, Result},
    Win32::{
        Foundation::{CloseHandle, HANDLE, WAIT_TIMEOUT},
        Media::{Audio::*, KernelStreaming::WAVE_FORMAT_EXTENSIBLE},
        System::{Com::{CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED}, Threading::{AvSetMmThreadCharacteristicsW, CreateEventW, SetEvent, WaitForMultipleObjects, WaitForSingleObject, INFINITE}},
    },
};

/// How long the output stays ready after the last click or pointer move.
const REST: Duration = Duration::from_secs(12);
/// Clicks waiting longer than this belong to a movement that is already over.
const STALE: Duration = Duration::from_millis(120);

/// One click: a bright tap with a little body under it, over in about 14 ms. The loudest sample is 1.
fn shape(rate: u32) -> Vec<f32> {
    let n = (rate as f32 * 0.014) as usize;
    let mut v: Vec<f32> = (0..n).map(|i| {
        let t = i as f32 / rate as f32;
        let edge = (t / 0.00012).min(1.0) * (1.0 - i as f32 / n as f32);
        edge * (0.75 * (-t / 0.0009).exp() * (TAU * 3300.0 * t).sin() + 0.45 * (-t / 0.0024).exp() * (TAU * 1450.0 * t).sin())
    }).collect();
    let top = v.iter().fold(0f32, |m, x| m.max(x.abs()));
    for x in &mut v { *x /= top; }
    v
}

/// Hearing is not linear, so the slider's middle sounds like half. Full is well below the loudest a device can play.
fn gain(level: f32) -> f32 { let l = level.clamp(0.0, 1.0); l * l * 0.5 }

struct Voices { shape: Vec<f32>, on: Vec<(usize, f32)>, played: Arc<AtomicU64> }
impl Voices {
    fn push(&mut self, g: f32) { if self.on.len() == 8 { self.on.remove(0); } self.on.push((0, g)); }
    /// Frames until the last click has faded.
    fn left(&self) -> usize { self.on.iter().map(|v| self.shape.len() - v.0).max().unwrap_or(0) }
    fn render(&mut self, out: &mut [f32], ch: usize) {
        for f in out.chunks_mut(ch) {
            let mut x = 0.0;
            for (at, g) in &mut self.on { if let Some(s) = self.shape.get(*at) { x += s * *g; *at += 1; } }
            // Both ears for stereo; the extra speakers of a surround set stay quiet.
            for (c, o) in f.iter_mut().enumerate() { *o = if c < 2 { x.clamp(-1.0, 1.0) } else { 0.0 }; }
        }
        let (end, before) = (self.shape.len(), self.on.len());
        self.on.retain(|v| v.0 < end);
        self.played.fetch_add((before - self.on.len()) as u64, Relaxed);
    }
}

struct Event(HANDLE);
// A Windows event may be signalled and waited on from any thread.
unsafe impl Send for Event {}
unsafe impl Sync for Event {}
impl Event { fn new() -> Result<Self> { unsafe { CreateEventW(None, false, false, None).map(Self) } } }
impl Drop for Event { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } } }

struct Out { client: IAudioClient, render: IAudioRenderClient, room: Event, frames: u32, ch: usize, device: String, v: Voices }
impl Drop for Out { fn drop(&mut self) { unsafe { let _ = self.client.Stop(); } } }
impl Out {
    unsafe fn open(want: &str, played: &Arc<AtomicU64>) -> Result<Self> {
        let dev = exclusive::find(Some(want))?.0;
        // Sound effects of the driver add delay, so they are skipped where Windows allows it. The shortest cycle comes first.
        let mut last = None;
        for (raw, short) in [(true, true), (true, false), (false, true), (false, false)] {
            match Self::start(&dev, want, played, raw, short) { Ok(o) => return Ok(o), Err(e) => last = Some(e) }
        }
        Err(last.unwrap())
    }
    unsafe fn start(dev: &IMMDevice, want: &str, played: &Arc<AtomicU64>, raw: bool, short: bool) -> Result<Self> {
        let client: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
        if raw {
            let p = AudioClientProperties { cbSize: size_of::<AudioClientProperties>() as u32, bIsOffload: false.into(), eCategory: AudioCategory_Other, Options: AUDCLNT_STREAMOPTIONS_RAW };
            client.cast::<IAudioClient2>()?.SetClientProperties(&p)?;
        }
        let fmt = client.GetMixFormat()?;
        let f = *fmt;
        let float = f.wBitsPerSample == 32 && (f.wFormatTag == 3 || f.wFormatTag == WAVE_FORMAT_EXTENSIBLE as u16 && { let g = (*(fmt as *const WAVEFORMATEXTENSIBLE)).SubFormat; g.data1 == 3 });
        let res = if !float { Err(AUDCLNT_E_UNSUPPORTED_FORMAT.into()) } else if short {
            client.cast::<IAudioClient3>().and_then(|c| {
                let (mut usual, mut step, mut min, mut max) = (0, 0, 0, 0);
                c.GetSharedModeEnginePeriod(fmt, &mut usual, &mut step, &mut min, &mut max)?;
                c.InitializeSharedAudioStream(AUDCLNT_STREAMFLAGS_EVENTCALLBACK, min, fmt, None)
            })
        } else { client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, 0, 0, fmt, None) };
        CoTaskMemFree(Some(fmt as *const _));
        res?;
        let room = Event::new()?;
        client.SetEventHandle(room.0)?;
        let (rate, ch) = (f.nSamplesPerSec, f.nChannels as usize);
        let o = Self { render: client.GetService()?, frames: client.GetBufferSize()?, room, ch, device: want.into(), v: Voices { shape: shape(rate), on: Vec::with_capacity(8), played: played.clone() }, client };
        o.client.Start()?;
        Ok(o)
    }
    /// Hands Windows as much of the sounding clicks as it has room for, and no silence after them.
    unsafe fn feed(&mut self) -> Result<()> {
        let n = self.v.left().min((self.frames - self.client.GetCurrentPadding()?) as usize);
        if n == 0 { return Ok(()); }
        let p = self.render.GetBuffer(n as u32)?;
        self.v.render(std::slice::from_raw_parts_mut(p.cast::<f32>(), n * self.ch), self.ch);
        self.render.ReleaseBuffer(n as u32, 0)
    }
}

pub struct Clicker { tx: mpsc::Sender<(Option<f32>, Instant)>, bell: Arc<Event>, pub played: Arc<AtomicU64>, pub ready: Arc<AtomicBool> }
impl Clicker {
    pub fn start(player: Arc<Mutex<State>>) -> Self {
        let (tx, rx) = mpsc::channel::<(Option<f32>, Instant)>();
        let (played, ready) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicBool::new(false)));
        let bell = Arc::new(Event::new().expect("Windows is out of handles"));
        let (p, r, b) = (played.clone(), ready.clone(), bell.clone());
        thread::spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let _ = AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut 0);
            let (mut out, mut refused, mut used): (Option<Out>, Option<Instant>, Instant) = (None, None, Instant::now());
            loop {
                // While a click sounds, room in the buffer matters too. Otherwise only the next click does.
                match &out {
                    None => { WaitForSingleObject(b.0, INFINITE); }
                    Some(o) if o.v.left() > 0 => { WaitForMultipleObjects(&[b.0, o.room.0], false, 100); }
                    Some(_) => if WaitForSingleObject(b.0, REST.as_millis() as u32) == WAIT_TIMEOUT && used.elapsed() >= REST { out = None; }
                }
                loop {
                    let (level, at) = match rx.try_recv() { Ok(m) => m, Err(mpsc::TryRecvError::Empty) => break, Err(_) => return };
                    used = Instant::now();
                    let (device, alone) = { let s = player.lock().unwrap(); (s.output.device.clone(), s.exclusive && s.playing) };
                    // In exclusive mode the device belongs to the music alone.
                    if alone { out = None; continue; }
                    if out.as_ref().is_some_and(|o| o.device != device) { out = None; }
                    let fresh = out.is_none();
                    if fresh {
                        if refused.is_some_and(|t| t.elapsed() < Duration::from_secs(2)) { continue; }
                        out = Out::open(&device, &p).ok();
                        refused = out.is_none().then(Instant::now);
                    }
                    if let (Some(o), Some(l)) = (&mut out, level) { if fresh || at.elapsed() < STALE { o.v.push(gain(l)); } }
                }
                // A device that was unplugged is opened again with the next click.
                if out.as_mut().is_some_and(|o| o.feed().is_err()) { out = None; }
                r.store(out.is_some(), Release);
            }
        });
        Self { tx, bell, played, ready }
    }
    /// A click at this level, or with none, only gets the output ready.
    pub fn send(&self, level: Option<f32>) { if self.tx.send((level, Instant::now())).is_ok() { unsafe { let _ = SetEvent(self.bell.0); } } }
}
impl Drop for Clicker { fn drop(&mut self) { self.tx = mpsc::channel().0; unsafe { let _ = SetEvent(self.bell.0); } } }

#[cfg(test)]
mod tests {
    use super::*;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    fn voices(rate: u32) -> Voices { Voices { shape: shape(rate), on: Vec::with_capacity(8), played: Default::default() } }

    #[test]
    fn short_clean_and_the_same_length_at_every_rate() {
        for rate in [44100, 48000, 96000, 192000] {
            let s = shape(rate);
            assert!((s.len() as f32 / rate as f32 - 0.014).abs() < 0.001);
            assert!(s[0].abs() < 0.01 && s[s.len() - 1].abs() < 0.01, "starts or ends with a jump");
            assert!((s.iter().fold(0f32, |m, x| m.max(x.abs())) - 1.0).abs() < 1e-5);
        }
    }
    #[test]
    fn louder_slider_is_louder_and_zero_is_silent() { assert_eq!(gain(0.0), 0.0); assert!(gain(0.5) < gain(1.0)); assert!(gain(9.0) <= 0.5); }
    #[test]
    fn a_fast_spin_never_clips_and_every_voice_ends() {
        let mut v = voices(48000); let mut top = 0f32;
        for i in 0..200 { if i % 2 == 0 { v.push(gain(1.0)); } let mut b = [0f32; 960]; v.render(&mut b, 2); top = b.iter().fold(top, |m, x| m.max(x.abs())); }
        let mut b = [0f32; 4800]; v.render(&mut b, 2); v.render(&mut b, 2);
        assert!(top > 0.3 && top <= 1.0); assert!(b.iter().all(|x| *x == 0.0)); assert_eq!(v.played.load(Relaxed), 100);
    }
    #[test]
    fn surround_speakers_stay_quiet() { let mut v = voices(48000); v.push(0.5); let mut b = [0f32; 6 * 400]; v.render(&mut b, 6); assert!(b.chunks(6).all(|f| f[2..].iter().all(|x| *x == 0.0) && f[0] == f[1])); }

    /// Time from asking for a click to Windows sending it to the device, recorded from the device itself. Needs real hardware:
    /// `CLICK_DEVICE="name" cargo test --release delay -- --ignored --nocapture`
    static HEARD: AtomicU64 = AtomicU64::new(0); static PEAK: AtomicU64 = AtomicU64::new(0);
    #[test]
    #[ignore]
    fn delay() {
        use crate::engine::State;
        let name = std::env::var("CLICK_DEVICE").expect("CLICK_DEVICE");
        let dev = cpal::default_host().output_devices().unwrap().find(|d| d.name().is_ok_and(|n| n == name)).expect("no such device");
        let cfg = dev.default_output_config().unwrap(); let (ch, rate) = (cfg.channels() as usize, cfg.sample_rate().0 as f64);
        // Silence keeps the recording flowing between clicks.
        let hush = dev.build_output_stream(&cfg.clone().into(), |o: &mut [f32], _: &_| o.fill(0.0), |_| {}, None).unwrap(); hush.play().unwrap();
        let (tx, rx) = mpsc::channel(); let mut quiet = usize::MAX / 2;
        let rec = dev.build_input_stream(&cfg.clone().into(), move |d: &[f32], _: &cpal::InputCallbackInfo| {
            let (now, n) = (Instant::now(), d.len() / ch);
            HEARD.fetch_add(1, Relaxed); PEAK.fetch_max((d.iter().fold(0f32, |m, x| m.max(x.abs())) * 1e6) as u64, Relaxed);
            for (i, f) in d.chunks(ch).enumerate() { if f[0].abs() > 1e-4 { if quiet > 2000 { let _ = tx.send(now - Duration::from_secs_f64((n - i) as f64 / rate)); } quiet = 0; } else { quiet = quiet.saturating_add(1); } }
        }, |_| {}, None).unwrap(); rec.play().unwrap();
        let mut st: State = crate::engine::blank(); st.output.device = name;
        let c = Clicker::start(Arc::new(Mutex::new(st))); c.send(None); thread::sleep(Duration::from_millis(1200)); while rx.try_recv().is_ok() {}
        let mut v = vec![];
        for i in 0..40 { let t = Instant::now(); c.send(Some(0.4)); if let Ok(at) = rx.recv_timeout(Duration::from_millis(500)) { v.push(at.saturating_duration_since(t).as_secs_f64() * 1e3); } thread::sleep(Duration::from_millis(97 + i % 7 * 3)); }
        println!("packets {} peak {} played {}", HEARD.load(Relaxed), PEAK.load(Relaxed), c.played.load(Relaxed));
        v.sort_by(f64::total_cmp); if v.is_empty() { panic!("nothing heard") } println!("{} of 40 heard, middle {:.1} ms, worst {:.1} ms", v.len(), v[v.len() / 2], v[v.len() - 1]);
        assert_eq!(v.len(), 40);
    }
}
