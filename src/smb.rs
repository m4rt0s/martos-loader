//! SMB2/3 client for the Install tab's network shares: libsmb2 through the shim in ps5/smb.c.
//! A `Share` is one connected share; libsmb2 contexts are not thread-safe, so every call holds the
//! share's lock. `SmbFile` is a remote file as `Read + Seek`.
// Used by the Install tab's network sources (next step).
#![allow(dead_code)]

use std::ffi::{c_char, c_int, c_void, CString};
use std::io::{self, Read, Seek, SeekFrom};
use std::ptr;
use std::sync::{Arc, Mutex, MutexGuard};

extern "C" {
    fn km_smb_connect(
        host: *const c_char,
        share: *const c_char,
        user: *const c_char,
        pass: *const c_char,
        domain: *const c_char,
        err: *mut c_char,
        err_len: usize,
    ) -> *mut c_void;
    fn km_smb_disconnect(ctx: *mut c_void);
    fn km_smb_error(ctx: *mut c_void, buf: *mut c_char, len: usize);
    fn km_smb_stat(ctx: *mut c_void, path: *const c_char, size: *mut u64, is_dir: *mut c_int, mtime: *mut i64) -> c_int;
    fn km_smb_opendir(ctx: *mut c_void, path: *const c_char) -> *mut c_void;
    fn km_smb_readdir(
        ctx: *mut c_void,
        dir: *mut c_void,
        name: *mut c_char,
        name_len: usize,
        size: *mut u64,
        is_dir: *mut c_int,
        mtime: *mut i64,
    ) -> c_int;
    fn km_smb_statvfs(ctx: *mut c_void, path: *const c_char, total: *mut u64, avail: *mut u64) -> c_int;
    fn km_smb_closedir(ctx: *mut c_void, dir: *mut c_void);
    fn km_smb_open(ctx: *mut c_void, path: *const c_char, size: *mut u64) -> *mut c_void;
    fn km_smb_pread(ctx: *mut c_void, fh: *mut c_void, buf: *mut u8, count: u32, offset: u64) -> i64;
    fn km_smb_close(ctx: *mut c_void, fh: *mut c_void);
}

/// Where and as whom to connect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Login {
    pub host: String,
    pub share: String,
    /// Empty = guest.
    pub user: String,
    pub pass: String,
    pub domain: String,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
    /// Last modification, seconds since the epoch (0 when unknown).
    pub mtime: i64,
}

struct Ctx(*mut c_void);
// The pointer is only used under the Share's mutex.
unsafe impl Send for Ctx {}

pub struct Share {
    ctx: Mutex<Ctx>,
}

fn cstr(s: &str) -> Result<CString, String> {
    CString::new(s).map_err(|_| "text with a NUL byte".to_string())
}

