//! Network shares of the Install tab (DESIGN.md "Network shares"): the saved SMB connections
//! (/data/martosloader/shares.json, mode 0600, passwords never sent to the web UI) and browsing of a
//! share's folders and .pkg files through src/smb.rs.
use crate::smb::{Login, Share};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub const FILE: &str = "/data/martosloader/shares.json";
/// Entries of one folder the browser lists at most.
const BROWSE_MAX: usize = 5000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conn {
    pub id: String,
    pub name: String,
    pub host: String,
    pub share: String,
    pub user: String,
    pub pass: String,
    pub domain: String,
    /// Folder inside the share where browsing starts ("" = the root).
    pub dir: String,
}

impl Conn {
    fn login(&self) -> Login {
        Login {
            host: self.host.clone(),
            share: self.share.clone(),
            user: self.user.clone(),
            pass: self.pass.clone(),
            domain: self.domain.clone(),
        }
    }

    /// The row the web UI gets: everything but the password.
    fn public(&self) -> Value {
        json!({"id": self.id, "name": self.name, "host": self.host, "share": self.share, "user": self.user,
            "domain": self.domain, "dir": self.dir, "has_pass": !self.pass.is_empty()})
    }

    fn stored(&self) -> Value {
        json!({"id": self.id, "name": self.name, "host": self.host, "share": self.share, "user": self.user,
            "pass": self.pass, "domain": self.domain, "dir": self.dir})
    }
}

static CONNS: Mutex<Option<Vec<Conn>>> = Mutex::new(None);
/// Connected shares by id; dropped when their connection changes or a call on them fails.
static LIVE: Mutex<Option<HashMap<String, Arc<Share>>>> = Mutex::new(None);

fn conns() -> std::sync::MutexGuard<'static, Option<Vec<Conn>>> {
    let mut g = CONNS.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        *g = Some(read_file());
    }
    g
}

fn live() -> std::sync::MutexGuard<'static, Option<HashMap<String, Arc<Share>>>> {
    let mut g = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(HashMap::new);
    g
}

fn read_file() -> Vec<Conn> {
    let Ok(bytes) = std::fs::read(FILE) else { return Vec::new() };
    let Ok(Value::Array(rows)) = serde_json::from_slice::<Value>(&bytes) else {
        log!("shares {FILE}: not a JSON array; no shares loaded");
        return Vec::new();
    };
    let text = |r: &Value, k: &str| r[k].as_str().unwrap_or_default().to_string();
    rows.iter()
        .filter_map(|r| {
            let c = Conn {
                id: text(r, "id"),
                name: text(r, "name"),
                host: text(r, "host"),
                share: text(r, "share"),
                user: text(r, "user"),
                pass: text(r, "pass"),
                domain: text(r, "domain"),
                dir: text(r, "dir"),
            };
            (!c.id.is_empty() && check(&c).is_ok()).then_some(c)
        })
        .collect()
}

fn save(list: &[Conn]) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(crate::DATA_DIR)?;
    let tmp = format!("{FILE}.tmp");
    std::fs::write(&tmp, Value::Array(list.iter().map(Conn::stored).collect()).to_string())?;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
    std::fs::rename(&tmp, FILE)
}

fn plain(s: &str) -> bool {
    !s.chars().any(char::is_control)
}

/// A path inside a share: no control characters, no `..` part.
fn safe_path(p: &str) -> bool {
    plain(p) && !p.split(['/', '\\']).any(|x| x == "..")
}

fn check(c: &Conn) -> Result<(), String> {
    if c.host.is_empty() || !plain(&c.host) || c.host.contains(['/', '\\', ' ']) {
        return Err("host: expected a name or an address".into());
    }
    if c.share.is_empty() || !plain(&c.share) || c.share.contains(['/', '\\']) {
        return Err("share: expected the share's name, without slashes".into());
    }
    if !plain(&c.user) || !plain(&c.domain) || !plain(&c.pass) || !plain(&c.name) {
        return Err("text with control characters".into());
    }
    if !safe_path(&c.dir) {
        return Err("folder: expected a path inside the share, without ..".into());
    }
    Ok(())
}

pub fn list_json() -> Value {
    Value::Array(conns().as_ref().map_or_else(Vec::new, |l| l.iter().map(Conn::public).collect()))
}

/// Adds a connection (no `id`) or replaces one (its `id`); an absent or null `pass` keeps the stored one.
pub fn upsert(v: &Value) -> Result<Value, String> {
    let text = |k: &str| v[k].as_str().map(|s| s.trim().to_string());
    let mut g = conns();
    let list = g.get_or_insert_with(Vec::new);
    let id = text("id").filter(|s| !s.is_empty());
    let old = id.as_ref().and_then(|i| list.iter().find(|c| c.id == *i)).cloned();
    if id.is_some() && old.is_none() {
        return Err("unknown share".into());
    }
    let c = Conn {
        id: id.unwrap_or_else(new_id),
        name: text("name").unwrap_or_default(),
        host: text("host").unwrap_or_default(),
        share: text("share").unwrap_or_default(),
        user: text("user").unwrap_or_default(),
        // The password is taken as typed (spaces count).
        pass: match v["pass"].as_str() {
            Some(p) => p.to_string(),
            None => old.as_ref().map(|o| o.pass.clone()).unwrap_or_default(),
        },
        domain: text("domain").unwrap_or_default(),
        dir: text("dir").unwrap_or_default().trim_matches(['/', '\\']).to_string(),
    };
    let c = Conn { name: if c.name.is_empty() { format!("{}/{}", c.host, c.share) } else { c.name }, ..c };
    check(&c)?;
    match list.iter_mut().find(|x| x.id == c.id) {
        Some(x) => *x = c.clone(),
        None => list.push(c.clone()),
    }
    save(list).map_err(|e| format!("cannot write {FILE}: {e}"))?;
    live().as_mut().map(|m| m.remove(&c.id));
    crate::netlib::forget(&c.id);
    Ok(c.public())
}

