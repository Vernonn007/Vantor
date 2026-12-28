//! Library scan, artwork store and SQLite persistence.
use lofty::{file::{AudioFile, TaggedFileExt}, picture::PictureType, prelude::{Accessor, ItemKey}, probe::Probe};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::{collections::{HashMap, HashSet}, fs, path::{Path, PathBuf}, sync::{atomic::{AtomicUsize, Ordering::*}, Mutex}, time::UNIX_EPOCH};

pub struct Db { pub c: Mutex<Connection>, pub dir: PathBuf }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    id: i64, path: String, title: String, artist: String, album: String, album_artist: String, year: Option<i64>, genre: Option<String>,
    no: Option<i64>, disc: Option<i64>, duration: f64, rate: u32, bits: Option<u32>, channels: u32, bitrate: u32, codec: String,
    art: Option<String>, added: i64, single: bool, fav: bool, plays: i64, last: Option<i64>,
    bpm: Option<f64>, lufs: Option<f64>, energy: Option<f64>, has_lyrics: bool, fixed: bool,
}

#[derive(Serialize)]
pub struct Art { id: String, w: u32, h: u32, colors: Vec<String> }
#[derive(Serialize)]
pub struct Playlist { id: i64, name: String, tracks: Vec<i64> }

struct Read {
    path: String, mtime: i64, title: String, artist: String, album: String, album_artist: String, year: Option<i64>, genre: Option<String>,
    no: Option<u32>, disc: Option<u32>, duration: f64, rate: u32, bits: Option<u8>, channels: u8, bitrate: u32, codec: String,
    art: Option<String>, single: bool, lyrics: Option<String>,
}

/// Corrections live beside the tags read from the file and win over them, so a rescan keeps them and undoing is possible.
const APPLY: &str = "UPDATE tracks SET title=COALESCE(f.title,tracks.title), artist=COALESCE(f.artist,tracks.artist), album=COALESCE(f.album,tracks.album), album_artist=COALESCE(f.album_artist,tracks.album_artist),
    year=COALESCE(f.year,tracks.year), genre=COALESCE(f.genre,tracks.genre), no=COALESCE(f.no,tracks.no), disc=COALESCE(f.disc,tracks.disc), art=COALESCE(f.art,tracks.art), single=CASE WHEN f.album IS NULL THEN tracks.single ELSE 0 END
    FROM fixes f WHERE f.track=tracks.id";

#[derive(serde::Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Fix { pub title: Option<String>, pub artist: Option<String>, pub album: Option<String>, pub album_artist: Option<String>, pub year: Option<i64>, pub genre: Option<String>, pub no: Option<i64>, pub disc: Option<i64>, #[serde(skip)] pub art: Option<String> }

type R<T> = Result<T, String>;
fn e<E: std::fmt::Display>(x: E) -> String { x.to_string() }

/// Windows ignores case in paths, so this does too.
fn within(p: &Path, dir: &Path) -> bool {
    let l = |x: &Path| PathBuf::from(x.to_string_lossy().to_lowercase());
    l(p).starts_with(l(dir))
}
/// A folder inside another chosen folder is read once, with the outer one.
fn outermost(roots: &[PathBuf]) -> Vec<&PathBuf> {
    roots.iter().enumerate().filter(|(i, r)| !roots.iter().enumerate().any(|(j, o)| i != &j && within(r, o) && (!within(o, r) || j < *i))).map(|(_, r)| r).collect()
}

