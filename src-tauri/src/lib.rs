mod analysis;
mod click;
mod decode;
mod engine;
mod exclusive;
mod library;
mod media;
mod online;
mod setup;
mod usage;

use analysis::Analysis;
use engine::{Cmd, Handle, Host, Repeat, State as Player};
use library::{Art, Db, Playlist, Track};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};
use std::{path::PathBuf, sync::{atomic::{AtomicBool, AtomicU64, Ordering::*}, Arc, OnceLock}, time::UNIX_EPOCH};
use tauri::{ipc::{Channel, InvokeResponseBody}, AppHandle, Emitter, Manager, State};

type R<T> = Result<T, String>;
fn e<E: std::fmt::Display>(x: E) -> String { x.to_string() }
fn now() -> i64 { std::time::SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }

struct App { db: Arc<Db>, audio: Handle, clicks: click::Clicker, viz: Arc<AtomicU64>, scanning: Arc<AtomicBool>, measuring: Arc<AtomicBool>, finding: Arc<AtomicBool>, fixing: Arc<AtomicBool> }

struct Bridge { app: AppHandle, db: Arc<Db>, media: Arc<OnceLock<media::Media>> }
impl Host for Bridge {
    fn path(&self, id: i64) -> Option<PathBuf> { self.db.path(id) }
    fn changed(&self, s: &Player) { if let Some(m) = self.media.get() { m.state(s); } let _ = self.app.emit("player", s); }
    fn position(&self, pos: f64, playing: bool) { if let Some(m) = self.media.get() { m.position(pos); } let _ = self.app.emit("position", (pos, playing)); }
    fn played(&self, id: i64) {
        let _ = self.db.c.lock().unwrap().execute("INSERT INTO plays VALUES(?,?)", params![id, now()]);
        let _ = self.app.emit("played", (id, now()));
    }
}

#[derive(Serialize)]
struct Library { tracks: Vec<Track>, arts: Vec<Art>, playlists: Vec<Playlist>, folders: Vec<String> }

fn folders(app: &AppHandle, db: &Db) -> Vec<String> {
    db.get("folders").and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| app.path().audio_dir().map(|p| vec![p.to_string_lossy().to_string()]).unwrap_or_default())
}

#[tauri::command(async)]
fn library(app: AppHandle, s: State<App>) -> R<Library> {
    Ok(Library { tracks: s.db.tracks()?, arts: s.db.arts()?, playlists: s.db.playlists()?, folders: folders(&app, &s.db) })
}

#[tauri::command(async)]
fn scan(app: AppHandle, s: State<App>) -> R<usize> {
    if s.scanning.swap(true, AcqRel) { return Ok(0); }
    let roots: Vec<PathBuf> = folders(&app, &s.db).into_iter().map(Into::into).collect();
    let r = s.db.scan(&roots, |d, n| { let _ = app.emit("scan", (d, n)); });
    if r.is_ok() {
        let mut at = scanned(&s.db);
        for f in roots.iter().filter(|f| f.exists()) { at.insert(f.to_string_lossy().to_string(), now()); }
        let _ = s.db.set("scanned", &json!(at).to_string());
    }
    s.scanning.store(false, Release);
    r
}

fn scanned(db: &Db) -> std::collections::HashMap<String, i64> { db.get("scanned").and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default() }
/// For every chosen folder: can it be reached, and when was it last read.
#[tauri::command(async)]
fn folder_info(app: AppHandle, s: State<App>) -> Vec<(String, bool, Option<i64>)> {
    let at = scanned(&s.db);
    folders(&app, &s.db).into_iter().map(|f| { let there = PathBuf::from(&f).exists(); let t = at.get(&f).copied(); (f, there, t) }).collect()
}

#[tauri::command(async)]
fn set_folders(s: State<App>, folders: Vec<String>) -> R<()> { s.db.set("folders", &json!(folders).to_string()) }
#[tauri::command(async)]
fn kv_get(s: State<App>, key: String) -> Option<String> { s.db.get(&key) }
#[tauri::command(async)]
fn kv_set(s: State<App>, key: String, value: String) -> R<()> { s.db.set(&key, &value) }

