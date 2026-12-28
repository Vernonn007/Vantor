//! Offline measurement of a whole file, and the live spectrum. Never touches playback.
use crate::{decode::Source, engine::{Rt, TAP}};
use ebur128::{EbuR128, Mode};
use rustfft::{num_complex::Complex, FftPlanner};
use serde::Serialize;
use std::{path::Path, sync::{atomic::{AtomicU64, Ordering::*}, Arc}, thread, time::{Duration, Instant}};

pub const WAVE: usize = 900;

#[derive(Serialize, Clone)]
pub struct Analysis { pub bpm: f32, pub lufs: f32, pub lra: f32, pub true_peak: f32, pub sample_peak: f32, pub energy: f32, pub wave: Vec<u8> }

fn db(x: f64) -> f32 { if x > 1e-7 { (20.0 * x.log10()) as f32 } else { -140.0 } }

pub fn analyse(path: &Path) -> Result<Analysis, String> {
    let mut src = Source::open(path)?;
    let rate = src.rate;
    let mut r128 = EbuR128::new(2, rate, Mode::I | Mode::LRA | Mode::TRUE_PEAK | Mode::SAMPLE_PEAK).map_err(|e| e.to_string())?;
    // Mono at roughly 11 kHz is plenty for finding beats.
    let dec = (rate as f32 / 11025.0).round().max(1.0) as usize;
    let low_rate = rate as f32 / dec as f32;
    let (mut mono, mut acc, mut k) = (Vec::<f32>::new(), 0f32, 0usize);
    let block = (rate as usize / 100).max(1);
    let (mut peaks, mut pk, mut pn) = (Vec::<(f32, f32)>::new(), (0f32, 0f32), 0usize);
    let mut buf = Vec::new();
    while { buf.clear(); src.next(&mut buf) } {
        let _ = r128.add_frames_f32(&buf);
        for f in buf.chunks_exact(2) {
            let m = (f[0] + f[1]) * 0.5;
            acc += m; k += 1;
            if k == dec { mono.push(acc / dec as f32); acc = 0.0; k = 0; }
            pk.0 = pk.0.max(m.abs()); pk.1 += m * m; pn += 1;
            if pn == block { peaks.push((pk.0, (pk.1 / pn as f32).sqrt())); pk = (0.0, 0.0); pn = 0; }
        }
    }
    if peaks.is_empty() { return Err("The file is too short to measure".into()); }
    let mut wave = Vec::with_capacity(WAVE * 2);
    for i in 0..WAVE {
        let a = i * peaks.len() / WAVE; let b = ((i + 1) * peaks.len() / WAVE).max(a + 1).min(peaks.len());
        let s = &peaks[a.min(peaks.len() - 1)..b];
        wave.push((s.iter().fold(0f32, |m, p| m.max(p.0)).min(1.0) * 255.0) as u8);
        wave.push(((s.iter().map(|p| p.1).sum::<f32>() / s.len() as f32 * 1.6).min(1.0) * 255.0) as u8);
    }
    let lufs = r128.loudness_global().unwrap_or(-70.0).max(-70.0) as f32;
    let peak = |f: &dyn Fn(u32) -> f64| db(f(0).max(f(1)));
    let (bpm, flux) = tempo(&mono, low_rate);
    let energy = (((lufs + 24.0) / 18.0).clamp(0.0, 1.0) * 0.55 + (flux * 1.6).clamp(0.0, 1.0) * 0.45).clamp(0.0, 1.0);
    Ok(Analysis {
        bpm, lufs, lra: r128.loudness_range().unwrap_or(0.0) as f32,
        true_peak: peak(&|c| r128.true_peak(c).unwrap_or(0.0)), sample_peak: peak(&|c| r128.sample_peak(c).unwrap_or(0.0)),
        energy, wave,
    })
}

