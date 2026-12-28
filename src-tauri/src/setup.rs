//! Installs, updates and removes VANTOR. The installer is VANTOR itself: a file named "VANTOR Setup" opens this window instead of the player.
//! Everything goes in the user's own folders and registry branch, so Windows never has to ask for an administrator.
use serde::Serialize;
use std::{fs, io::{Read, Write}, path::{Path, PathBuf}};
use tauri::{Emitter, WebviewUrl, WebviewWindowBuilder};
use windows::{core::{w, Interface, BOOL, GUID, HSTRING, PCWSTR, PWSTR}, Win32::{
    Foundation::{CloseHandle, HWND, LPARAM, WAIT_OBJECT_0, WPARAM},
    Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW},
    System::{Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED},
        Registry::{RegDeleteTreeW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD, REG_SZ},
        Threading::{OpenProcess, QueryFullProcessImageNameW, WaitForSingleObject, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE}},
    UI::{Shell::{FOLDERID_Desktop, FOLDERID_LocalAppData, FOLDERID_Programs, FOLDERID_RoamingAppData, FOLDERID_UserProgramFiles, IShellLinkW, SHGetKnownFolderPath, ShellExecuteW, ShellLink, KF_FLAG_CREATE},
        WindowsAndMessaging::{EnumWindows, GetClassNameW, GetWindowThreadProcessId, MessageBoxW, PostMessageW, IDYES, MB_ICONINFORMATION, MB_YESNO, SW_SHOWNORMAL, WM_CLOSE}}}};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const EXE: &str = "VANTOR.exe";
type R<T> = Result<T, String>;

/// Some(true) removes VANTOR, Some(false) installs or updates it, None plays music.
pub fn wanted() -> Option<bool> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.iter().any(|x| x == "--uninstall") { return Some(true); }
    let named = std::env::current_exe().ok().and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase())).is_some_and(|s| s.contains("setup"));
    (named || a.iter().any(|x| x == "--setup")).then_some(false)
}

struct Places { dir: PathBuf, start: PathBuf, desktop: PathBuf, data: [PathBuf; 2], key: String }
fn known(id: &GUID) -> R<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_CREATE, None).map_err(|_| "Windows did not say where your folders are.")?;
        let s = p.to_string(); CoTaskMemFree(Some(p.0 as _));
        s.map(Into::into).map_err(|_| "One of your Windows folders has a name VANTOR cannot read.".into())
    }
}
fn places() -> R<Places> {
    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\";
    // Tests point this at an empty folder, so trying the installer never touches a real installation.
    if let Some(r) = std::env::var_os("VANTOR_SETUP_ROOT").map(PathBuf::from) {
        return Ok(Places { dir: r.join("Programs").join("VANTOR"), start: r.join("Start").join("VANTOR.lnk"), desktop: r.join("Desktop").join("VANTOR.lnk"), data: [r.join("Roaming"), r.join("Local")], key: format!("{KEY}VANTOR Test") });
    }
    let id = "com.vantor.player";
    Ok(Places { dir: known(&FOLDERID_UserProgramFiles)?.join("VANTOR"), start: known(&FOLDERID_Programs)?.join("VANTOR.lnk"), desktop: known(&FOLDERID_Desktop)?.join("VANTOR.lnk"),
        data: [known(&FOLDERID_RoamingAppData)?.join(id), known(&FOLDERID_LocalAppData)?.join(id)], key: format!("{KEY}VANTOR") })
}

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
/// The product name and version Windows shows for a program.
pub fn stamp(p: &Path) -> Option<(String, String)> {
    unsafe {
        let f = HSTRING::from(p.as_os_str()); let n = GetFileVersionInfoSizeW(&f, None); if n == 0 { return None; }
        let mut b = vec![0u8; n as usize]; GetFileVersionInfoW(&f, None, n, b.as_mut_ptr() as _).ok()?;
        let find = |k: &str| { let (mut at, mut len) = (std::ptr::null_mut(), 0u32); (VerQueryValueW(b.as_ptr() as _, PCWSTR(wide(k).as_ptr()), &mut at, &mut len).as_bool() && len > 0).then_some((at, len as usize)) };
        let (t, len) = find(r"\VarFileInfo\Translation")?; if len < 4 { return None; }
        let t = std::slice::from_raw_parts(t as *const u16, 2);
        let text = |k: &str| find(&format!(r"\StringFileInfo\{:04x}{:04x}\{k}", t[0], t[1])).map(|(p, n)| String::from_utf16_lossy(std::slice::from_raw_parts(p as *const u16, n)).trim_end_matches('\0').trim().to_string());
        Some((text("ProductName")?, text("ProductVersion").or_else(|| text("FileVersion"))?))
    }
}
fn order(v: &str) -> [u32; 3] { let mut o = [0; 3]; for (i, x) in v.split(['.', '-', '+']).take(3).enumerate() { o[i] = x.parse().unwrap_or(0); } o }
fn installed(p: &Places) -> Option<String> { let f = p.dir.join(EXE); f.is_file().then(|| stamp(&f).map_or_else(|| "0.0.0".into(), |s| s.1)) }