/// The click of Cover Flow and the wheel. Without a level it only gets ready.
#[tauri::command]
fn click(s: State<App>, level: Option<f32>) { s.clicks.send(level) }

#[tauri::command]
fn player(s: State<App>) -> Player { s.audio.state.lock().unwrap().clone() }

#[tauri::command]
fn command(s: State<App>, name: String, a: Value) -> R<()> {
    let ids = |v: &Value| v.as_array().map(|x| x.iter().filter_map(|i| i.as_i64()).collect::<Vec<_>>()).unwrap_or_default();
    let uid = || a["uid"].as_u64().ok_or("Missing queue item");
    let c = match name.as_str() {
        "play" => Cmd::Play(ids(&a["ids"]), a["index"].as_u64().unwrap_or(0) as usize, a["play"].as_bool().unwrap_or(true), a["pos"].as_f64().unwrap_or(0.0)),
        "toggle" => Cmd::Toggle, "next" => Cmd::Next, "prev" => Cmd::Prev, "clear" => Cmd::ClearNext,
        "playing" => Cmd::SetPlaying(a["on"].as_bool().unwrap_or(false)),
        "seek" => Cmd::Seek(a["pos"].as_f64().unwrap_or(0.0)),
        "volume" => Cmd::Volume(a["v"].as_f64().unwrap_or(0.7) as f32),
        "shuffle" => Cmd::Shuffle(a["on"].as_bool().unwrap_or(false)),
        "repeat" => Cmd::Repeat(match a["mode"].as_str() { Some("all") => Repeat::All, Some("one") => Repeat::One, _ => Repeat::Off }),
        "add" => Cmd::Add(ids(&a["ids"]), a["next"].as_bool().unwrap_or(false)),
        "remove" => Cmd::Remove(uid()?), "jump" => Cmd::Jump(uid()?),
        "move" => Cmd::Move(uid()?, a["to"].as_u64().unwrap_or(0) as usize),
        "exclusive" => Cmd::Exclusive(a["on"].as_bool().unwrap_or(false)),
        "device" => Cmd::Device(a["name"].as_str().map(String::from)),
        _ => return Err(format!("Unknown command {name}")),
    };
    s.audio.tx.send(c).map_err(e)
}

#[tauri::command(async)]
fn devices() -> Vec<String> { engine::devices() }

/// A minimised window stops drawing and hands back what memory it can. Music runs in Rust and doesn't notice.
fn rest(w: &tauri::Window, asleep: bool) {
    static LAST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if LAST.swap(asleep, AcqRel) == asleep { return; }
    let Some(v) = w.app_handle().get_webview_window(w.label()) else { return };
    let _ = v.with_webview(move |p| unsafe { let _ = p.controller().SetIsVisible(!asleep); });
    sparing(&v, asleep);
}

fn sparing(v: &tauri::WebviewWindow, on: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows::core::Interface;
    let _ = v.with_webview(move |p| unsafe {
        if let Ok(k) = p.controller().CoreWebView2().and_then(|k| k.cast::<ICoreWebView2_19>()) {
            let _ = k.SetMemoryUsageTargetLevel(if on { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL });
        }
    });
}

/// Browsing leaves hundreds of decoded covers behind, and the web view is slow to let go of them by itself.
/// The page asks for this once, a few seconds after the last input.
#[tauri::command(async)]
fn tidy(w: tauri::WebviewWindow) {
    if w.is_minimized().unwrap_or(false) { return; }
    sparing(&w, true);
    std::thread::sleep(std::time::Duration::from_millis(1500));
    if !w.is_minimized().unwrap_or(false) { sparing(&w, false); }
}

#[tauri::command]
fn viz_start(s: State<App>, ch: Channel<InvokeResponseBody>) {
    let mine = s.viz.fetch_add(1, AcqRel) + 1;
    let st = s.audio.state.clone();
    analysis::live(s.audio.rt.clone(), move || st.lock().unwrap().output.rate.max(1) as f32, s.viz.clone(), mine, move |b| ch.send(InvokeResponseBody::Raw(b)).is_ok());
}
#[tauri::command]
fn viz_stop(s: State<App>) { s.viz.fetch_add(1, AcqRel); }

