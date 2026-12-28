//! What VANTOR uses in total: this process and every Microsoft Edge WebView2 process that belongs to it.
//! Windows is asked once for its list of processes, which already holds the memory figure Task Manager shows.
use serde::Serialize;
use std::{collections::HashSet, ffi::c_void};

#[link(name = "ntdll")]
extern "system" { fn NtQuerySystemInformation(class: u32, info: *mut c_void, len: u32, need: *mut u32) -> i32; }

/// The start of SYSTEM_PROCESS_INFORMATION on 64-bit Windows.
#[repr(C)]
#[derive(Clone, Copy)]
struct Entry { next: u32, threads: u32, private: i64, faults: u32, peak: u32, cycles: u64, created: i64, user: i64, kernel: i64, name_len: u16, name_max: u16, name: *const u16, priority: i32, id: usize, parent: usize }

struct Proc { id: usize, parent: usize, created: i64, private: i64, cpu: i64, web: bool }

fn list() -> Option<Vec<Proc>> {
    let (mut size, mut need) = (1usize << 20, 0u32);
    for _ in 0..6 {
        let mut buf = vec![0u64; size / 8];
        let r = unsafe { NtQuerySystemInformation(5, buf.as_mut_ptr().cast(), size as u32, &mut need) };
        // The list outgrew the space for it, so ask again with room to spare.
        if r == 0xC000_0004_u32 as i32 { size = (need as usize + (128 << 10)).next_multiple_of(8); continue; }
        if r < 0 { return None; }
        let (mut out, mut at) = (vec![], 0usize);
        loop {
            // Windows filled the buffer, and each entry says where the next one starts.
            let p = unsafe { buf.as_ptr().cast::<u8>().add(at).cast::<Entry>().read_unaligned() };
            let name = if p.name.is_null() { String::new() } else { String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p.name, p.name_len as usize / 2) }) };
            out.push(Proc { id: p.id, parent: p.parent, created: p.created, private: p.private, cpu: p.user + p.kernel, web: name.eq_ignore_ascii_case("msedgewebview2.exe") });
            if p.next == 0 { return Some(out); }
            at += p.next as usize;
        }
    }
    None
}

/// Memory in bytes. `cpu` is processor time so far in milliseconds over all cores, so two readings give a share.
#[derive(Serialize)]
pub struct Usage { app: i64, web: i64, parts: usize, cpu: f64, cores: usize }

#[tauri::command(async)]
pub fn usage() -> Option<Usage> {
    let all = list()?;
    let me = all.iter().find(|p| p.id == std::process::id() as usize)?;
    let (mut web, mut cpu, mut seen, mut todo) = (0, me.cpu, HashSet::from([me.id]), vec![me]);
    while let Some(up) = todo.pop() {
        // Windows reuses process numbers, so a real child is never older than its parent.
        for p in all.iter().filter(|p| p.web && p.parent == up.id && p.created >= up.created) {
            if seen.insert(p.id) { web += p.private; cpu += p.cpu; todo.push(p); }
        }
    }
    Some(Usage { app: me.private, web, parts: seen.len() - 1, cpu: cpu as f64 / 1e4, cores: std::thread::available_parallelism().map_or(1, |n| n.get()) })
}