impl Db {
    pub fn open(dir: PathBuf) -> R<Self> {
        fs::create_dir_all(dir.join("art")).map_err(e)?;
        let c = Connection::open(dir.join("vantor.db")).map_err(e)?;
        c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA foreign_keys=ON;
            CREATE TABLE IF NOT EXISTS tracks(id INTEGER PRIMARY KEY, path TEXT UNIQUE NOT NULL, mtime INTEGER, title TEXT, artist TEXT, album TEXT, album_artist TEXT,
                year INTEGER, genre TEXT, no INTEGER, disc INTEGER, duration REAL, rate INTEGER, bits INTEGER, channels INTEGER, bitrate INTEGER, codec TEXT, art TEXT, added INTEGER, single INTEGER);
            CREATE TABLE IF NOT EXISTS art(id TEXT PRIMARY KEY, w INTEGER, h INTEGER, colors TEXT, mime TEXT);
            CREATE TABLE IF NOT EXISTS analysis(track INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE, bpm REAL, lufs REAL, lra REAL, tp REAL, sp REAL, energy REAL, wave BLOB);
            CREATE TABLE IF NOT EXISTS plays(track INTEGER REFERENCES tracks(id) ON DELETE CASCADE, at INTEGER);
            CREATE INDEX IF NOT EXISTS plays_t ON plays(track, at);
            CREATE TABLE IF NOT EXISTS favs(track INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE, at INTEGER);
            CREATE TABLE IF NOT EXISTS lyrics(track INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE, text TEXT);
            CREATE TABLE IF NOT EXISTS lyrics_found(track INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE, text TEXT, kind TEXT, at INTEGER);
            CREATE TABLE IF NOT EXISTS fixes(track INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE, title TEXT, artist TEXT, album TEXT, album_artist TEXT, year INTEGER, genre TEXT, no INTEGER, disc INTEGER, art TEXT);
            CREATE TABLE IF NOT EXISTS found(track INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE, matches TEXT, at INTEGER);
            CREATE TABLE IF NOT EXISTS looked_up(track INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE, at INTEGER);
            CREATE TABLE IF NOT EXISTS playlists(id INTEGER PRIMARY KEY, name TEXT);
            CREATE TABLE IF NOT EXISTS playlist_tracks(playlist INTEGER REFERENCES playlists(id) ON DELETE CASCADE, track INTEGER REFERENCES tracks(id) ON DELETE CASCADE, pos INTEGER);
            CREATE TABLE IF NOT EXISTS kv(key TEXT PRIMARY KEY, value TEXT);").map_err(e)?;
        Ok(Self { c: Mutex::new(c), dir })
    }
    pub fn get(&self, k: &str) -> Option<String> { self.c.lock().unwrap().query_row("SELECT value FROM kv WHERE key=?", [k], |r| r.get(0)).optional().ok().flatten() }
    pub fn set(&self, k: &str, v: &str) -> R<()> { self.c.lock().unwrap().execute("INSERT INTO kv VALUES(?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value", [k, v]).map(|_| ()).map_err(e) }
    pub fn path(&self, id: i64) -> Option<PathBuf> { self.c.lock().unwrap().query_row("SELECT path FROM tracks WHERE id=?", [id], |r| r.get::<_, String>(0)).ok().map(Into::into) }

    /// What the Windows media overlay shows for a track.
    pub fn info(&self, id: i64) -> Option<crate::media::Info> {
        let (title, artist, album, duration, art): (String, String, String, f64, Option<String>) = self.c.lock().unwrap()
            .query_row("SELECT title,artist,album,duration,art FROM tracks WHERE id=?", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).ok()?;
        Some(crate::media::Info { title, artist, album, duration, art: art.and_then(|a| self.art_file(&a, "600")).map(|x| x.0) })
    }