#[tauri::command]
fn diagnostics(s: State<App>) -> Value {
    let p = s.audio.state.lock().unwrap();
    json!({ "underruns": s.audio.rt.underruns.load(Relaxed), "frames": s.audio.rt.consumed.load(Relaxed), "clicks": s.clicks.played.load(Relaxed), "clickReady": s.clicks.ready.load(Relaxed), "output": p.output, "sourceRate": p.source_rate, "resampling": p.resampling })
}

fn measure(db: &Db, id: i64) -> R<Analysis> {
    let hit = db.c.lock().unwrap().query_row("SELECT bpm,lufs,lra,tp,sp,energy,wave FROM analysis WHERE track=?", [id], |r| Ok(Analysis {
        bpm: r.get(0)?, lufs: r.get(1)?, lra: r.get(2)?, true_peak: r.get(3)?, sample_peak: r.get(4)?, energy: r.get(5)?, wave: r.get(6)? })).optional().map_err(e)?;
    if let Some(a) = hit { return Ok(a); }
    let a = analysis::analyse(&db.path(id).ok_or("This track is no longer in the library")?)?;
    db.c.lock().unwrap().execute("INSERT OR REPLACE INTO analysis VALUES(?,?,?,?,?,?,?,?)", params![id, a.bpm, a.lufs, a.lra, a.true_peak, a.sample_peak, a.energy, a.wave]).map_err(e)?;
    Ok(a)
}

#[tauri::command(async)]
fn analysis(s: State<App>, id: i64) -> R<Analysis> { measure(&s.db, id) }

/// Measures the whole library in the background with a few threads, leaving the rest of the CPU alone.
#[tauri::command(async)]
fn measure_all(app: AppHandle, s: State<App>) -> R<()> {
    if s.measuring.swap(true, AcqRel) { return Ok(()); }
    let ids: Vec<i64> = { let c = s.db.c.lock().unwrap(); let mut q = c.prepare("SELECT id FROM tracks WHERE id NOT IN (SELECT track FROM analysis)").map_err(e)?; let v = q.query_map([], |r| r.get(0)).map_err(e)?.filter_map(|x| x.ok()).collect(); v };
    let (next, done) = (AtomicU64::new(0), AtomicU64::new(0));
    let n = std::thread::available_parallelism().map_or(2, |n| (n.get() / 6).clamp(1, 4));
    std::thread::scope(|sc| for _ in 0..n { sc.spawn(|| while let Some(id) = ids.get(next.fetch_add(1, Relaxed) as usize) {
        let r = measure(&s.db, *id).ok();
        let d = done.fetch_add(1, Relaxed) + 1;
        let _ = app.emit("measured", json!({ "id": id, "done": d, "total": ids.len(), "bpm": r.as_ref().map(|a| a.bpm), "lufs": r.as_ref().map(|a| a.lufs), "energy": r.as_ref().map(|a| a.energy) }));
    }); });
    s.measuring.store(false, Release);
    Ok(())
}

