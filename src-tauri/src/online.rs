//! Lyrics from LRCLIB and track details from Apple's public catalogue. Uses Windows' own web client, so nothing is bundled.
//! Only the title, artist, album and length of a track are ever sent.
use serde::Serialize;
use serde_json::Value;
use std::{sync::{mpsc, OnceLock}, time::Duration};
use windows::{core::{h, Result as W, HSTRING}, Foundation::Uri, Storage::Streams::{DataReader, IBuffer},
    System::UserProfile::GlobalizationPreferences, Web::Http::{Filters::{HttpBaseProtocolFilter, HttpCookieUsageBehavior}, HttpClient, HttpCompletionOption, HttpResponseMessage}};

const OFFLINE: &str = "Could not reach the internet. Check your connection and try again.";
const LIMIT: u32 = 30_000_000;

fn client() -> W<&'static HttpClient> {
    static C: OnceLock<HttpClient> = OnceLock::new();
    if let Some(c) = C.get() { return Ok(c); }
    let f = HttpBaseProtocolFilter::new()?;
    f.SetAllowUI(false)?; f.SetCookieUsageBehavior(HttpCookieUsageBehavior::NoCookies)?;
    let c = HttpClient::Create(&f)?;
    c.DefaultRequestHeaders()?.TryAppendWithoutValidation(h!("User-Agent"), h!("VANTOR/1.0"))?;
    Ok(C.get_or_init(|| c))
}

/// Status and body. An error means the server could not be reached at all.
fn get(url: &str) -> Result<(i32, Vec<u8>), String> {
    let go = || -> W<Option<(i32, Vec<u8>)>> {
        let op = client()?.GetWithOptionAsync(&Uri::CreateUri(&HSTRING::from(url))?, HttpCompletionOption::ResponseHeadersRead)?;
        let (tx, rx) = mpsc::channel::<W<HttpResponseMessage>>();
        op.when(move |r| { let _ = tx.send(r); })?;
        let Ok(r) = rx.recv_timeout(Duration::from_secs(20)) else { let _ = op.Cancel(); return Ok(None) };
        let r = r?; let code = r.StatusCode()?.0;
        let op = r.Content()?.ReadAsBufferAsync()?;
        let (tx, rx) = mpsc::channel::<Option<Vec<u8>>>();
        op.when(move |r: W<IBuffer>| { let _ = tx.send((|| {
            let b = r.ok()?; let n = b.Length().ok().filter(|n| *n <= LIMIT)?;
            let mut v = vec![0u8; n as usize];
            if n > 0 { DataReader::FromBuffer(&b).ok()?.ReadBytes(&mut v).ok()?; }
            Some(v)
        })()); })?;
        let Ok(v) = rx.recv_timeout(Duration::from_secs(40)) else { let _ = op.Cancel(); return Ok(None) };
        let Some(v) = v else { return Ok(None) };
        Ok(Some((code, v)))
    };
    go().ok().flatten().ok_or_else(|| OFFLINE.into())
}

