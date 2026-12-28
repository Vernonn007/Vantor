//! WASAPI exclusive output: the device runs at the file's own rate and the Windows mixer is not involved.
use crate::engine::{Output, Renderer, Rt};
use std::{
    mem::size_of,
    sync::{atomic::{AtomicBool, Ordering::*}, mpsc, Arc},
    thread::{self, JoinHandle},
};
use windows::{
    core::w,
    Win32::{
        Devices::FunctionDiscovery::{PKEY_Device_EnumeratorName, PKEY_Device_FriendlyName},
        Foundation::{CloseHandle, HANDLE, PROPERTYKEY, WAIT_OBJECT_0},
        Media::{Audio::*, KernelStreaming::{KSDATAFORMAT_SUBTYPE_PCM, WAVE_FORMAT_EXTENSIBLE}},
        System::{
            Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ},
            Threading::{AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW, CreateEventW, WaitForSingleObject},
        },
    },
};

/// (valid bits, container bits), best first. 24 bits hold every 16 and 24-bit file exactly.
const LAYOUTS: [(u16, u16); 4] = [(24, 32), (32, 32), (24, 24), (16, 16)];
const RATES: [u32; 8] = [384_000, 352_800, 192_000, 176_400, 96_000, 88_200, 48_000, 44_100];

pub struct Stream { stop: Arc<AtomicBool>, thread: Option<JoinHandle<()>> }
impl Drop for Stream {
    fn drop(&mut self) { self.stop.store(true, Release); if let Some(t) = self.thread.take() { let _ = t.join(); } }
}

struct Com;
impl Drop for Com { fn drop(&mut self) { unsafe { CoUninitialize() } } }
struct Event(HANDLE);
impl Drop for Event { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } } }

/// The file's own rate first, then the closest rates of the same family, then anything that works.
fn rates(want: u32) -> Vec<u32> {
    let base = if want % 11_025 == 0 { 44_100 } else { 48_000 };
    let mut v = vec![want];
    v.extend(RATES.iter().filter(|r| *r % base == 0 && **r < want));
    v.extend(RATES.iter().rev().filter(|r| *r % base == 0 && **r > want));
    v.extend(RATES.iter().filter(|r| *r % base != 0));
    v
}

fn format(rate: u32, valid: u16, container: u16) -> WAVEFORMATEXTENSIBLE {
    let align = 2 * container / 8;
    WAVEFORMATEXTENSIBLE {
        Format: WAVEFORMATEX { wFormatTag: WAVE_FORMAT_EXTENSIBLE as u16, nChannels: 2, nSamplesPerSec: rate, nAvgBytesPerSec: rate * align as u32, nBlockAlign: align, wBitsPerSample: container, cbSize: (size_of::<WAVEFORMATEXTENSIBLE>() - size_of::<WAVEFORMATEX>()) as u16 },
        Samples: WAVEFORMATEXTENSIBLE_0 { wValidBitsPerSample: valid },
        dwChannelMask: 3, SubFormat: KSDATAFORMAT_SUBTYPE_PCM,
    }
}

/// Float to little-endian integer PCM. A 16 or 24-bit sample that nothing has scaled comes out exactly as it went in.
/// `dither` is for 16-bit devices when the samples were changed on the way (volume, conversion).
pub fn pack(x: &[f32], valid: u16, container: u16, dither: Option<&mut u32>, out: &mut [u8]) {
    let bytes = container as usize / 8;
    let full = (1i64 << (valid - 1)) as f64;
    let shift = container - valid;
    let mut seed = dither;
    for (s, o) in x.iter().zip(out.chunks_exact_mut(bytes)) {
        let mut v = *s as f64 * full;
        if let Some(s) = seed.as_deref_mut() {
            let mut r = || { *s ^= *s << 13; *s ^= *s >> 17; *s ^= *s << 5; *s as f64 / u32::MAX as f64 };
            v += r() - r();
        }
        let i = (v.round().clamp(-full, full - 1.0) as i64) << shift;
        o.copy_from_slice(&i.to_le_bytes()[..bytes]);
    }
}

unsafe fn text(d: &IMMDevice, key: &PROPERTYKEY) -> String {
    d.OpenPropertyStore(STGM_READ).and_then(|p| p.GetValue(key)).map(|v| v.to_string()).unwrap_or_default()
}

/// The device with this name, or the default one, with whether it is the default. COM must be running on this thread.
pub unsafe fn find(wanted: Option<&str>) -> windows::core::Result<(IMMDevice, bool)> {
    let list: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let default = list.GetDefaultAudioEndpoint(eRender, eConsole)?;
    let Some(n) = wanted.filter(|n| *n != text(&default, &PKEY_Device_FriendlyName)) else { return Ok((default, true)) };
    let all = list.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
    for i in 0..all.GetCount()? { let d = all.Item(i)?; if text(&d, &PKEY_Device_FriendlyName) == n { return Ok((d, false)); } }
    Ok((default, true))
}

unsafe fn wireless(d: &IMMDevice) -> bool { text(d, &PKEY_Device_EnumeratorName).to_uppercase().starts_with("BTH") }