pub fn delete(id: &str) -> Result<(), String> {
    let mut g = conns();
    let list = g.get_or_insert_with(Vec::new);
    let before = list.len();
    list.retain(|c| c.id != id);
    if list.len() == before {
        return Err("unknown share".into());
    }
    save(list).map_err(|e| format!("cannot write {FILE}: {e}"))?;
    live().as_mut().map(|m| m.remove(id));
    crate::netlib::forget(id);
    Ok(())
}

fn new_id() -> String {
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    format!("s{ms:x}")
}

fn conn(id: &str) -> Result<Conn, String> {
    conns().as_ref().and_then(|l| l.iter().find(|c| c.id == id).cloned()).ok_or_else(|| "unknown share".to_string())
}

/// The connected share of `id`: the kept connection, or a new one (blocks up to the SMB timeout).
pub fn connect(id: &str) -> Result<Arc<Share>, String> {
    if let Some(s) = live().as_ref().and_then(|m| m.get(id)) {
        return Ok(Arc::clone(s));
    }
    let share = Share::connect(&conn(id)?.login())?;
    live().as_mut().map(|m| m.insert(id.to_string(), Arc::clone(&share)));
    Ok(share)
}

/// Forgets the kept connection of `id` (a call on it failed: the next one starts a new session).
pub fn drop_live(id: &str) {
    live().as_mut().map(|m| m.remove(id));
}

/// The path inside the share of `rel` (relative to the connection's folder).
fn full_path(c: &Conn, rel: &str) -> String {
    [c.dir.as_str(), rel.trim_matches(['/', '\\'])].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("/")
}

/// The install job id of a file of a share: `smb://<share id>/<path inside the share>`.
fn job_id(c: &Conn, rel: &str) -> String {
    format!("smb://{}/{}", c.id, full_path(c, rel))
}

pub fn is_pkg(name: &str) -> bool {
    name.len() > 4 && name[name.len() - 4..].eq_ignore_ascii_case(".pkg")
}

/// {total, free} bytes of the share (one retry on a new session).
pub fn space(id: &str) -> Result<Value, String> {
    let (total, free) = connect(id).and_then(|s| s.space()).or_else(|_| {
        drop_live(id);
        connect(id)?.space()
    })?;
    Ok(json!({"total": total, "free": free}))
}

/// The connection's folder inside the share ("" = the root).
pub fn root_dir(id: &str) -> Result<String, String> {
    conn(id).map(|c| c.dir)
}

/// The entries of `path` (inside the share, not relative to the connection's folder); one retry on a new session.
pub fn list_path(id: &str, path: &str) -> Result<Vec<crate::smb::Entry>, String> {
    let list = || connect(id)?.list(path, BROWSE_MAX);
    list().or_else(|_| {
        drop_live(id);
        list()
    })
}

/// The file at `path` (inside the share), opened read-only; one retry on a new session.
pub fn open_path(id: &str, path: &str) -> Result<crate::smb::SmbFile, String> {
    let open = || connect(id)?.open(path);
    open().or_else(|_| {
        drop_live(id);
        open()
    })
}

/// Folders and .pkg files of `rel` (relative to the connection's folder; "" = it), folders first.
/// `{"path": rel, "entries": [{name, is_dir, size}]}`; `path` is relative to the connection's folder too.
pub fn browse(id: &str, rel: &str) -> Result<Value, String> {
    if !safe_path(rel) {
        return Err("path: expected a path inside the share, without ..".into());
    }
    let c = conn(id)?;
    let rel = rel.trim_matches(['/', '\\']);
    let full = full_path(&c, rel);
    let list = |share: &Arc<Share>| share.list(&full, BROWSE_MAX);
    // A kept session the server dropped fails: one retry on a new connection.
    let entries = match connect(id).and_then(|s| list(&s)) {
        Ok(e) => e,
        Err(_) => {
            drop_live(id);
            list(&connect(id)?)?
        }
    };
    let mut rows: Vec<_> = entries.into_iter().filter(|e| e.is_dir || is_pkg(&e.name)).collect();
    rows.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(json!({
        "path": rel,
        "entries": rows.iter().map(|e| {
            let job = (!e.is_dir).then(|| job_id(&c, &format!("{rel}/{}", e.name)));
            json!({"name": e.name, "is_dir": e.is_dir, "size": e.size, "mtime": e.mtime, "job": job})
        }).collect::<Vec<_>>(),
    }))
}

/// The package at `rel` of share `id`, classified from its headers (a few small reads), as the install queue takes it.
pub fn net_package(id: &str, rel: &str) -> Result<(crate::scan::Package, crate::install::NetRef), String> {
    if !safe_path(rel) || !is_pkg(rel) {
        return Err("expected the path of a .pkg inside the share".into());
    }
    let c = conn(id)?;
    let path = full_path(&c, rel);
    let open = || connect(id)?.open(&path);
    let file = open().or_else(|_| {
        drop_live(id);
        open()
    })?;
    let len = file.len();
    let (kind, content_id, title_id, name, version) = crate::scan::class_from(&file, len)
        .map_err(|e| format!("cannot read the package header: {e}"))?
        .ok_or("not a PS5 package")?;
    let pkg = crate::scan::Package {
        path: std::path::PathBuf::from(job_id(&c, rel)),
        kind,
        content_id: content_id.clone(),
        title_id,
        title_name: name,
        version,
        size: len,
        drive: "network".into(),
    };
    Ok((pkg, crate::install::NetRef { share_id: id.to_string(), path, content_id }))
}
