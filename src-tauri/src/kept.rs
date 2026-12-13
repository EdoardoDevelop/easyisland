//! Data files written whole or not at all, read without losing a damaged one.
//!
//! `save` writes a temporary file next to the target, flushes it to disk and
//! renames it over the target (an atomic replace on NTFS): a crash or a power
//! cut in the middle leaves the old file, never half a file.
//!
//! `load_json` tells "no file" from "a file that cannot be read": the second is
//! renamed to `<name>.bad` before the caller starts again from the defaults, so
//! the next `save` does not overwrite the only copy of what was there.
//!
//! A file another program holds open (an antivirus, a sync client, an editor)
//! is tried again for a moment; still held, it is "busy": the caller goes on
//! from the defaults, and `save` refuses to put those over it until a later
//! read gets through, so a lock never resets what the file had (the numbers of
//! the documents starting again from 1).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// Files whose last read failed because they were held: not overwritten.
static BUSY: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

fn mark_busy(path: &Path, busy: bool) {
    if let Ok(mut g) = BUSY.lock() {
        let set = g.get_or_insert_with(HashSet::new);
        if busy {
            set.insert(path.to_path_buf());
        } else {
            set.remove(path);
        }
    }
}

/// True when the last read of `path` found it held by another program.
pub fn is_busy(path: &Path) -> bool {
    BUSY.lock().ok().and_then(|g| g.as_ref().map(|s| s.contains(path))).unwrap_or(false)
}

/// Tries 5 times in about half a second: locks of antivirus and sync are short.
fn read_bytes(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut last = None;
    for i in 0..5 {
        match std::fs::read(path) {
            Ok(b) => return Ok(b),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(e),
            Err(e) => last = Some(e),
        }
        if i < 4 {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("lettura non riuscita")))
}

/// Writes `bytes` to `path` whole or not at all, creating its folder.
pub fn save(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    static SEQ: AtomicU64 = AtomicU64::new(0);
    // What the caller has was built without the file's content: keep the file.
    if is_busy(path) {
        crate::log::line(format!("file in uso da un altro programma, non sovrascritto: {}", path.display()));
        return Err(std::io::Error::other("file in uso da un altro programma: non sovrascritto"));
    }
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let name = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    let temp = path.with_file_name(format!("{name}.{}-{n}.tmp", std::process::id()));
    let written = (|| {
        let mut f = std::fs::File::create(&temp)?;
        f.write_all(bytes)?;
        f.sync_all()
    })()
    .and_then(|()| std::fs::rename(&temp, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    written
}

/// Where an unreadable file is put aside.
pub fn bad_path(path: &Path) -> PathBuf {
    let name = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    path.with_file_name(format!("{name}.bad"))
}

/// The file renamed to `<name>.bad` (an older one replaced), and a log line.
pub fn set_aside(path: &Path, why: &str) {
    let bad = bad_path(path);
    let _ = std::fs::remove_file(&bad);
    match std::fs::rename(path, &bad) {
        Ok(()) => crate::log::line(format!("file illeggibile messo da parte: {} ({why})", bad.display())),
        Err(e) => crate::log::line(format!("file illeggibile non messo da parte: {} ({why}; {e})", path.display())),
    }
}

/// What reading a JSON file gave.
#[derive(Debug)]
pub enum Read<T> {
    Missing,
    Ok(T),
    /// There but unreadable: already renamed to `.bad`.
    SetAside,
    /// There but held by another program: left alone, and `save` will not
    /// overwrite it until a read gets through.
    Busy,
}

/// Reads a JSON file; an unreadable one goes aside (`set_aside`).
pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Read<T> {
    let bytes = match read_bytes(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            mark_busy(path, false);
            return Read::Missing;
        }
        // Held or denied: leave it where it is, it may read next time.
        Err(e) => {
            mark_busy(path, true);
            crate::log::line(format!("file in uso, letto più tardi: {} ({e})", path.display()));
            return Read::Busy;
        }
    };
    mark_busy(path, false);
    // An empty file is what a cut write used to leave: nothing worth keeping.
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Read::Missing;
    }
    match serde_json::from_slice::<T>(&bytes) {
        Ok(v) => Read::Ok(v),
        Err(e) => {
            set_aside(path, &e.to_string());
            Read::SetAside
        }
    }
}

/// The value in a JSON file, or None for missing, unreadable (put aside) and
/// busy (then `save` keeps the file).
pub fn load_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    match read_json(path) {
        Read::Ok(v) => Some(v),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("easyisland-kept-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn save_replaces_whole_creates_folder_and_leaves_no_temp() {
        let d = dir("save");
        let path = d.join("sotto").join("a.json");
        save(&path, b"one").unwrap();
        save(&path, b"two").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"two");
        assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn unreadable_json_is_put_aside_not_lost() {
        let d = dir("bad");
        std::fs::create_dir_all(&d).unwrap();
        let path = d.join("numeri.json");
        std::fs::write(&path, br#"{"ddt": {"anno": 2026, "n": 41"#).unwrap();
        assert!(matches!(read_json::<serde_json::Value>(&path), Read::SetAside));
        assert!(!path.exists());
        assert_eq!(std::fs::read(bad_path(&path)).unwrap(), br#"{"ddt": {"anno": 2026, "n": 41"#);
        // A second damaged file replaces the older .bad.
        std::fs::write(&path, b"{").unwrap();
        assert!(load_json::<serde_json::Value>(&path).is_none());
        assert_eq!(std::fs::read(bad_path(&path)).unwrap(), b"{");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn missing_and_empty_files_are_just_missing() {
        let d = dir("empty");
        std::fs::create_dir_all(&d).unwrap();
        let path = d.join("x.json");
        assert!(matches!(read_json::<serde_json::Value>(&path), Read::Missing));
        std::fs::write(&path, b"  \n").unwrap();
        assert!(matches!(read_json::<serde_json::Value>(&path), Read::Missing));
        assert!(path.exists() && !bad_path(&path).exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_held_file_is_busy_and_never_overwritten() {
        let d = dir("busy");
        std::fs::create_dir_all(&d).unwrap();
        let path = d.join("numeri.json");
        std::fs::write(&path, br#"{"ddt":{"anno":2026,"n":41}}"#).unwrap();
        {
            // Held without sharing, as an antivirus or a sync client may do.
            use std::os::windows::fs::OpenOptionsExt;
            let _held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
            assert!(matches!(read_json::<serde_json::Value>(&path), Read::Busy));
            assert!(is_busy(&path));
            assert!(save(&path, b"{}").is_err());
        }
        // Still refused while no read got through, then free again.
        assert!(save(&path, b"{}").is_err());
        let v: serde_json::Value = load_json(&path).unwrap();
        assert_eq!(v["ddt"]["n"], 41);
        assert!(!is_busy(&path));
        save(&path, b"{}").unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn good_json_reads() {
        let d = dir("good");
        let path = d.join("y.json");
        save(&path, br#"{"n":3}"#).unwrap();
        let v: serde_json::Value = load_json(&path).unwrap();
        assert_eq!(v["n"], 3);
        let _ = std::fs::remove_dir_all(&d);
    }
}
