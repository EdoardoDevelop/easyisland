//! Data files written whole or not at all, read without losing a damaged one.
//!
//! `save` writes a temporary file next to the target, flushes it to disk and
//! renames it over the target (an atomic replace on NTFS): a crash or a power
//! cut in the middle leaves the old file, never half a file.
//!
//! `load_json` tells "no file" from "a file that cannot be read": the second is
//! renamed to `<name>.bad` before the caller starts again from the defaults, so
//! the next `save` does not overwrite the only copy of what was there.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Writes `bytes` to `path` whole or not at all, creating its folder.
pub fn save(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    static SEQ: AtomicU64 = AtomicU64::new(0);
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
}

/// Reads a JSON file; an unreadable one goes aside (`set_aside`).
pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Read<T> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Read::Missing,
        // Locked or denied: leave it where it is, it may read next time.
        Err(_) => return Read::Missing,
    };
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

/// The value in a JSON file, or None for missing and unreadable (put aside).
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
    fn good_json_reads() {
        let d = dir("good");
        let path = d.join("y.json");
        save(&path, br#"{"n":3}"#).unwrap();
        let v: serde_json::Value = load_json(&path).unwrap();
        assert_eq!(v["n"], 3);
        let _ = std::fs::remove_dir_all(&d);
    }
}