    pub fn tracks(&self) -> R<Vec<Track>> {
        let c = self.c.lock().unwrap();
        let mut s = c.prepare("SELECT t.*, f.track IS NOT NULL, (SELECT COUNT(*) FROM plays WHERE track=t.id), (SELECT MAX(at) FROM plays WHERE track=t.id), a.bpm, a.lufs, a.energy, l.track IS NOT NULL, x.track IS NOT NULL
            FROM tracks t LEFT JOIN favs f ON f.track=t.id LEFT JOIN analysis a ON a.track=t.id LEFT JOIN lyrics l ON l.track=t.id LEFT JOIN fixes x ON x.track=t.id").map_err(e)?;
        let v = s.query_map([], |r| Ok(Track {
            id: r.get(0)?, path: r.get(1)?, title: r.get(3)?, artist: r.get(4)?, album: r.get(5)?, album_artist: r.get(6)?, year: r.get(7)?, genre: r.get(8)?, no: r.get(9)?, disc: r.get(10)?,
            duration: r.get(11)?, rate: r.get(12)?, bits: r.get(13)?, channels: r.get(14)?, bitrate: r.get(15)?, codec: r.get(16)?, art: r.get(17)?, added: r.get(18)?, single: r.get(19)?,
            fav: r.get(20)?, plays: r.get(21)?, last: r.get(22)?, bpm: r.get(23)?, lufs: r.get(24)?, energy: r.get(25)?, has_lyrics: r.get(26)?, fixed: r.get(27)?,
        })).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        Ok(v)
    }
    pub fn arts(&self) -> R<Vec<Art>> {
        let c = self.c.lock().unwrap();
        let mut s = c.prepare("SELECT id,w,h,colors FROM art").map_err(e)?;
        let v = s.query_map([], |r| Ok(Art { id: r.get(0)?, w: r.get(1)?, h: r.get(2)?, colors: r.get::<_, String>(3)?.split(',').map(String::from).collect() })).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        Ok(v)
    }
    pub fn playlists(&self) -> R<Vec<Playlist>> {
        let c = self.c.lock().unwrap();
        let mut s = c.prepare("SELECT id,name FROM playlists ORDER BY name COLLATE NOCASE").map_err(e)?;
        let l: Vec<(i64, String)> = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        let mut t = c.prepare("SELECT track FROM playlist_tracks WHERE playlist=? ORDER BY pos").map_err(e)?;
        l.into_iter().map(|(id, name)| Ok(Playlist { id, name, tracks: t.query_map([id], |r| r.get(0)).map_err(e)?.collect::<Result<_, _>>().map_err(e)? })).collect()
    }

    /// Reads new and changed files, drops missing ones. Returns how many tracks changed.
    pub fn scan(&self, roots: &[PathBuf], progress: impl Fn(usize, usize) + Sync) -> R<usize> {
        const EXT: [&str; 8] = ["flac", "mp3", "m4a", "aac", "ogg", "wav", "aiff", "aif"];
        let known: HashMap<String, i64> = {
            let c = self.c.lock().unwrap();
            let mut s = c.prepare("SELECT path,mtime FROM tracks").map_err(e)?;
            let m = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(e)?.collect::<Result<_, _>>().map_err(e)?; m
        };
        let (mut seen, mut todo) = (HashSet::new(), vec![]);
        for root in outermost(roots) {
            for f in walkdir::WalkDir::new(root).into_iter().filter_map(|x| x.ok()).filter(|f| f.file_type().is_file()) {
                if !f.path().extension().and_then(|x| x.to_str()).is_some_and(|x| EXT.contains(&x.to_ascii_lowercase().as_str())) { continue; }
                let p = f.path().to_string_lossy().to_string();
                let m = f.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
                if known.get(&p) != Some(&m) { todo.push((p.clone(), m)); }
                seen.insert(p);
            }
        }
        // Songs in a folder that cannot be reached right now, such as one on an unplugged drive, stay with their play counts and playlists.
        let away: Vec<&PathBuf> = roots.iter().filter(|r| !r.exists()).collect();
        let gone: Vec<&String> = known.keys().filter(|k| !seen.contains(*k) && !away.iter().any(|r| within(Path::new(k.as_str()), r))).collect();
        let (next, done, arts) = (AtomicUsize::new(0), AtomicUsize::new(0), Mutex::new(HashSet::<String>::new()));
        let out = Mutex::new(Vec::with_capacity(todo.len()));
        let threads = std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).clamp(2, 10));
        std::thread::scope(|s| for _ in 0..threads {
            s.spawn(|| while let Some((p, m)) = todo.get(next.fetch_add(1, Relaxed)) {
                if let Ok(t) = self.read(p, *m, &arts) { out.lock().unwrap().push(t); }
                let d = done.fetch_add(1, Relaxed) + 1;
                if d % 12 == 0 || d == todo.len() { progress(d, todo.len()); }
            });
        });
        let out = out.into_inner().unwrap();
        let now = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        let mut c = self.c.lock().unwrap();
        let tx = c.transaction().map_err(e)?;
        for g in &gone { tx.execute("DELETE FROM tracks WHERE path=?", [g]).map_err(e)?; }
        for t in &out {
            tx.execute("INSERT INTO tracks(path,mtime,title,artist,album,album_artist,year,genre,no,disc,duration,rate,bits,channels,bitrate,codec,art,added,single)
                VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19)
                ON CONFLICT(path) DO UPDATE SET mtime=?2,title=?3,artist=?4,album=?5,album_artist=?6,year=?7,genre=?8,no=?9,disc=?10,duration=?11,rate=?12,bits=?13,channels=?14,bitrate=?15,codec=?16,art=?17,single=?19",
                params![t.path, t.mtime, t.title, t.artist, t.album, t.album_artist, t.year, t.genre, t.no, t.disc, t.duration, t.rate, t.bits, t.channels, t.bitrate, t.codec, t.art, t.mtime.min(now), t.single]).map_err(e)?;
            let id: i64 = tx.query_row("SELECT id FROM tracks WHERE path=?", [&t.path], |r| r.get(0)).map_err(e)?;
            tx.execute("DELETE FROM analysis WHERE track=?", [id]).map_err(e)?;
            if let Some(l) = &t.lyrics { tx.execute("INSERT OR REPLACE INTO lyrics VALUES(?,?)", params![id, l]).map_err(e)?; }
        }
        if !out.is_empty() { tx.execute(APPLY, []).map_err(e)?; }
        tx.commit().map_err(e)?;
        Ok(out.len() + gone.len())
    }

    fn read(&self, path: &str, mtime: i64, arts: &Mutex<HashSet<String>>) -> R<Read> {
        let p = Path::new(path);
        let f = Probe::open(p).map_err(e)?.read().map_err(e)?;
        let pr = f.properties();
        let tag = f.primary_tag().or_else(|| f.first_tag());
        let stem = p.file_stem().map_or(String::new(), |s| s.to_string_lossy().to_string());
        let clean = |s: Option<String>| s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let get = |k: ItemKey| clean(tag.and_then(|t| t.get_string(&k)).map(String::from));
        let title = clean(tag.and_then(|t| t.title()).map(|s| s.to_string())).unwrap_or(stem);
        let artist = clean(tag.and_then(|t| t.artist()).map(|s| s.to_string())).unwrap_or("Unknown artist".into());
        let first = |s: &str| s.split(';').next().unwrap_or(s).trim().to_string();
        let album = clean(tag.and_then(|t| t.album()).map(|s| s.to_string()));
        let year = get(ItemKey::RecordingDate).or(get(ItemKey::Year)).or(get(ItemKey::OriginalReleaseDate)).and_then(|y| y.get(..4)?.parse().ok());
        let art = tag.and_then(|t| t.pictures().iter().find(|x| x.pic_type() == PictureType::CoverFront).or(t.pictures().first()))
            .and_then(|x| self.store_art(x.data(), arts).ok());
        let side = fs::read_to_string(p.with_extension("lrc")).ok();
        Ok(Read {
            path: path.into(), mtime, artist: artist.split(';').map(str::trim).collect::<Vec<_>>().join(", "),
            album_artist: first(&get(ItemKey::AlbumArtist).unwrap_or(artist)), single: album.is_none(), album: album.unwrap_or(title.clone()), title,
            year, genre: clean(tag.and_then(|t| t.genre()).map(|s| s.to_string())), no: tag.and_then(|t| t.track()), disc: tag.and_then(|t| t.disk()),
            duration: pr.duration().as_secs_f64(), rate: pr.sample_rate().unwrap_or(0), bits: pr.bit_depth(), channels: pr.channels().unwrap_or(2), bitrate: pr.audio_bitrate().unwrap_or(0),
            codec: p.extension().map_or(String::new(), |x| x.to_string_lossy().to_uppercase()), art, lyrics: side.or(get(ItemKey::Lyrics)),
        })
    }

    pub fn song(&self, id: i64) -> R<crate::online::Song> {
        self.c.lock().unwrap().query_row("SELECT title,artist,album,duration FROM tracks WHERE id=?", [id], |r| Ok(crate::online::Song { title: r.get(0)?, artist: r.get(1)?, album: r.get(2)?, duration: r.get(3)? })).map_err(|_| "This track is no longer in the library".into())
    }
    pub fn add_art(&self, data: &[u8]) -> R<String> { self.store_art(data, &Mutex::new(HashSet::new())).map_err(|_| "That cover is not a picture VANTOR can read".into()) }

    pub fn fix(&self, ids: &[i64], f: &Fix) -> R<()> {
        let t = |s: &Option<String>| s.as_ref().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let mut c = self.c.lock().unwrap(); let tx = c.transaction().map_err(e)?;
        for id in ids {
            tx.execute("INSERT INTO fixes VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10) ON CONFLICT(track) DO UPDATE SET title=COALESCE(?2,title), artist=COALESCE(?3,artist), album=COALESCE(?4,album), album_artist=COALESCE(?5,album_artist),
                year=COALESCE(?6,year), genre=COALESCE(?7,genre), no=COALESCE(?8,no), disc=COALESCE(?9,disc), art=COALESCE(?10,art)",
                params![id, t(&f.title), t(&f.artist), t(&f.album), t(&f.album_artist), f.year, t(&f.genre), f.no, f.disc, f.art]).map_err(e)?;
            tx.execute(&format!("{APPLY} AND tracks.id=?"), [id]).map_err(e)?;
            // A track with a new name deserves another look for lyrics.
            if f.title.is_some() || f.artist.is_some() { tx.execute("DELETE FROM lyrics_found WHERE track=? AND kind='none'", [id]).map_err(e)?; }
        }
        tx.commit().map_err(e)
    }

    /// Forgets corrections and reads the file's own tags again.
    pub fn unfix(&self, ids: &[i64]) -> R<()> {
        for id in ids {
            let (path, mtime): (String, i64) = self.c.lock().unwrap().query_row("SELECT path,mtime FROM tracks WHERE id=?", [id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(e)?;
            let t = self.read(&path, mtime, &Mutex::new(HashSet::new())).map_err(|_| format!("{path} could not be read"))?;
            let c = self.c.lock().unwrap();
            c.execute("DELETE FROM fixes WHERE track=?", [id]).map_err(e)?;
            c.execute("UPDATE tracks SET title=?2,artist=?3,album=?4,album_artist=?5,year=?6,genre=?7,no=?8,disc=?9,art=?10,single=?11 WHERE id=?1",
                params![id, t.title, t.artist, t.album, t.album_artist, t.year, t.genre, t.no, t.disc, t.art, t.single]).map_err(e)?;
        }
        Ok(())
    }

    /// Writes the library's details into the music file. The work happens on a copy, which only replaces the original
    /// once every sample in it has been compared.
    pub fn write_tags(&self, id: i64) -> R<()> {
        use lofty::{config::WriteOptions, picture::{MimeType, Picture}, tag::Tag};
        let (path, f): (PathBuf, Fix) = self.c.lock().unwrap().query_row("SELECT path,title,artist,album,album_artist,year,genre,no,disc,art FROM tracks WHERE id=?", [id], |r| Ok((r.get::<_, String>(0)?.into(),
            Fix { title: r.get(1)?, artist: r.get(2)?, album: r.get(3)?, album_artist: r.get(4)?, year: r.get(5)?, genre: r.get(6)?, no: r.get(7)?, disc: r.get(8)?, art: r.get(9)? }))).map_err(e)?;
        let new_art = self.c.lock().unwrap().query_row("SELECT art FROM fixes WHERE track=?", [id], |r| r.get::<_, Option<String>>(0)).optional().map_err(e)?.flatten();
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        // Not a music extension, so a scan running at the same moment passes it by.
        let copy = path.with_file_name(format!("{name}.vantor-copy"));
        if !intact(&path) { return Err(format!("{name} is slightly damaged, so nothing was written into it.")); }
        let work = || -> R<()> {
            fs::copy(&path, &copy).map_err(|x| format!("{name} could not be copied: {x}"))?;
            let mut file = fs::OpenOptions::new().read(true).write(true).open(&copy).map_err(e)?;
            let mut tf = Probe::new(std::io::BufReader::new(&mut file)).guess_file_type().map_err(e)?.read().map_err(e)?;
            if tf.primary_tag().is_none() { let k = tf.primary_tag_type(); tf.insert_tag(Tag::new(k)); }
            let t = tf.primary_tag_mut().ok_or("This kind of file cannot hold details")?;
            if let Some(x) = f.title { t.set_title(x); } if let Some(x) = f.artist { t.set_artist(x); } if let Some(x) = f.album { t.set_album(x); }
            if let Some(x) = f.album_artist { t.insert_text(ItemKey::AlbumArtist, x); } if let Some(x) = f.genre { t.set_genre(x); }
            if let Some(x) = f.year { t.insert_text(ItemKey::RecordingDate, x.to_string()); }
            if let Some(x) = f.no { t.set_track(x as u32); } if let Some(x) = f.disc { t.set_disk(x as u32); }
            if let Some((b, m)) = new_art.and_then(|a| self.art_file(&a, "full")) {
                t.remove_picture_type(PictureType::CoverFront);
                t.push_picture(Picture::new_unchecked(PictureType::CoverFront, Some(if m == "image/png" { MimeType::Png } else { MimeType::Jpeg }), None, b));
            }
            use std::io::Seek; file.rewind().map_err(e)?;
            tf.save_to(&mut file, WriteOptions::default()).map_err(|x| format!("{name} could not take the new details: {x}"))?;
            file.sync_all().map_err(e)?; drop(file);
            let (a, b) = std::thread::scope(|s| { let a = s.spawn(|| sound(&path)); (a.join().ok().flatten(), sound(&copy)) });
            if a.is_none() || a != b || !intact(&copy) { return Err(format!("{name} was left as it was, because the copy did not sound identical.")); }
            fs::rename(&copy, &path).map_err(|_| format!("{name} is in use. Stop playing it and try again."))
        };
        let r = work(); if r.is_err() { let _ = fs::remove_file(&copy); } r?;
        let m = fs::metadata(&path).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
        let c = self.c.lock().unwrap();
        c.execute("UPDATE tracks SET mtime=? WHERE id=?", [m, id]).map_err(e)?;
        c.execute("DELETE FROM fixes WHERE track=?", [id]).map(|_| ()).map_err(e)
    }

    /// What to look up: every track, or those with a gap. Emptiest first, and nothing searched within the last month.
    pub fn to_search(&self, all: bool, now: i64) -> R<(Vec<i64>, usize)> {
        let c = self.c.lock().unwrap();
        let mut s = c.prepare("SELECT t.id, f.at IS NOT NULL AND f.at>?1 FROM tracks t LEFT JOIN found f ON f.track=t.id WHERE ?2 OR t.art IS NULL OR t.year IS NULL OR t.genre IS NULL OR t.no IS NULL OR t.single=1
            ORDER BY t.art IS NOT NULL, t.year IS NOT NULL, t.album_artist, t.album, t.no").map_err(e)?;
        let v = s.query_map(params![now - 30 * 86400, all], |r| Ok((r.get(0)?, r.get(1)?))).map_err(e)?.collect::<Result<Vec<(i64, bool)>, _>>().map_err(e)?;
        let done = v.iter().filter(|x| x.1).count(); Ok((v.into_iter().filter(|x| !x.1).map(|x| x.0).collect(), done))
    }
    pub fn keep_found(&self, id: i64, m: &str, now: i64) { let _ = self.c.lock().unwrap().execute("INSERT OR REPLACE INTO found VALUES(?,?,?)", params![id, m, now]); }
    pub fn found(&self) -> R<Vec<(i64, String)>> {
        let c = self.c.lock().unwrap(); let mut s = c.prepare("SELECT track,matches FROM found ORDER BY at,rowid").map_err(e)?;
        let v = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(e)?.collect::<Result<_, _>>().map_err(e)?; Ok(v)
    }

    fn store_art(&self, data: &[u8], arts: &Mutex<HashSet<String>>) -> R<String> {
        let h = data.iter().fold((0xcbf29ce484222325u64, 0x9E3779B97F4A7C15u64), |h, b| ((h.0 ^ *b as u64).wrapping_mul(0x100000001b3), (h.1.rotate_left(5) ^ *b as u64).wrapping_mul(0x517cc1b727220a95)));
        let id = format!("{:016x}{:08x}", h.0, h.1 as u32);
        if !arts.lock().unwrap().insert(id.clone()) { return Ok(id); }
        let dir = self.dir.join("art");
        let img = image::load_from_memory(data).map_err(e)?;
        let (w, h) = (img.width(), img.height());
        fs::write(dir.join(format!("{id}.orig")), data).map_err(e)?;
        for s in [600u32, 240] {
            if w.max(h) > s {
                let r = img.resize(s, s, image::imageops::FilterType::Lanczos3).to_rgb8();
                let mut o = Vec::new();
                r.write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(&mut o, 90)).map_err(e)?;
                fs::write(dir.join(format!("{id}.{s}")), o).map_err(e)?;
            }
        }
        let mime = if data.starts_with(&[0x89, b'P']) { "image/png" } else if data.starts_with(b"RIFF") { "image/webp" } else { "image/jpeg" };
        let colors = palette(&img.thumbnail(48, 48).to_rgb8()).join(",");
        self.c.lock().unwrap().execute("INSERT OR REPLACE INTO art VALUES(?,?,?,?,?)", params![id, w, h, colors, mime]).map_err(e)?;
        Ok(id)
    }

    pub fn art_file(&self, id: &str, size: &str) -> Option<(Vec<u8>, &'static str)> {
        if !id.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
        let d = self.dir.join("art");
        let size = match size { "240" => 240, "400" => 400, "full" => 1400, _ => 600 };
        let kept = d.join(format!("{id}.{size}"));
        if let Ok(b) = fs::read(&kept) { return Some((b, "image/jpeg")); }
        let b = fs::read(d.join(format!("{id}.orig"))).ok()?;
        // 400 and 1400 px are made the first time a screen asks for them. A 3000 px original would hold 35 MB once decoded.
        if size == 400 || size == 1400 {
            let big = image::ImageReader::new(std::io::Cursor::new(&b)).with_guessed_format().ok().and_then(|r| r.into_dimensions().ok()).is_some_and(|(w, h)| w.max(h) > size);
            let from = if size == 400 { fs::read(d.join(format!("{id}.600"))).ok() } else { None };
            if let Some(img) = big.then(|| image::load_from_memory(from.as_deref().unwrap_or(&b)).ok()).flatten() {
                let mut out = Vec::new();
                let r = img.resize(size, size, image::imageops::FilterType::Lanczos3).to_rgb8();
                if image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92).encode_image(&r).is_ok() {
                    // Written aside and renamed, so two requests at once never see half a file.
                    let tmp = d.join(format!("{id}.{size}.{:?}.tmp", std::thread::current().id()));
                    if fs::write(&tmp, &out).is_ok() && fs::rename(&tmp, &kept).is_err() { let _ = fs::remove_file(&tmp); }
                    return Some((out, "image/jpeg"));
                }
            }
        }
        let m = if b.starts_with(&[0x89, b'P']) { "image/png" } else if b.starts_with(b"RIFF") { "image/webp" } else { "image/jpeg" };
        Some((b, m))
    }
}