/// Lyrics for a track: a file the listener chose, then the internet, then whatever the music file carries.
#[tauri::command(async)]
fn lyrics(s: State<App>, id: i64, again: Option<bool>) -> R<Value> {
    let found = |kind: &str, text: Option<String>, note: Option<String>| json!({ "kind": kind, "text": text, "note": note });
    let own = || s.db.c.lock().unwrap().query_row("SELECT text FROM lyrics WHERE track=?", [id], |r| r.get::<_, String>(0)).optional().map_err(e);
    let kept: Option<(Option<String>, String, i64)> = s.db.c.lock().unwrap().query_row("SELECT text,kind,at FROM lyrics_found WHERE track=?", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).optional().map_err(e)?;
    let again = again.unwrap_or(false);
    if let Some((t, k, at)) = &kept { if !again && (k != "none" || now() - at < 7 * 86400) { if k != "none" { return Ok(found(k, t.clone(), None)); } return Ok(match own()? { Some(t) => found("own", Some(t), None), None => found("none", None, None) }); } }
    if !again && s.db.get("lyrics_online").as_deref() == Some("off") { return Ok(match own()? { Some(t) => found("own", Some(t), None), None => found("off", None, None) }); }
    let (kind, text) = match online::lyrics(&s.db.song(id)?) {
        Ok(online::Lyrics::Text(t)) => ("online", Some(t)), Ok(online::Lyrics::Instrumental) => ("instrumental", None), Ok(online::Lyrics::None) => ("none", None),
        // Out of reach is not the same as not found, so nothing is remembered.
        Err(m) => return Ok(match (kept.filter(|k| k.0.is_some()), own()?) { (Some((t, k, _)), _) => found(&k, t, Some(m)), (_, Some(t)) => found("own", Some(t), Some(m)), _ => found("error", None, Some(m)) }),
    };
    s.db.c.lock().unwrap().execute("INSERT OR REPLACE INTO lyrics_found VALUES(?,?,?,?)", params![id, text, kind, now()]).map_err(e)?;
    if kind == "none" { if let Some(t) = own()? { return Ok(found("own", Some(t), None)); } }
    Ok(found(kind, text, None))
}
#[tauri::command(async)]
fn lyrics_import(s: State<App>, id: i64, path: String) -> R<()> {
    let t = std::fs::read_to_string(path).map_err(|_| "That file could not be read as text")?;
    if t.len() > 400_000 { return Err("That file is too large to be lyrics".into()); }
    s.db.c.lock().unwrap().execute("INSERT OR REPLACE INTO lyrics_found VALUES(?,?,'chosen',?)", params![id, t, now()]).map(|_| ()).map_err(e)
}

#[tauri::command(async)]
fn details_find(title: String, artist: String, album: String, duration: f64, whole: bool) -> R<Vec<online::Match>> { online::find(&online::Song { title, artist, album, duration }, whole) }

/// Saves corrections in the library and, only if asked, in the music files too. Returns what could not be written.
#[tauri::command(async)]
fn details_save(s: State<App>, ids: Vec<i64>, fix: library::Fix, cover: Option<String>, files: bool) -> R<Vec<String>> {
    let mut fix = fix;
    if let Some(u) = cover { fix.art = Some(s.db.add_art(&online::cover(&u)?)?); }
    s.db.fix(&ids, &fix)?;
    Ok(if files { ids.iter().filter_map(|i| s.db.write_tags(*i).err()).collect() } else { vec![] })
}
#[tauri::command(async)]
fn details_undo(s: State<App>, ids: Vec<i64>) -> R<()> { s.db.unfix(&ids) }

/// How many tracks a search would cover, and how many of those are already searched: [with gaps, searched, all, searched].
#[tauri::command(async)]
fn fix_counts(s: State<App>) -> R<[usize; 4]> { let (g, gd) = s.db.to_search(false, now())?; let (a, ad) = s.db.to_search(true, now())?; Ok([g.len() + gd, gd, a.len() + ad, ad]) }
#[tauri::command(async)]
fn fix_found(s: State<App>) -> R<Vec<(i64, Value)>> { Ok(s.db.found()?.into_iter().filter_map(|(i, m)| Some((i, serde_json::from_str(&m).ok()?))).collect()) }

fn pause(ms: u64, run: &AtomicBool) { let t = std::time::Instant::now(); while t.elapsed().as_millis() < ms as u128 && run.load(Acquire) { std::thread::sleep(std::time::Duration::from_millis(80)); } }