fn enc(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn json(url: &str, who: &str) -> Result<Option<Value>, String> {
    match get(url)? {
        (200, b) => serde_json::from_slice(&b).map(Some).map_err(|_| format!("{who} sent an answer VANTOR could not read.")),
        (404, _) => Ok(None),
        (403 | 429, _) => Err(format!("{who} is asking for fewer requests. Try again in a minute.")),
        (c, _) => Err(format!("{who} is not answering right now ({c}).")),
    }
}

/// Lower case words without accents or punctuation, so "Beyoncé" and "Beyonce" agree.
fn words(s: &str) -> Vec<String> {
    let f: String = s.to_lowercase().chars().filter(|c| !"'’`".contains(*c)).map(|c| match c {
        'à'..='å' | 'ā' | 'ă' | 'ą' => 'a', 'ç' | 'ć' | 'č' => 'c', 'è'..='ë' | 'ē' | 'ę' | 'ě' => 'e', 'ì'..='ï' | 'ī' | 'ı' => 'i', 'ñ' | 'ń' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ő' => 'o', 'ù'..='ü' | 'ū' | 'ů' => 'u', 'ý' | 'ÿ' => 'y', 'š' | 'ś' | 'ş' => 's', 'ž' | 'ź' | 'ż' => 'z', '$' => 's',
        c if c.is_alphanumeric() => c, c if !c.is_ascii() && !c.is_whitespace() && !"–—“”‘…·•".contains(c) => c, _ => ' ' }).collect();
    f.split_whitespace().map(String::from).collect()
}
/// How much two names share, 0 to 1.
fn alike(a: &str, b: &str) -> f32 {
    let (a, mut b) = (words(a), words(b)); let n = a.len() + b.len();
    if n == 0 { return 0.0; }
    if a.concat() == b.concat() { return 1.0; }
    let mut hit = 0; for w in &a { if let Some(i) = b.iter().position(|x| x == w) { b.swap_remove(i); hit += 1; } }
    2.0 * hit as f32 / n as f32
}
/// "Song (feat. X) [Remastered 2009]" is looked up as "Song". A live take or a remix is a different recording and keeps its name.
pub fn plain(title: &str) -> String {
    const EXTRA: [&str; 11] = ["feat", "ft.", "ft ", "with ", "from ", "remaster", "original motion", "soundtrack", "bonus", "explicit", "album version"];
    let extra = |s: &str| { let l = s.to_lowercase(); EXTRA.iter().any(|x| l.contains(x)) };
    let (mut out, mut hold, mut close) = (String::new(), String::new(), None);
    for c in title.chars() {
        match (close, c) {
            (None, '(') => { close = Some(')'); hold = "(".into(); } (None, '[') => { close = Some(']'); hold = "[".into(); }
            (Some(e), c) => { hold.push(c); if c == e { if !extra(&hold) { out += &hold; } close = None; hold.clear(); } }
            (None, c) => out.push(c),
        }
    }
    out += &hold;
    if let Some(i) = out.find(" - ") { if extra(&out[i..]) { out.truncate(i); } }
    let low = out.to_lowercase(); for x in [" feat. ", " feat ", " ft. "] { if let Some(i) = low.find(x) { if out.is_char_boundary(i) { out.truncate(i); } break; } }
    let r = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if r.is_empty() { title.trim().into() } else { r }
}
fn first(artist: &str) -> String {
    let l = artist.to_lowercase();
    let i = [", ", ";", " & ", " feat", " ft.", " x ", " / "].iter().filter_map(|s| l.find(s)).min().unwrap_or(artist.len());
    artist.get(..i).unwrap_or(artist).trim().into()
}

pub struct Song { pub title: String, pub artist: String, pub album: String, pub duration: f64 }

#[derive(Debug, PartialEq)]
pub enum Lyrics { Text(String), Instrumental, None }

fn take(v: &Value) -> Lyrics {
    let s = |k: &str| v[k].as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from);
    s("syncedLyrics").or_else(|| s("plainLyrics")).map_or(if v["instrumental"] == true { Lyrics::Instrumental } else { Lyrics::None }, Lyrics::Text)
}

