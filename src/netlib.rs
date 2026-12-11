//! The library of a network share (DESIGN.md "Network shares"): every folder of the share's folder is
//! scanned for `.pkg` files, their headers are classified over SMB and the result is cached per share in
//! /data/martosloader/netlib/<share id>.json, so the next scan only reads the folders that changed.
use crate::scan::{self, PkgKind};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

const DIR: &str = "/data/martosloader/netlib";
/// The cache is written again after this many folders (a scan cut short keeps what it did).
const SAVE_EVERY: usize = 10;

/// Version of the cached rows: a folder cached with another one is read again (2 = `dlc_emu`).
const ROW_VERSION: u32 = 2;

/// What a running scan shows.
#[derive(Clone, Default)]
struct Progress {
    done: usize,
    total: usize,
    current: String,
}

static SCANS: Mutex<Option<HashMap<String, Progress>>> = Mutex::new(None);
/// The last scan's error per share.
static ERRORS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

fn scans() -> std::sync::MutexGuard<'static, Option<HashMap<String, Progress>>> {
    SCANS.lock().unwrap_or_else(|e| e.into_inner())
}

fn errors() -> std::sync::MutexGuard<'static, Option<HashMap<String, String>>> {
    ERRORS.lock().unwrap_or_else(|e| e.into_inner())
}

fn cache_path(id: &str) -> String {
    format!("{DIR}/{id}.json")
}

/// The cover of a title of a share (empty file: the package has none).
fn cover_path(id: &str, tid: &str) -> String {
    format!("{DIR}/{id}/{tid}.png")
}

/// The cover PNG of `tid`, when it was extracted.
pub fn cover(id: &str, tid: &str) -> Option<Vec<u8>> {
    if !scan::valid_tid(tid) {
        return None;
    }
    std::fs::read(cover_path(id, tid)).ok().filter(|b| !b.is_empty())
}

/// One folder of the cache: its signature (the names and sizes of its .pkg files) and their headers.
type Folders = BTreeMap<String, Value>;

fn load(id: &str) -> (Folders, Option<u64>) {
    let Ok(bytes) = std::fs::read(cache_path(id)) else { return (Folders::new(), None) };
    let Ok(v) = serde_json::from_slice::<Value>(&bytes) else { return (Folders::new(), None) };
    let folders = v["folders"].as_object().map(|o| o.iter().map(|(k, x)| (k.clone(), x.clone())).collect()).unwrap_or_default();
    (folders, v["scanned"].as_u64())
}

fn save(id: &str, folders: &Folders, scanned: Option<u64>) -> std::io::Result<()> {
    std::fs::create_dir_all(DIR)?;
    let tmp = format!("{}.tmp", cache_path(id));
    let body = json!({"scanned": scanned, "folders": folders});
    std::fs::write(&tmp, body.to_string())?;
    std::fs::rename(&tmp, cache_path(id))
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Drops the cache of a share (it changed or was removed).
pub fn forget(id: &str) {
    let _ = std::fs::remove_file(cache_path(id));
    let _ = std::fs::remove_dir_all(format!("{DIR}/{id}"));
    errors().as_mut().map(|m| m.remove(id));
}

fn kind_name(k: PkgKind) -> &'static str {
    match k {
        PkgKind::Base => "base",
        PkgKind::Patch => "patch",
        PkgKind::Dlc => "dlc",
    }
}

