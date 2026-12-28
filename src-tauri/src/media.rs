//! Media keys, headset buttons and the Windows media overlay.
use crate::engine::{Cmd, State};
use std::sync::mpsc::{channel, Sender};
use windows::{
    core::{factory, HSTRING},
    Foundation::{TimeSpan, TypedEventHandler},
    Media::{MediaPlaybackStatus, MediaPlaybackType, PlaybackPositionChangeRequestedEventArgs, SystemMediaTransportControls, SystemMediaTransportControlsButton as B, SystemMediaTransportControlsButtonPressedEventArgs, SystemMediaTransportControlsTimelineProperties},
    Storage::Streams::{DataWriter, InMemoryRandomAccessStream, RandomAccessStreamReference},
    Win32::{Foundation::HWND, System::WinRT::ISystemMediaTransportControlsInterop},
};

pub struct Info { pub title: String, pub artist: String, pub album: String, pub duration: f64, pub art: Option<Vec<u8>> }
enum Msg { State(Option<i64>, bool, f64), Pos(f64) }
#[derive(Clone)]
pub struct Media(Sender<Msg>);

impl Media {
    pub fn state(&self, s: &State) { let _ = self.0.send(Msg::State(s.queue.get(s.index).map(|q| q.id), s.playing, s.pos)); }
    pub fn position(&self, p: f64) { let _ = self.0.send(Msg::Pos(p)); }
}

const fn span(s: f64) -> TimeSpan { TimeSpan { Duration: (s * 1e7) as i64 } }

/// `hwnd` is VANTOR's own window. `info` looks a track up when it changes. Runs apart from the audio thread.
pub fn start(hwnd: isize, cmd: Sender<Cmd>, info: impl Fn(i64) -> Option<Info> + Send + 'static) -> Result<Media, String> {
    let c: SystemMediaTransportControls = (|| unsafe {
        factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?.GetForWindow(HWND(hwnd as *mut _))
    })().map_err(|e: windows::core::Error| e.message())?;
    let t2 = cmd.clone();
    (|| -> windows::core::Result<()> {
        c.SetIsEnabled(true)?; c.SetIsPlayEnabled(true)?; c.SetIsPauseEnabled(true)?; c.SetIsNextEnabled(true)?; c.SetIsPreviousEnabled(true)?; c.SetIsStopEnabled(true)?;
        c.ButtonPressed(&TypedEventHandler::new(move |_, a: windows::core::Ref<SystemMediaTransportControlsButtonPressedEventArgs>| {
            if let Some(a) = a.as_ref() {
                let m = match a.Button()? { B::Play => Cmd::SetPlaying(true), B::Pause | B::Stop => Cmd::SetPlaying(false), B::Next => Cmd::Next, B::Previous => Cmd::Prev, _ => return Ok(()) };
                let _ = cmd.send(m);
            }
            Ok(())
        }))?;
        c.PlaybackPositionChangeRequested(&TypedEventHandler::new(move |_, a: windows::core::Ref<PlaybackPositionChangeRequestedEventArgs>| {
            if let Some(a) = a.as_ref() { let _ = t2.send(Cmd::Seek(a.RequestedPlaybackPosition()?.Duration as f64 / 1e7)); }
            Ok(())
        }))?;
        Ok(())
    })().map_err(|e| e.message())?;
    let (tx, rx) = channel();
    std::thread::Builder::new().name("vantor-media".into()).spawn(move || {
        let (mut shown, mut len, mut sent) = (None, 0.0, -10.0f64);
        while let Ok(mut m) = rx.recv() {
            // Skip to the newest state when several are waiting, but never lose a track change behind a position.
            while let Ok(n) = rx.try_recv() { if matches!(n, Msg::State(..)) || matches!(m, Msg::Pos(_)) { m = n; } }
            let _ = (|| -> windows::core::Result<()> {
                let pos = match m {
                    Msg::Pos(p) => { if (p - sent).abs() < 4.0 { return Ok(()); } p }
                    Msg::State(id, playing, pos) => {
                        c.SetPlaybackStatus(if id.is_none() { MediaPlaybackStatus::Closed } else if playing { MediaPlaybackStatus::Playing } else { MediaPlaybackStatus::Paused })?;
                        if id != shown {
                            shown = id;
                            let d = c.DisplayUpdater()?;
                            d.ClearAll()?;
                            if let Some(i) = id.and_then(&info) {
                                len = i.duration;
                                d.SetType(MediaPlaybackType::Music)?;
                                let p = d.MusicProperties()?;
                                p.SetTitle(&HSTRING::from(i.title))?; p.SetArtist(&HSTRING::from(i.artist))?; p.SetAlbumTitle(&HSTRING::from(i.album))?;
                                if let Some(b) = i.art {
                                    let s = InMemoryRandomAccessStream::new()?;
                                    let w = DataWriter::CreateDataWriter(&s)?;
                                    w.WriteBytes(&b)?; w.StoreAsync()?.join()?; w.DetachStream()?; s.Seek(0)?;
                                    d.SetThumbnail(&RandomAccessStreamReference::CreateFromStream(&s)?)?;
                                }
                            }
                            d.Update()?;
                        }
                        pos
                    }
                };
                sent = pos;
                let t = SystemMediaTransportControlsTimelineProperties::new()?;
                t.SetStartTime(span(0.0))?; t.SetMinSeekTime(span(0.0))?; t.SetEndTime(span(len))?; t.SetMaxSeekTime(span(len))?; t.SetPosition(span(pos.min(len)))?;
                c.UpdateTimelineProperties(&t)
            })();
        }
    }).map_err(|e| e.to_string())?;
    Ok(Media(tx))
}