/// Looks tracks up one by one, slowly enough for the catalogue's limit of about 20 requests a minute. It only collects:
/// nothing changes until the listener has chosen.
#[tauri::command(async)]
fn fix_search(app: AppHandle, s: State<App>, on: bool, all: bool) -> R<()> {
    if !on { s.finding.store(false, Release); return Ok(()); }
    if s.finding.swap(true, AcqRel) { return Ok(()); }
    let (ids, before) = match s.db.to_search(all, now()) { Ok(v) => v, Err(x) => { s.finding.store(false, Release); return Err(x); } };
    let (db, run) = (s.db.clone(), s.finding.clone());
    std::thread::spawn(move || {
        let (total, mut i, mut slow, mut why) = (ids.len() + before, 0, 0, None::<String>);
        let tell = |i: usize, running: bool, note: &Option<String>, got: Value| { let _ = app.emit("finding", json!({ "done": i + before, "total": total, "running": running, "note": note, "got": got })); };
        tell(0, true, &None, Value::Null);
        while i < ids.len() && run.load(Acquire) {
            let t = std::time::Instant::now();
            match db.song(ids[i]).and_then(|q| online::find(&q, false)) {
                Ok(mut l) => {
                    slow = 0; l.truncate(6); let m = json!(l); db.keep_found(ids[i], &m.to_string(), now());
                    i += 1; tell(i, true, &None, json!([ids[i - 1], m]));
                    if i < ids.len() { pause(3200u64.saturating_sub(t.elapsed().as_millis() as u64), &run); }
                }
                // Refused or offline: wait and try the same track again, but not for ever.
                Err(m) => { slow += 1; if slow > 4 { why = Some(m); break; } tell(i, true, &Some(format!("{m} Waiting to try again.")), Value::Null); pause(15_000 * slow, &run); }
            }
        }
        run.store(false, Release); tell(i, false, &why, Value::Null);
    });
    Ok(())
}

#[derive(serde::Deserialize)]
struct Chosen { id: i64, fix: library::Fix, cover: Option<String> }
/// Applies what was chosen, track by track. A track that fails is reported and the rest carry on.
#[tauri::command(async)]
fn fix_apply(app: AppHandle, s: State<App>, items: Vec<Chosen>, files: bool) -> R<()> {
    if s.fixing.swap(true, AcqRel) { return Err("Fixes are already being saved.".into()); }
    let (db, run) = (s.db.clone(), s.fixing.clone());
    std::thread::spawn(move || {
        let (total, mut done, mut failed, mut covers) = (items.len(), vec![], Vec::<String>::new(), std::collections::HashMap::<String, String>::new());
        for (i, c) in items.into_iter().enumerate() {
            if !run.load(Acquire) { break; }
            let mut fix = c.fix; let mut miss = None;
            if let Some(u) = c.cover {
                match covers.get(&u).cloned().map_or_else(|| online::cover(&u).and_then(|b| db.add_art(&b)), Ok) { Ok(a) => { covers.insert(u, a.clone()); fix.art = Some(a); } Err(m) => miss = Some(m) }
            }
            let name = db.song(c.id).map(|q| q.title).unwrap_or_default();
            match db.fix(&[c.id], &fix) {
                Ok(()) => { done.push(c.id); if let Some(m) = miss { failed.push(format!("{name}: {m}")); } if files { if let Err(m) = db.write_tags(c.id) { failed.push(format!("{m} Its new details are kept in VANTOR.")); } } }
                Err(m) => failed.push(format!("{name}: {m}")),
            }
            let _ = app.emit("fixing", json!({ "done": i + 1, "total": total, "running": true, "ids": [], "failed": failed, "files": files }));
        }
        run.store(false, Release);
        let _ = app.emit("fixing", json!({ "done": done.len(), "total": total, "running": false, "ids": done, "failed": failed, "files": files }));
    });
    Ok(())
}
#[tauri::command]
fn fix_stop(s: State<App>) { s.fixing.store(false, Release); }
#[tauri::command(async)]
fn favourite(s: State<App>, id: i64, on: bool) -> R<()> {
    let c = s.db.c.lock().unwrap();
    if on { c.execute("INSERT OR IGNORE INTO favs VALUES(?,?)", params![id, now()]) } else { c.execute("DELETE FROM favs WHERE track=?", [id]) }.map(|_| ()).map_err(e)
}
#[tauri::command(async)]
fn history(s: State<App>) -> R<Vec<(i64, i64)>> {
    let c = s.db.c.lock().unwrap();
    let mut q = c.prepare("SELECT track, at FROM plays ORDER BY at DESC LIMIT 2000").map_err(e)?;
    let v = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(e)?.collect::<Result<_, _>>().map_err(e)?; Ok(v)
}
#[tauri::command(async)]
fn playlist(s: State<App>, op: String, id: Option<i64>, name: Option<String>, tracks: Option<Vec<i64>>) -> R<Vec<Playlist>> {
    {
        let mut c = s.db.c.lock().unwrap();
        let tx = c.transaction().map_err(e)?;
        let id = match op.as_str() {
            "create" => { tx.execute("INSERT INTO playlists(name) VALUES(?)", [name.clone().unwrap_or("New playlist".into())]).map_err(e)?; tx.last_insert_rowid() }
            _ => id.ok_or("Missing playlist")?,
        };
        match op.as_str() {
            "rename" => { tx.execute("UPDATE playlists SET name=? WHERE id=?", params![name.unwrap_or_default(), id]).map_err(e)?; }
            "delete" => { tx.execute("DELETE FROM playlists WHERE id=?", [id]).map_err(e)?; }
            "set" => { tx.execute("DELETE FROM playlist_tracks WHERE playlist=?", [id]).map_err(e)?; }
            _ => {}
        }
        for t in tracks.unwrap_or_default() { tx.execute("INSERT INTO playlist_tracks VALUES(?1,?2,(SELECT COALESCE(MAX(pos),0)+1 FROM playlist_tracks WHERE playlist=?1))", params![id, t]).map_err(e)?; }
        tx.commit().map_err(e)?;
    }
    s.db.playlists()
}
#[tauri::command(async)]
fn write_theme(path: String, text: String) -> R<()> { std::fs::write(path, text).map_err(e) }
#[tauri::command(async)]
fn read_theme(path: String) -> R<String> {
    if std::fs::metadata(&path).map_err(e)?.len() > 200_000 { return Err("That file is too large to be a VANTOR theme".into()); }
    std::fs::read_to_string(path).map_err(|_| "That file could not be read as text".into())
}