/// `{state, done, total, current, error, scanned, games: [...]}` from the cache (no network).
pub fn view(id: &str) -> Value {
    let (folders, scanned) = load(id);
    let progress = scans().as_ref().and_then(|m| m.get(id).cloned());
    let error = errors().as_ref().and_then(|m| m.get(id).cloned());
    let mut games = Vec::new();
    for (folder, f) in &folders {
        // One game per title id of the folder, in the order they were first seen.
        let mut groups: Vec<(String, Vec<&Value>)> = Vec::new();
        for p in f["pkgs"].as_array().into_iter().flatten() {
            let tid = p["title_id"].as_str().unwrap_or_default().to_string();
            match groups.iter_mut().find(|g| g.0 == tid) {
                Some(g) => g.1.push(p),
                None => groups.push((tid, vec![p])),
            }
        }
        for (tid, pkgs) in groups {
            let head = pkgs.iter().find(|p| p["kind"] == "base").unwrap_or(&pkgs[0]);
            let rows: Vec<Value> = pkgs
                .iter()
                .map(|p| {
                    let file = p["file"].as_str().unwrap_or_default();
                    let path = if folder.is_empty() { file.to_string() } else { format!("{folder}/{file}") };
                    json!({"file": file, "path": path, "size": p["size"], "mtime": p["mtime"], "kind": p["kind"], "version": p["version"],
                        "name": p["name"], "content_id": p["content_id"], "dlc_emu": p["dlc_emu"]})
                })
                .collect();
            games.push(json!({
                "id": format!("{folder}|{tid}"), "folder": folder, "title_id": tid, "name": head["name"],
                "version": head["version"], "mtime": pkgs.iter().map(|p| p["mtime"].as_i64().unwrap_or(0)).chain(f["dir_mtime"].as_i64()).max().unwrap_or(0), "size": pkgs.iter().map(|p| p["size"].as_u64().unwrap_or(0)).sum::<u64>(),
                "dlc_emu": head["dlc_emu"], "has_base": pkgs.iter().any(|p| p["kind"] == "base"), "cover": std::fs::metadata(cover_path(id, &tid)).is_ok_and(|m| m.len() > 0),
                "pkgs": rows,
            }));
        }
    }
    games.sort_by_key(|g| g["name"].as_str().unwrap_or_default().to_lowercase());
    json!({
        "state": if progress.is_some() { "scanning" } else { "idle" },
        "done": progress.as_ref().map_or(0, |p| p.done), "total": progress.as_ref().map_or(0, |p| p.total),
        "current": progress.map(|p| p.current).unwrap_or_default(),
        "error": error, "scanned": scanned, "games": games,
    })
}

/// Starts a scan of the share in the background; Err when one already runs.
pub fn start(id: &str) -> Result<(), String> {
    crate::shares::root_dir(id)?;
    {
        let mut g = scans();
        let m = g.get_or_insert_with(HashMap::new);
        if m.contains_key(id) {
            return Err("a scan of this share is already running".into());
        }
        m.insert(id.to_string(), Progress::default());
    }
    errors().as_mut().map(|m| m.remove(id));
    let sid = id.to_string();
    let spawned = std::thread::Builder::new().name("netlib".into()).spawn(move || {
        let r = run(&sid);
        if let Err(e) = &r {
            log!("netlib {sid}: scan failed: {e}");
            errors().get_or_insert_with(HashMap::new).insert(sid.clone(), e.clone());
        }
        scans().as_mut().map(|m| m.remove(&sid));
    });
    if let Err(e) = spawned {
        scans().as_mut().map(|m| m.remove(id));
        return Err(format!("scan thread: {e}"));
    }
    Ok(())
}

fn set_progress(id: &str, f: impl FnOnce(&mut Progress)) {
    if let Some(p) = scans().as_mut().and_then(|m| m.get_mut(id)) {
        f(p);
    }
}

fn join(a: &str, b: &str) -> String {
    [a, b].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("/")
}

/// A .pkg file of a folder: (file name, size, modified time).
type PkgFile = (String, u64, i64);

/// The .pkg files among `entries`, sorted by name.
fn pkg_files(entries: Vec<crate::smb::Entry>) -> Vec<PkgFile> {
    let mut v: Vec<PkgFile> = entries.into_iter().filter(|e| !e.is_dir && crate::shares::is_pkg(&e.name)).map(|e| (e.name, e.size, e.mtime)).collect();
    v.sort();
    v
}