/// Whether a FLAC's blocks lead exactly to its first audio frame. Rewriting one where they do not would make it worse,
/// even if VANTOR itself could still play it.
fn intact(p: &Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("flac")) { return true; }
    let go = || -> std::io::Result<bool> {
        let mut f = fs::File::open(p)?; let mut h = [0u8; 10];
        f.read_exact(&mut h)?;
        let start = if &h[..3] == b"ID3" { 10 + h[6..10].iter().fold(0u64, |n, b| n << 7 | *b as u64) } else { 0 };
        f.seek(SeekFrom::Start(start))?; let mut b = [0u8; 4]; f.read_exact(&mut b)?;
        if &b != b"fLaC" { return Ok(false); }
        loop { f.read_exact(&mut b)?; f.seek(SeekFrom::Current(u32::from_be_bytes([0, b[1], b[2], b[3]]) as i64))?; if b[0] & 128 != 0 { break; } }
        f.read_exact(&mut b[..2])?; Ok(b[0] == 0xFF && b[1] & 0xFC == 0xF8)
    };
    go().unwrap_or(false)
}

/// A fingerprint of every decoded sample, and how many there are.
fn sound(p: &Path) -> Option<(u64, u64, u32)> {
    let mut s = crate::decode::Source::open(p).ok()?;
    let (mut h, mut n, mut b) = (0xcbf29ce484222325u64, 0u64, Vec::new());
    while { b.clear(); s.next(&mut b) } { for x in &b { h = (h ^ x.to_bits() as u64).wrapping_mul(0x100000001b3).rotate_left(7); } n += b.len() as u64; }
    (n > 0).then_some((h, n, s.rate))
}