/// Whether this output is a Bluetooth device.
pub fn is_bluetooth(name: &str) -> bool {
    unsafe {
        let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok().then_some(Com);
        let r = find(Some(name)).is_ok_and(|(d, _)| wireless(&d));
        drop(com); r
    }
}

fn why(e: &windows::core::Error) -> String {
    match e.code() {
        AUDCLNT_E_DEVICE_IN_USE => "Another app is using this device on its own".into(),
        AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED => "Windows is set not to let apps take this device over".into(),
        AUDCLNT_E_UNSUPPORTED_FORMAT => "This device accepts no exclusive format VANTOR can send".into(),
        _ => format!("Windows said: {}", e.message()),
    }
}

/// Opens `wanted` (or the default device) as close to `rate` as it allows and starts pulling from `make`'s renderer.
pub fn open(wanted: Option<String>, rate: u32, rt: Arc<Rt>, make: impl FnOnce(u32) -> Renderer + Send + 'static) -> Result<(Stream, Output), String> {
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel();
    let halt = stop.clone();
    let thread = thread::Builder::new().name("vantor-exclusive".into()).spawn(move || unsafe {
        if let Err(e) = run(wanted, rate, &rt, make, &halt, &tx) {
            // Before start this is an answer; after it, the engine reopens the device.
            if tx.send(Err(why(&e))).is_err() { rt.failed.store(true, Release); }
        }
    }).map_err(|e| e.to_string())?;
    let s = Stream { stop, thread: Some(thread) };
    rx.recv().map_err(|_| "The device closed while opening".to_string())?.map(|o| (s, o))
}

unsafe fn run(wanted: Option<String>, rate: u32, rt: &Rt, make: impl FnOnce(u32) -> Renderer, stop: &AtomicBool, tx: &mpsc::Sender<Result<Output, String>>) -> windows::core::Result<()> {
    CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
    let _com = Com;
    let (dev, is_default) = find(wanted.as_deref())?;
    let name = text(&dev, &PKEY_Device_FriendlyName);
    let bluetooth = wireless(&dev);

    let mut client: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
    let mut pick = None;
    'found: for r in rates(rate) { for (v, c) in LAYOUTS {
        let f = format(r, v, c);
        let hr = client.IsFormatSupported(AUDCLNT_SHAREMODE_EXCLUSIVE, &f as *const _ as *const WAVEFORMATEX, None);
        if hr.0 == 0 { pick = Some((f, r, v, c)); break 'found; }
        if hr == AUDCLNT_E_DEVICE_IN_USE || hr == AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED { return Err(hr.into()); }
    } }
    let (fmt, hz, valid, container) = pick.ok_or(windows::core::Error::from(AUDCLNT_E_UNSUPPORTED_FORMAT))?;
    let pf = &fmt as *const _ as *const WAVEFORMATEX;

    let (mut normal, mut min) = (0i64, 0i64);
    client.GetDevicePeriod(Some(&mut normal), Some(&mut min))?;
    let mut period = normal.max(min).max(100_000);
    let mut init = client.Initialize(AUDCLNT_SHAREMODE_EXCLUSIVE, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, period, period, pf, None);
    if init.as_ref().is_err_and(|e| e.code() == AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED) {
        // The driver names the nearest buffer it can use; ask again with exactly that.
        period = (client.GetBufferSize()? as f64 * 1e7 / hz as f64).round() as i64;
        client = dev.Activate(CLSCTX_ALL, None)?;
        init = client.Initialize(AUDCLNT_SHAREMODE_EXCLUSIVE, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, period, period, pf, None);
    }
    init?;
    let ev = Event(CreateEventW(None, false, false, None)?);
    client.SetEventHandle(ev.0)?;
    let out: IAudioRenderClient = client.GetService()?;
    let frames = client.GetBufferSize()?;
    let (len, bytes) = (frames as usize * 2, frames as usize * 2 * container as usize / 8);
    let mut mix = vec![0f32; len];
    let mut seed = 0x9E37_79B9u32;
    let mut r = make(hz);
    let converted = hz != rate;

    let p = out.GetBuffer(frames)?;
    std::ptr::write_bytes(p, 0, bytes);
    out.ReleaseBuffer(frames, 0)?;
    let mut task = 0u32;
    let boost = AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task).ok();
    client.Start()?;
    let _ = tx.send(Ok(Output { is_default, device: name, rate: hz, channels: 2, format: format!("{valid}-bit integer"), exclusive: true, bits: valid, bluetooth }));

    let res = (|| -> windows::core::Result<()> {
        while !stop.load(Acquire) {
            if WaitForSingleObject(ev.0, 1000) != WAIT_OBJECT_0 { client.GetCurrentPadding()?; continue; }
            let p = out.GetBuffer(frames)?;
            r.render(&mut mix, 2);
            let touched = converted || !r.untouched();
            pack(&mix, valid, container, (touched && valid == 16).then_some(&mut seed), std::slice::from_raw_parts_mut(p, bytes));
            out.ReleaseBuffer(frames, 0)?;
        }
        Ok(())
    })();
    let _ = client.Stop();
    if let Some(b) = boost { let _ = AvRevertMmThreadCharacteristics(b); }
    if res.is_err() { rt.failed.store(true, Release); }
    Ok(())
}