fn text(buf: &[c_char]) -> String {
    let bytes: Vec<u8> = buf.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

impl Share {
    pub fn connect(l: &Login) -> Result<Arc<Share>, String> {
        let (host, share, user, pass, domain) =
            (cstr(&l.host)?, cstr(&l.share)?, cstr(&l.user)?, cstr(&l.pass)?, cstr(&l.domain)?);
        let mut err = [0 as c_char; 256];
        let ctx = unsafe {
            km_smb_connect(host.as_ptr(), share.as_ptr(), user.as_ptr(), pass.as_ptr(), domain.as_ptr(), err.as_mut_ptr(), err.len())
        };
        if ctx.is_null() {
            return Err(text(&err));
        }
        Ok(Arc::new(Share { ctx: Mutex::new(Ctx(ctx)) }))
    }

    fn lock(&self) -> MutexGuard<'_, Ctx> {
        self.ctx.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn last_error(ctx: *mut c_void) -> String {
        let mut buf = [0 as c_char; 256];
        unsafe { km_smb_error(ctx, buf.as_mut_ptr(), buf.len()) };
        text(&buf)
    }

    /// Size and kind of `path` ("" or "/" = the share's root).
    pub fn stat(&self, path: &str) -> Result<Entry, String> {
        let p = cstr(path.trim_matches('/'))?;
        let g = self.lock();
        let (mut size, mut dir, mut mtime) = (0u64, 0 as c_int, 0i64);
        if unsafe { km_smb_stat(g.0, p.as_ptr(), &mut size, &mut dir, &mut mtime) } < 0 {
            return Err(Self::last_error(g.0));
        }
        Ok(Entry { name: path.rsplit('/').next().unwrap_or("").to_string(), size, is_dir: dir != 0, mtime })
    }

    /// The entries of a directory (not "." or ".."), at most `max`.
    pub fn list(&self, path: &str, max: usize) -> Result<Vec<Entry>, String> {
        let p = cstr(path.trim_matches('/'))?;
        let g = self.lock();
        let dir = unsafe { km_smb_opendir(g.0, p.as_ptr()) };
        if dir.is_null() {
            return Err(Self::last_error(g.0));
        }
        let mut out = Vec::new();
        let mut name = [0 as c_char; 1024];
        while out.len() < max {
            let (mut size, mut is_dir, mut mtime) = (0u64, 0 as c_int, 0i64);
            if unsafe { km_smb_readdir(g.0, dir, name.as_mut_ptr(), name.len(), &mut size, &mut is_dir, &mut mtime) } == 0 {
                break;
            }
            out.push(Entry { name: text(&name), size, is_dir: is_dir != 0, mtime });
        }
        unsafe { km_smb_closedir(g.0, dir) };
        Ok(out)
    }

    /// (total, available) bytes of the share.
    pub fn space(&self) -> Result<(u64, u64), String> {
        let p = cstr("")?;
        let g = self.lock();
        let (mut total, mut avail) = (0u64, 0u64);
        if unsafe { km_smb_statvfs(g.0, p.as_ptr(), &mut total, &mut avail) } < 0 {
            return Err(Self::last_error(g.0));
        }
        Ok((total, avail))
    }

    pub fn open(self: &Arc<Self>, path: &str) -> Result<SmbFile, String> {
        let p = cstr(path.trim_matches('/'))?;
        let g = self.lock();
        let mut size = 0u64;
        let fh = unsafe { km_smb_open(g.0, p.as_ptr(), &mut size) };
        if fh.is_null() {
            return Err(Self::last_error(g.0));
        }
        drop(g);
        Ok(SmbFile { share: Arc::clone(self), fh, size, pos: 0 })
    }
}

impl Drop for Share {
    fn drop(&mut self) {
        let g = self.ctx.get_mut().unwrap_or_else(|e| e.into_inner());
        unsafe { km_smb_disconnect(g.0) };
        g.0 = ptr::null_mut();
    }
}

/// A remote file, opened read-only.
pub struct SmbFile {
    share: Arc<Share>,
    fh: *mut c_void,
    size: u64,
    pos: u64,
}

// The handle is only used under the share's mutex.
unsafe impl Send for SmbFile {}

impl SmbFile {
    pub fn len(&self) -> u64 {
        self.size
    }

    /// Reads at `offset` without moving the cursor; fewer bytes than asked only at the end.
    pub fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        if offset >= self.size || buf.is_empty() {
            return Ok(0);
        }
        let count = buf.len().min((self.size - offset).min(u32::MAX as u64) as usize) as u32;
        let g = self.share.lock();
        let n = unsafe { km_smb_pread(g.0, self.fh, buf.as_mut_ptr(), count, offset) };
        if n < 0 {
            return Err(io::Error::other(Share::last_error(g.0)));
        }
        Ok(n as usize)
    }
}

impl Read for SmbFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.read_at(buf, self.pos)?;
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for SmbFile {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let next = match to {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(d) => self.size.checked_add_signed(d),
            SeekFrom::Current(d) => self.pos.checked_add_signed(d),
        };
        self.pos = next.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "seek before the start"))?;
        Ok(self.pos)
    }
}

impl crate::scan::ReadAt for SmbFile {
    fn read_full(&self, buf: &mut [u8], off: u64) -> io::Result<()> {
        let mut done = 0;
        while done < buf.len() {
            match self.read_at(&mut buf[done..], off + done as u64)? {
                0 => return Err(io::ErrorKind::UnexpectedEof.into()),
                n => done += n,
            }
        }
        Ok(())
    }
}

impl Drop for SmbFile {
    fn drop(&mut self) {
        let g = self.share.lock();
        unsafe { km_smb_close(g.0, self.fh) };
    }
}