/// Whether two paths lead to the same file, however they are spelled.
fn same(a: &Path, b: &Path) -> bool { matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b) }
/// Player windows of the installed copy, other than this one. The process also owns a helper window, and closing that one would stall its exit.
fn open(exe: &Path) -> Vec<(HWND, u32)> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL { let v = &mut *(l.0 as *mut Vec<(HWND, u32)>); let mut c = [0u16; 32]; let n = GetClassNameW(h, &mut c) as usize; if String::from_utf16_lossy(&c[..n]) == "Tauri Window" { let mut p = 0; GetWindowThreadProcessId(h, Some(&mut p)); v.push((h, p)); } true.into() }
    let mut all: Vec<(HWND, u32)> = vec![];
    unsafe { let _ = EnumWindows(Some(each), LPARAM(&mut all as *mut _ as isize)); }
    let me = std::process::id();
    all.retain(|(_, p)| *p != me && unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, *p) else { return false };
        let (mut b, mut n) = ([0u16; 1024], 1024u32); let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok(); let _ = CloseHandle(h);
        ok && same(Path::new(&String::from_utf16_lossy(&b[..n as usize])), exe)
    });
    all
}
/// Asks the installed copy to close, the same way its own close button does, and waits for it.
fn close(exe: &Path) -> R<()> {
    const STILL: &str = "VANTOR is still open. Close it, then try again.";
    let l = open(exe); let mut done = vec![];
    for (h, p) in &l { unsafe { if !done.iter().any(|(q, _)| q == p) { done.push((*p, OpenProcess(PROCESS_SYNCHRONIZE, false, *p).map_err(|_| STILL)?)); } let _ = PostMessageW(Some(*h), WM_CLOSE, WPARAM(0), LPARAM(0)); } }
    let mut ok = true; for (_, h) in done { unsafe { ok &= WaitForSingleObject(h, 8000) == WAIT_OBJECT_0; let _ = CloseHandle(h); } }
    if ok { Ok(()) } else { Err(STILL.into()) }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info { mode: &'static str, version: &'static str, installed: Option<String>, dir: String, start: bool, desktop: bool, running: bool }
#[tauri::command(async)]
fn setup_info() -> R<Info> {
    let p = places()?; let was = installed(&p);
    let mode = if wanted() == Some(true) { "remove" } else { match &was { None => "install", Some(v) => match order(VERSION).cmp(&order(v)) { std::cmp::Ordering::Greater => "update", std::cmp::Ordering::Equal => "same", _ => "older" } } };
    // An update offers the shortcuts that are there now, so one that was deleted stays deleted.
    Ok(Info { mode, version: VERSION, start: was.is_none() || p.start.exists(), desktop: was.is_none() || p.desktop.exists(), running: !open(&p.dir.join(EXE)).is_empty(), installed: was, dir: p.dir.to_string_lossy().into() })
}

fn shortcut(at: &Path, exe: &Path) -> R<()> {
    let go = || -> windows::core::Result<()> { unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe.as_os_str()))?; l.SetDescription(w!("VANTOR music player"))?;
        if let Some(d) = exe.parent() { l.SetWorkingDirectory(&HSTRING::from(d.as_os_str()))?; }
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(at.as_os_str()), true)
    } };
    if let Some(d) = at.parent() { let _ = fs::create_dir_all(d); }
    go().map_err(|_| "VANTOR is installed, but Windows did not allow a shortcut to be made.".into())
}
fn register(p: &Places, exe: &Path, bytes: u64) -> R<()> {
    let x = exe.to_string_lossy(); let key = HSTRING::from(&p.key);
    let text = [("DisplayName", "VANTOR".to_string()), ("DisplayVersion", VERSION.into()), ("Publisher", "VANTOR".into()), ("DisplayIcon", x.to_string()), ("InstallLocation", p.dir.to_string_lossy().into()), ("UninstallString", format!("\"{x}\" --uninstall"))];
    let mut ok = true;
    unsafe {
        for (k, v) in text { let v = wide(&v); ok &= RegSetKeyValueW(HKEY_CURRENT_USER, &key, &HSTRING::from(k), REG_SZ.0, Some(v.as_ptr() as _), (v.len() * 2) as u32).is_ok(); }
        for (k, v) in [("NoModify", 1u32), ("NoRepair", 1), ("EstimatedSize", (bytes / 1024) as u32)] { ok &= RegSetKeyValueW(HKEY_CURRENT_USER, &key, &HSTRING::from(k), REG_DWORD.0, Some(&v as *const u32 as _), 4).is_ok(); }
    }
    if ok { Ok(()) } else { Err("VANTOR is installed, but Windows did not add it to its list of apps.".into()) }
}