fn signature(files: &[PkgFile]) -> String {
    files.iter().map(|(n, s, m)| format!("{n}:{s}:{m}")).collect::<Vec<_>>().join("|")
}

/// A package on the share as a martos_loader_pkg reader.
struct Remote<'a>(&'a crate::smb::SmbFile);

impl martos_loader_pkg::PRead for Remote<'_> {
    fn pread(&self, off: u64, buf: &mut [u8]) -> Result<usize, martos_loader_pkg::Error> {
        let n = (self.0.len().saturating_sub(off)).min(buf.len() as u64) as usize;
        crate::scan::ReadAt::read_full(self.0, &mut buf[..n], off).map_err(|e| martos_loader_pkg::Error::Io(e.raw_os_error().unwrap_or(-1)))?;
        Ok(n)
    }
}

/// The emulated DLC a debug FPKG carries: `{lib, ini, dlc: [{id, state}]}`, None when it has none (or is no FPKG tree).
/// `lib` = the dlc_emu libraries in fakelib/ (or fakelib2/); `ini` = a root dlc_emu.ini, whose `[PSAC]` sections (installed, with a
/// mount_point) and `[PSAL]` sections (only the licence) list the content ids.
fn dlc_emu(f: &crate::smb::SmbFile, title_id: &str) -> Option<Value> {
    let io = Remote(f);
    let p = martos_loader_pkg::Pkg::open(&io, f.len()).ok()?;
    let lib = ["fakelib/", "fakelib2/"].iter().any(|d| p.files().any(|e| !e.is_dir && e.path.eq_ignore_ascii_case(&format!("{d}libSceAppContent.sprx"))));
    let ini = p.lookup("dlc_emu.ini").filter(|e| e.size <= 1 << 20);
    let mut dlc: Vec<Value> = Vec::new();
    if let Some(e) = &ini {
        let mut buf = vec![0u8; e.size as usize];
        let n = p.read_at(&io, e, 0, &mut buf).ok()?;
        buf.truncate(n);
        // One section per entitlement: [PSAC]/[PSCONS] with download_status=INSTALLED are installed content, [PSAL]/[PSGD] licences.
        let mut section = false;
        for line in String::from_utf8_lossy(&buf).lines() {
            let line = line.trim();
            if line.starts_with('[') {
                section = true;
            } else if let (Some(id), true) = (line.strip_prefix("content_id="), section) {
                dlc.push(json!({"id": id.trim(), "state": "licence", "other_title": !id.contains(title_id)}));
            } else if line.starts_with("download_status=INSTALLED") || line.starts_with("mount_point=") {
                if let Some(d) = dlc.last_mut() {
                    d["state"] = json!("installed");
                }
            }
        }
    }
    (lib || ini.is_some()).then(|| json!({"lib": lib, "ini": ini.is_some(), "dlc": dlc}))
}

/// Classifies one package over SMB: its row, or None when it is no PS5 package.
fn read_pkg(id: &str, path: &str, file: &str, size: u64, mtime: i64) -> Result<Option<Value>, String> {
    let f = crate::shares::open_path(id, path)?;
    let class = scan::class_from(&f, f.len()).map_err(|e| format!("{path}: {e}"))?;
    Ok(class.map(|(kind, content_id, title_id, name, version)| {
        let mut row = json!({"file": file, "size": size, "mtime": mtime, "kind": kind_name(kind), "content_id": content_id,
            "title_id": title_id, "name": name, "version": version});
        if kind == PkgKind::Base {
            if let Some(d) = dlc_emu(&f, &title_id) {
                row["dlc_emu"] = d;
            }
        }
        row
    }))
}