pub fn lyrics(s: &Song) -> Result<Lyrics, String> {
    const WHO: &str = "The lyrics service";
    let (title, artist) = (plain(&s.title), first(&s.artist));
    let mut spare = Lyrics::None;
    if let Some(v) = json(&format!("https://lrclib.net/api/get?track_name={}&artist_name={}&album_name={}&duration={}", enc(&s.title), enc(&s.artist), enc(&s.album), s.duration.round()), WHO)? {
        if v["syncedLyrics"].as_str().is_some_and(|x| !x.trim().is_empty()) || v["instrumental"] == true { return Ok(take(&v)); }
        spare = take(&v);
    }
    // No exact entry with timing: look for the same recording filed under another album or spelling.
    for url in [format!("https://lrclib.net/api/search?track_name={}&artist_name={}", enc(&title), enc(&artist)), format!("https://lrclib.net/api/search?q={}", enc(&format!("{title} {artist}")))] {
        let Some(Value::Array(l)) = json(&url, WHO)? else { continue };
        let best = l.iter().filter_map(|v| {
            let off = (v["duration"].as_f64()? - s.duration).abs(); let name = |k: &str| v[k].as_str().unwrap_or("");
            let (t, a) = (alike(&plain(name("trackName")), &title), alike(name("artistName"), &s.artist).max(alike(&first(name("artistName")), &artist)));
            let timed = v["syncedLyrics"].as_str().is_some_and(|x| !x.trim().is_empty());
            // Timed lines only fit a recording of the same length.
            let ok = t >= 0.8 && a >= 0.5 && take(v) != Lyrics::None && if timed { off <= 3.0 } else { off <= 12.0 };
            ok.then(|| (v, timed as i32 as f64 * 10.0 + t as f64 * 3.0 + a as f64 * 2.0 - off * 0.3))
        }).max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((v, _)) = best { let r = take(v); if v["syncedLyrics"].is_string() || spare == Lyrics::None { return Ok(r); } }
        if spare != Lyrics::None { break; }
    }
    Ok(spare)
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Match { pub title: Option<String>, pub artist: String, pub album: String, pub album_artist: String, pub year: Option<i64>, pub genre: Option<String>, pub no: Option<i64>, pub disc: Option<i64>,
    pub duration: Option<f64>, pub cover: Option<String>, pub score: f32, pub sure: bool, pub album_fits: bool }

/// Looks a song up, or an album when `whole` is set. Best match first.
pub fn find(s: &Song, whole: bool) -> Result<Vec<Match>, String> {
    let name = plain(if whole { &s.album } else { &s.title });
    let term = enc(&format!("{} {}", if s.artist == "Unknown artist" { String::new() } else { first(&s.artist) }, name));
    let home = GlobalizationPreferences::HomeGeographicRegion().map(|r| r.to_string()).unwrap_or_default();
    let mut out = vec![];
    // The largest catalogue first, then the one for this computer's region, which has much that the first lacks.
    for (i, land) in ["US", home.as_str()].into_iter().enumerate() {
        if i == 1 && (land.len() != 2 || land == "US") { break; }
        let url = format!("https://itunes.apple.com/search?term={term}&media=music&entity={}&limit=25&country={}", if whole { "album" } else { "song" }, enc(land));
        let Some(v) = json(&url, "The music catalogue")? else { continue };
        for r in v["results"].as_array().into_iter().flatten() {
            let g = |k: &str| r[k].as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            let (Some(artist), Some(album)) = (g("artistName"), g("collectionName")) else { continue };
            let title = if whole { None } else { match g("trackName") { Some(t) => Some(t), None => continue } };
            let album = [" - Single", " - EP"].iter().find_map(|x| album.strip_suffix(x)).unwrap_or(&album).to_string();
            let duration = r["trackTimeMillis"].as_f64().map(|m| m / 1000.0);
            let t = alike(&plain(title.as_deref().unwrap_or(&album)), &name);
            let a = alike(&artist, &s.artist).max(alike(&first(&artist), &first(&s.artist)));
            let off = duration.filter(|_| s.duration > 0.0).map(|d| (d - s.duration).abs());
            let near = off.map_or(if whole { 1.0 } else { 0.3 }, |d| if d <= 2.5 { 1.0 } else if d <= 6.0 { 0.5 } else { 0.0 });
            let al = if whole { t } else { alike(&plain(&album), &plain(&s.album)) };
            let score = t * 0.42 + a * 0.28 + near * 0.18 + al * 0.12;
            if t < 0.34 { continue; }
            out.push(Match { sure: t >= 0.8 && a >= 0.5 && near >= 0.5, album_fits: al >= 0.6, album_artist: g("collectionArtistName").unwrap_or_else(|| artist.clone()), title, artist, album,
                year: g("releaseDate").and_then(|d| d.get(..4)?.parse().ok()), genre: g("primaryGenreName"), no: r["trackNumber"].as_i64(), disc: r["discNumber"].as_i64(), duration, cover: g("artworkUrl100"), score });
        }
        if out.iter().any(|m| m.sure) { break; }
    }
    out.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut seen = std::collections::HashSet::new();
    out.retain(|m| seen.insert((m.title.clone().unwrap_or_default().to_lowercase(), m.artist.to_lowercase(), m.album.to_lowercase())));
    out.truncate(12);
    Ok(out)
}

/// The cover at 1400 px. The address comes back from the page, so it is checked before use.
pub fn cover(url: &str) -> Result<Vec<u8>, String> {
    let host = url.strip_prefix("https://").and_then(|u| u.split('/').next()).unwrap_or("");
    if !host.ends_with(".mzstatic.com") || !host.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b)) { return Err("That cover address is not from the catalogue.".into()); }
    match get(&url.replace("100x100bb", "1400x1400bb"))? { (200, b) if b.len() > 500 => Ok(b), _ => Err("The cover could not be downloaded.".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        assert_eq!(plain("Song (feat. Someone) [Remastered 2009]"), "Song"); assert_eq!(plain("Song (Live)"), "Song (Live)"); assert_eq!(plain("Song - 2011 Remaster"), "Song");
        assert_eq!(plain("Akh Lad Jaave (From \"Loveyatri\")"), "Akh Lad Jaave"); assert_eq!(plain("(feat. X)"), "(feat. X)"); assert_eq!(plain("Odd (bracket"), "Odd (bracket");
        assert_eq!(first("A.R. Rahman, Someone & Other"), "A.R. Rahman"); assert_eq!(alike("Beyoncé", "BEYONCE"), 1.0); assert_eq!(alike("Don't Stop", "Dont Stop!"), 1.0); assert!(alike("Thriller", "Bad") < 0.1); assert!(alike("", "") == 0.0);
        assert!(cover("https://evil.example/x.mzstatic.com/100x100bb.jpg").is_err()); assert!(cover("http://a.mzstatic.com/x").is_err()); assert!(cover("https://a@evil.com:1.mzstatic.com/x").is_err());
    }
}