/// Tempo from the autocorrelation of spectral flux. Also returns how strong the onsets are.
fn tempo(x: &[f32], rate: f32) -> (f32, f32) {
    const N: usize = 512; const HOP: usize = 128;
    if x.len() < N * 40 { return (0.0, 0.0); }
    let fft = FftPlanner::<f32>::new().plan_fft_forward(N);
    let win: Vec<f32> = (0..N).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / N as f32).cos()).collect();
    let (mut prev, mut env) = (vec![0f32; N / 2], Vec::with_capacity(x.len() / HOP));
    let mut b = vec![Complex::new(0f32, 0.0); N];
    for f in x.windows(N).step_by(HOP) {
        for i in 0..N { b[i] = Complex::new(f[i] * win[i], 0.0); }
        fft.process(&mut b);
        let mut s = 0.0;
        for i in 1..N / 2 { let m = (1.0 + 40.0 * b[i].norm()).ln(); s += (m - prev[i]).max(0.0); prev[i] = m; }
        env.push(s / (N / 2) as f32);
    }
    let fps = rate / HOP as f32;
    let w = (fps * 0.4) as usize;
    let mut run: f32 = env[..w.min(env.len())].iter().sum();
    let mut on = Vec::with_capacity(env.len());
    for i in 0..env.len() {
        if i >= w { run += env[i] - env[i - w]; }
        on.push((env[i] - run / w as f32).max(0.0));
    }
    let strength = on.iter().sum::<f32>() / on.len() as f32;
    let max_lag = (fps * 60.0 / 40.0) as usize + 2;
    if on.len() < max_lag * 4 { return (0.0, strength); }
    let n = on.len() - max_lag;
    let ac: Vec<f32> = (0..max_lag).map(|l| (0..n).map(|i| on[i] * on[i + l]).sum::<f32>() / n as f32).collect();
    let at = |l: f32| { let i = l as usize; if i + 1 >= ac.len() { 0.0 } else { let f = l - i as f32; ac[i] * (1.0 - f) + ac[i + 1] * f } };
    let mut best = (0.0, 0.0);
    let mut t = 60.0;
    while t < 190.0 {
        let l = fps * 60.0 / t;
        let prior = (-0.5 * ((t / 118.0f32).log2() / 0.75).powi(2)).exp();
        let v = (at(l) + 0.5 * at(l * 2.0) + 0.35 * at(l * 0.5) + 0.25 * at(l * 4.0)) * prior;
        if v > best.0 { best = (v, t); }
        t += 0.25;
    }
    // Refine on a long lag, where a small tempo error is easy to see.
    let mut fine = (0.0, best.1);
    let long: Vec<f32> = {
        let top = (fps * 60.0 / best.1 * 16.6) as usize; let n = on.len().saturating_sub(top);
        if n < 400 { return (best.1, strength); }
        let lo = (fps * 60.0 / best.1 * 15.4) as usize;
        (lo..top).map(|l| (0..n).map(|i| on[i] * on[i + l]).sum::<f32>()).collect()
    };
    let lo = (fps * 60.0 / best.1 * 15.4) as usize;
    for (i, v) in long.iter().enumerate() { if *v > fine.0 { fine = (*v, 16.0 * 60.0 * fps / (lo + i) as f32); } }
    (fine.1, strength)
}

pub const BANDS: usize = 96;

/// Sends frames of [rmsL, rmsR, peakL, peakR, bands...] in dBFS while `generation` stays current.
pub fn live(rt: Arc<Rt>, rate: impl Fn() -> f32 + Send + 'static, gen: Arc<AtomicU64>, mine: u64, send: impl Fn(Vec<u8>) -> bool + Send + 'static) {
    thread::spawn(move || {
        const N: usize = 4096;
        let fft = FftPlanner::<f32>::new().plan_fft_forward(N);
        let win: Vec<f32> = (0..N).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / N as f32).cos()).collect();
        let mut b = vec![Complex::new(0f32, 0.0); N];
        while gen.load(Acquire) == mine {
            let t = Instant::now();
            let head = rt.tap.head.load(Acquire) as usize;
            let (mut rms, mut pk) = ([0f32; 2], [0f32; 2]);
            for i in 0..N {
                let s = &rt.tap.ring[(head + TAP - N + i) % TAP];
                let (l, r) = (f32::from_bits(s[0].load(Relaxed)), f32::from_bits(s[1].load(Relaxed)));
                b[i] = Complex::new((l + r) * 0.5 * win[i], 0.0);
                if i >= N - 2048 { rms[0] += l * l; rms[1] += r * r; pk[0] = pk[0].max(l.abs()); pk[1] = pk[1].max(r.abs()); }
            }
            fft.process(&mut b);
            let sr = rate();
            let mut out: Vec<f32> = vec![db((rms[0] / 2048.0).sqrt() as f64), db((rms[1] / 2048.0).sqrt() as f64), db(pk[0] as f64), db(pk[1] as f64)];
            let edge = |i: usize| 25.0f32 * (20000.0f32 / 25.0).powf(i as f32 / BANDS as f32);
            let bin = sr / N as f32;
            for i in 0..BANDS {
                let (a, z) = (edge(i) / bin, edge(i + 1) / bin);
                let m = if z - a < 1.0 {
                    let c = (a + z) * 0.5; let j = c as usize; let f = c - j as f32;
                    b[j.min(N / 2 - 1)].norm() * (1.0 - f) + b[(j + 1).min(N / 2 - 1)].norm() * f
                } else { (a as usize..=(z as usize).min(N / 2 - 1)).map(|j| b[j].norm()).fold(0.0, f32::max) };
                out.push(db((m * 4.0 / N as f32) as f64));
            }
            if !send(out.iter().flat_map(|f| f.to_le_bytes()).collect()) { break; }
            thread::sleep(Duration::from_millis(16).saturating_sub(t.elapsed()));
        }
    });
}