/// Extracts the cover of each title of a folder not covered yet, from its base package (else a patch).
/// A package with no icon leaves an empty file, so it is not read again; a read error is only logged.
fn ensure_covers(id: &str, root: &str, folder: &str, pkgs: &[Value]) {
    let mut seen: Vec<&str> = Vec::new();
    for p in pkgs {
        let tid = p["title_id"].as_str().unwrap_or_default();
        if seen.contains(&tid) || !scan::valid_tid(tid) || std::fs::metadata(cover_path(id, tid)).is_ok() {
            continue;
        }
        seen.push(tid);
        let from = pkgs.iter().filter(|q| q["title_id"] == tid)
            .find(|q| q["kind"] == "base").or_else(|| pkgs.iter().find(|q| q["title_id"] == tid && q["kind"] == "patch"));
        let png = match from {
            None => Some(Vec::new()),
            Some(q) => {
                let path = join(root, &join(folder, q["file"].as_str().unwrap_or_default()));
                crate::shares::open_path(id, &path)
                    .and_then(|f| scan::pkg_icon(&f, f.len()).map_err(|e| e.to_string()))
                    .map(Option::unwrap_or_default)
                    .map_err(|e| log!("netlib {id}: cover of {tid} ({path}): {e}"))
                    .ok()
            }
        };
        if let Some(png) = png {
            let _ = std::fs::create_dir_all(format!("{DIR}/{id}"));
            let _ = std::fs::write(cover_path(id, tid), png);
        }
    }
}

fn run(id: &str) -> Result<(), String> {
    let root = crate::shares::root_dir(id)?;
    let top = crate::shares::list_path(id, &root)?;
    let (old, old_scanned) = load(id);
    let mut folders = Folders::new();
    // Work: every subfolder, and the .pkg files loose in the root (folder "").
    let mut work: Vec<(String, Vec<PkgFile>, i64)> = vec![(String::new(), pkg_files(top.iter().filter(|e| !e.is_dir).cloned().collect()), 0)];
    let dirs: Vec<(String, i64)> = top.iter().filter(|e| e.is_dir).map(|e| (e.name.clone(), e.mtime)).collect();
    set_progress(id, |p| p.total = dirs.len() + 1);
    for (d, dir_mtime) in &dirs {
        set_progress(id, |p| p.current = d.clone());
        work.push((d.clone(), pkg_files(crate::shares::list_path(id, &join(&root, d))?), *dir_mtime));
    }
    let mut failed = 0;
    for (n, (folder, files, dir_mtime)) in work.into_iter().enumerate() {
        set_progress(id, |p| {
            p.done = n;
            p.current = folder.clone();
        });
        let sig = signature(&files);
        if let Some(o) = old.get(&folder).filter(|o| o["sig"] == sig.as_str() && o["v"] == ROW_VERSION) {
            ensure_covers(id, &root, &folder, o["pkgs"].as_array().map_or(&[][..], Vec::as_slice));
            let mut o = o.clone();
            o["dir_mtime"] = json!(dir_mtime);
            folders.insert(folder, o);
        } else if !files.is_empty() {
            let mut pkgs = Vec::new();
            let mut ok = true;
            for (file, size, mtime) in &files {
                match read_pkg(id, &join(&root, &join(&folder, file)), file, *size, *mtime) {
                    Ok(Some(row)) => pkgs.push(row),
                    Ok(None) => {}
                    Err(e) => {
                        log!("netlib {id}: {e}");
                        ok = false;
                        break;
                    }
                }
            }
            // A folder that failed to read is left out (and read again next scan).
            if ok {
                ensure_covers(id, &root, &folder, &pkgs);
                folders.insert(folder, json!({"v": ROW_VERSION, "sig": sig, "dir_mtime": dir_mtime, "pkgs": pkgs}));
            } else {
                failed += 1;
            }
        }
        if (n + 1) % SAVE_EVERY == 0 {
            let _ = save(id, &folders, old_scanned);
        }
    }
    save(id, &folders, Some(now())).map_err(|e| format!("cannot write {}: {e}", cache_path(id)))?;
    if failed > 0 {
        return Err(format!("{failed} folder(s) could not be read"));
    }
    Ok(())
}