pub fn run() {
    if !setup::webview_ready() { return; }
    let ctx = tauri::generate_context!();
    if setup::wanted().is_some() { return setup::run(ctx); }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol("vart", |ctx, req, res| {
            let app = ctx.app_handle().clone();
            let path = req.uri().path().trim_start_matches('/').to_string();
            tauri::async_runtime::spawn_blocking(move || {
                let mut it = path.split('/');
                let hit = app.try_state::<App>().and_then(|s| s.db.art_file(it.next().unwrap_or(""), it.next().unwrap_or("600")));
                let b = tauri::http::Response::builder().header("Access-Control-Allow-Origin", "*");
                res.respond(match hit {
                    Some((d, m)) => b.header("Content-Type", m).header("Cache-Control", "max-age=31536000, immutable").body(d),
                    None => b.status(404).body(vec![]),
                }.unwrap());
            });
        })
        .setup(|app| {
            let dir = std::env::var_os("VANTOR_DATA").map(PathBuf::from).unwrap_or(app.path().app_data_dir()?);
            let db = Arc::new(Db::open(dir)?);
            let keys = Arc::new(OnceLock::new());
            let audio = engine::start(Bridge { app: app.handle().clone(), db: db.clone(), media: keys.clone() });
            if let Some(h) = app.get_webview_window("main").and_then(|w| w.hwnd().ok()) {
                let d = db.clone();
                // Without media keys the player still works, so a failure here is not fatal.
                match media::start(h.0 as isize, audio.tx.clone(), move |id| d.info(id)) { Ok(m) => { let _ = keys.set(m); } Err(e) => eprintln!("Media keys are not available: {e}") }
            }
            let clicks = click::Clicker::start(audio.state.clone());
            app.manage(App { db, audio, clicks, viz: Default::default(), scanning: Default::default(), measuring: Default::default(), finding: Default::default(), fixing: Default::default() });
            Ok(())
        })
        .on_window_event(|w, ev| {
            if let tauri::WindowEvent::Resized(_) = ev { rest(w, w.is_minimized().unwrap_or(false)); }
        })
        .invoke_handler(tauri::generate_handler![click, library, tidy, scan, set_folders, folder_info, kv_get, kv_set, player, command, devices, viz_start, viz_stop, diagnostics,
            analysis, measure_all, lyrics, lyrics_import, details_find, details_save, details_undo, fix_counts, fix_found, fix_search, fix_apply, fix_stop, favourite, history, playlist, write_theme, read_theme, setup::version, setup::update_from, usage::usage])
        .run(ctx)
        .expect("VANTOR could not start");
}