/// [dominant, most vivid] as hex.
fn palette(img: &image::RgbImage) -> Vec<String> {
    let mut bins: HashMap<(u8, u8, u8), (u32, [u32; 3])> = HashMap::new();
    for p in img.pixels() {
        let b = bins.entry((p[0] >> 5, p[1] >> 5, p[2] >> 5)).or_default();
        b.0 += 1; for i in 0..3 { b.1[i] += p[i] as u32; }
    }
    let v: Vec<(f32, [f32; 3])> = bins.values().map(|(n, s)| (*n as f32, [0, 1, 2].map(|i| s[i] as f32 / *n as f32))).collect();
    let chroma = |c: &[f32; 3]| (c.iter().cloned().fold(0f32, f32::max) - c.iter().cloned().fold(255f32, f32::min)) / 255.0;
    let pick = |f: &dyn Fn(&(f32, [f32; 3])) -> f32| v.iter().max_by(|a, b| f(a).total_cmp(&f(b))).map_or("#808080".into(), |c| format!("#{:02x}{:02x}{:02x}", c.1[0] as u8, c.1[1] as u8, c.1[2] as u8));
    vec![pick(&|c| c.0), pick(&|c| c.0.powf(0.4) * chroma(&c.1).powf(1.4))]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wav(p: &Path) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        let (n, mut b) = (8820u32, b"RIFF".to_vec());
        b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes()); b.extend(1u16.to_le_bytes()); b.extend(1u16.to_le_bytes());
        b.extend(44100u32.to_le_bytes()); b.extend(88200u32.to_le_bytes()); b.extend(2u16.to_le_bytes()); b.extend(16u16.to_le_bytes()); b.extend(b"data"); b.extend(n.to_le_bytes()); b.extend(vec![0u8; n as usize]);
        fs::write(p, b).unwrap();
    }
    fn temp(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("vantor-test-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); d }
    fn paths(db: &Db) -> Vec<String> { let mut v: Vec<_> = db.tracks().unwrap().into_iter().map(|t| Path::new(&t.path).file_name().unwrap().to_string_lossy().to_string()).collect(); v.sort(); v }

    #[test]
    fn folders_come_and_go() {
        let d = temp("folders"); let (a, b) = (d.join("One"), d.join("Two"));
        wav(&a.join("a.wav")); wav(&a.join("Inner").join("b.wav")); wav(&b.join("c.wav"));
        let db = Db::open(d.join("data")).unwrap(); let scan = |r: &[PathBuf]| db.scan(r, |_, _| {}).unwrap();
        assert_eq!(scan(&[a.clone(), b.clone()]), 3);
        // The same place chosen twice, once inside the other and once in other letters, adds nothing.
        assert_eq!(scan(&[a.clone(), a.join("Inner"), b.clone(), PathBuf::from(b.to_string_lossy().to_uppercase())]), 0);
        // Out of reach: everything stays.
        let away = d.join("Two away"); fs::rename(&b, &away).unwrap();
        assert_eq!(scan(&[a.clone(), b.clone()]), 0); assert_eq!(paths(&db), ["a.wav", "b.wav", "c.wav"]);
        fs::rename(&away, &b).unwrap(); assert_eq!(scan(&[a.clone(), b.clone()]), 0);
        // A deleted file goes, a folder no longer chosen goes, and no folders means no songs.
        fs::remove_file(a.join("a.wav")).unwrap(); assert_eq!(scan(&[a.clone(), b.clone()]), 1); assert_eq!(paths(&db), ["b.wav", "c.wav"]);
        assert_eq!(scan(&[a.clone()]), 1); assert_eq!(paths(&db), ["b.wav"]);
        assert_eq!(scan(&[]), 1); assert!(paths(&db).is_empty());
        assert!(b.join("c.wav").exists()); drop(db); let _ = fs::remove_dir_all(&d);
    }
    #[test]
    fn a_name_that_starts_the_same_is_another_folder() {
        assert!(!within(Path::new("C:\\Music 2\\x.flac"), Path::new("C:\\Music"))); assert!(within(Path::new("c:\\music\\X.flac"), Path::new("C:\\Music\\")));
    }
}