/// Copies this file into place. The working copy is only replaced once the new one is complete and read back correctly.
fn place(from: &Path, dir: &Path, step: impl Fn(f64)) -> R<u64> {
    let fail = |e: std::io::Error| format!("The files could not be copied. {}", match e.kind() { std::io::ErrorKind::PermissionDenied => "Windows refused access to the folder.".into(), std::io::ErrorKind::StorageFull => "The disk is full.".to_string(), _ => format!("Windows says: {e}") });
    fs::create_dir_all(dir).map_err(fail)?;
    let (exe, new, old) = (dir.join(EXE), dir.join("VANTOR.new.exe"), dir.join("VANTOR.old.exe"));
    let whole = fs::read(from).map_err(fail)?; let n = whole.len();
    let copy = || -> std::io::Result<bool> {
        let mut f = fs::File::create(&new)?;
        for (i, c) in whole.chunks(1 << 18).enumerate() { f.write_all(c)?; step(0.9 * ((i << 18) + c.len()) as f64 / n as f64); }
        f.sync_all()?; drop(f);
        let mut back = Vec::with_capacity(n); fs::File::open(&new)?.read_to_end(&mut back)?; Ok(back == whole)
    };
    match copy() { Ok(true) => {} Ok(false) => { let _ = fs::remove_file(&new); return Err("The copy did not match the installer, so nothing was changed. Try again.".into()); } Err(e) => { let _ = fs::remove_file(&new); return Err(fail(e)); } }
    let _ = fs::remove_file(&old);
    let had = exe.exists(); if had { if let Err(e) = fs::rename(&exe, &old) { let _ = fs::remove_file(&new); return Err(fail(e)); } }
    if let Err(e) = fs::rename(&new, &exe) { if had { let _ = fs::rename(&old, &exe); } let _ = fs::remove_file(&new); return Err(fail(e)); }
    let _ = fs::remove_file(&old);
    Ok(n as u64)
}

/// Shortcuts need a thread of their own that has started COM.
fn aside<T: Send + 'static>(f: impl FnOnce() -> R<T> + Send + 'static) -> R<T> {
    std::thread::spawn(move || { unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } f() }).join().unwrap_or_else(|_| Err("Something went wrong. Nothing else was changed.".into()))
}
#[tauri::command(async)]
fn setup_install(w: tauri::WebviewWindow, start: bool, desktop: bool) -> R<()> {
    aside(move || {
        let p = places()?; let exe = p.dir.join(EXE); let me = std::env::current_exe().map_err(|e| e.to_string())?;
        close(&exe)?;
        let n = if same(&me, &exe) { fs::metadata(&me).map_or(0, |m| m.len()) } else { place(&me, &p.dir, |x| { let _ = w.emit("setup", x); })? };
        for (on, at) in [(start, &p.start), (desktop, &p.desktop)] { if on { shortcut(at, &exe)?; } else { let _ = fs::remove_file(at); } }
        register(&p, &exe, n)?;
        let _ = w.emit("setup", 1.0); Ok(())
    })
}
#[tauri::command(async)]
fn setup_remove(library: bool) -> R<()> {
    aside(move || {
        let p = places()?; let exe = p.dir.join(EXE);
        close(&exe)?;
        if exe.exists() {
            // A running program cannot be deleted, but it can be moved out of the way. The next installer clears it from the temporary folder.
            let gone = std::env::temp_dir().join(format!("{LEFT}{}.exe", std::process::id()));
            if fs::remove_file(&exe).is_err() { fs::rename(&exe, &gone).map_err(|_| "Windows would not let go of VANTOR. Restart the computer and try again.")?; }
        }
        for f in ["VANTOR.old.exe", "VANTOR.new.exe"] { let _ = fs::remove_file(p.dir.join(f)); }
        // Only goes when it is empty, so anything else someone kept there survives.
        let _ = fs::remove_dir(&p.dir);
        for l in [&p.start, &p.desktop] { let _ = fs::remove_file(l); }
        unsafe { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(&p.key)); }
        if library { for d in &p.data { if d.exists() { fs::remove_dir_all(d).map_err(|_| format!("VANTOR is removed, but some of its data is still in {}.", d.display()))?; } } }
        Ok(())
    })
}
#[tauri::command(async)]
fn setup_open(app: tauri::AppHandle) -> R<()> {
    let p = places()?; std::process::Command::new(p.dir.join(EXE)).current_dir(&p.dir).spawn().map_err(|_| "VANTOR did not start. Open it from the Start menu.")?;
    app.exit(0); Ok(())
}

const LEFT: &str = "VANTOR-removed-";
pub fn run(ctx: tauri::Context) {
    let mut ctx = ctx; ctx.config_mut().app.windows.clear();
    let tmp = std::env::temp_dir(); let _ = std::env::set_current_dir(&tmp);
    for f in fs::read_dir(&tmp).into_iter().flatten().flatten() { if f.file_name().to_string_lossy().starts_with(LEFT) { let _ = fs::remove_file(f.path()); } }
    let title = if wanted() == Some(true) { "Remove VANTOR" } else { "VANTOR Setup" };
    tauri::Builder::default()
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "setup", WebviewUrl::App("setup.html".into())).title(title).inner_size(820.0, 500.0).resizable(false).maximizable(false).decorations(false).shadow(true).center().visible(false)
                .background_color(tauri::window::Color(5, 5, 5, 255)).data_directory(tmp.join("VANTOR-setup")).build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![setup_info, setup_install, setup_remove, setup_open])
        .run(ctx).expect("The VANTOR installer could not start");
}

/// Hands over to a newer VANTOR the person picked. Its own window then says what will change and asks before doing it.
#[tauri::command(async)]
pub fn update_from(path: String) -> R<String> {
    let p = PathBuf::from(&path);
    let v = match stamp(&p) { Some((n, v)) if n == "VANTOR" => v, _ => return Err("That file is not a VANTOR installer.".into()) };
    std::process::Command::new(&p).arg("--setup").spawn().map_err(|_| "Windows would not open that file.")?;
    Ok(v)
}
#[tauri::command]
pub fn version() -> &'static str { VERSION }

/// VANTOR draws with the web view that comes with Windows. Without it nothing can appear, so this says so instead of closing silently.
pub fn webview_ready() -> bool {
    if tauri::webview_version().is_ok() { return true; }
    unsafe {
        if MessageBoxW(None, w!("VANTOR needs Microsoft Edge WebView2, which is missing from this computer. It is free and comes from Microsoft.\n\nOpen Microsoft's download page?"), w!("VANTOR"), MB_YESNO | MB_ICONINFORMATION) == IDYES {
            ShellExecuteW(None, w!("open"), w!("https://developer.microsoft.com/microsoft-edge/webview2/"), None, None, SW_SHOWNORMAL);
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() { assert!(order("1.0.10") > order("1.0.9")); assert!(order("1.1.0") > order("1.0.9")); assert_eq!(order("1.0.0"), order("1.0.0+x")); assert!(order("2.0.0") > order("1.9.9")); }
    #[test]
    fn replaces_safely() {
        let d = std::env::temp_dir().join(format!("vantor-place-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap();
        let a = d.join("a.exe"); fs::write(&a, vec![7u8; 700_000]).unwrap(); let to = d.join("in");
        assert_eq!(place(&a, &to, |_| {}).unwrap(), 700_000); fs::write(&a, b"new").unwrap(); place(&a, &to, |_| {}).unwrap();
        assert_eq!(fs::read(to.join(EXE)).unwrap(), b"new"); assert_eq!(fs::read_dir(&to).unwrap().count(), 1);
        // A missing installer leaves the working copy alone.
        assert!(place(&d.join("none"), &to, |_| {}).is_err()); assert_eq!(fs::read(to.join(EXE)).unwrap(), b"new"); fs::remove_dir_all(&d).unwrap();
    }
}
