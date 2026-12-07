// Dropped files are copied into %LOCALAPPDATA%\EasyIsland\inbox so the original is
// never touched and the copy survives the drag source going away.
//
// The inbox is the island's tray ("Vassoio"): temporary. It is emptied every
// time EasyIsland starts (so after a restart of the PC too), and by hand, one
// file or all of them. A file of the tray can be dragged out into another app
// (`drag_out`).
//
// Only the files the user pins ("kept") stay: across restarts and "Svuota".
// Their names are listed in inbox-kept.json next to the inbox, never inside it.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::Serialize;

use crate::settings;
use crate::i18n::{t, tf};

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DroppedFile {
    pub name: String,
    pub path: String,
    pub size: u64,
}

/// Something attached to the chat's question: a file (copied into the
/// Vassoio, like a drop) or a folder (left where it is: the engine gets its
/// path and an outline of what is inside).
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ChatAttachment {
    pub name: String,
    pub path: String,
    pub folder: bool,
}

/// Attachments to one question, at most.
pub const MAX_ATTACH: usize = 20;

/// The paths dropped, pasted or picked, as attachments: files into the
/// Vassoio, folders as they are. Paths that are gone are skipped.
pub fn attach(paths: &[String]) -> Result<Vec<ChatAttachment>, String> {
    let mut out = Vec::new();
    let mut last_err = None;
    for p in paths.iter().take(MAX_ATTACH) {
        let path = Path::new(p);
        if path.is_dir() {
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| p.clone());
            out.push(ChatAttachment { name, path: p.clone(), folder: true });
        } else if path.is_file() {
            match ingest(p) {
                Ok(f) => out.push(ChatAttachment { name: f.name, path: f.path, folder: false }),
                Err(e) => last_err = Some(e),
            }
        }
    }
    match (out.is_empty(), last_err) {
        (true, Some(e)) => Err(e),
        _ => Ok(out),
    }
}

/// Lines of a folder's outline, at most.
const OUTLINE_LINES: usize = 300;
/// How deep the outline goes.
const OUTLINE_DEPTH: usize = 4;
/// Folders not worth listing: generated or version control.
const OUTLINE_SKIP: &[&str] = &[".git", "node_modules", "target", ".venv", "__pycache__", "dist", "build", ".next", "bin", "obj"];

/// What is inside a folder, for an engine that cannot open it: one line per
/// entry, indented by depth, folders first, «…» when it stops early.
pub fn folder_outline(root: &Path) -> String {
    fn walk(dir: &Path, depth: usize, lines: &mut Vec<String>, more: &mut bool) {
        let Ok(read) = std::fs::read_dir(dir) else { return };
        let mut entries: Vec<(bool, String, u64, PathBuf)> = read
            .flatten()
            .map(|e| {
                let meta = e.metadata().ok();
                let is_dir = meta.as_ref().is_some_and(|m| m.is_dir());
                (is_dir, e.file_name().to_string_lossy().to_string(), meta.map_or(0, |m| m.len()), e.path())
            })
            .collect();
        entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase())));
        let pad = "  ".repeat(depth);
        for (is_dir, name, size, path) in entries {
            if lines.len() >= OUTLINE_LINES {
                *more = true;
                return;
            }
            if is_dir {
                let skip = OUTLINE_SKIP.contains(&name.as_str());
                lines.push(format!("{pad}{name}/{}", if skip { " …" } else { "" }));
                if !skip && depth + 1 < OUTLINE_DEPTH {
                    walk(&path, depth + 1, lines, more);
                }
            } else {
                lines.push(format!("{pad}{name} ({} KB)", size.div_ceil(1024)));
            }
        }
    }
    let mut lines = Vec::new();
    let mut more = false;
    walk(root, 0, &mut lines, &mut more);
    if lines.is_empty() {
        return t("(vuota)").to_string();
    }
    if more {
        lines.push(tf("… e altri: mostrati i primi {n}.", &[("n", &OUTLINE_LINES)]));
    }
    lines.join("\n")
}

pub fn inbox_dir() -> PathBuf {
    #[cfg(test)]
    if let Some(dir) = TEST_INBOX.with(|d| d.borrow().clone()) {
        return dir;
    }
    settings::local_dir().join("inbox")
}

// A test's own tray: the user's real one is never touched, and nothing running
// next to the test (the app, other tests) can empty it halfway.
#[cfg(test)]
thread_local! {
    static TEST_INBOX: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

pub fn ingest(source: &str) -> Result<DroppedFile, String> {
    let src = Path::new(source);
    let meta = std::fs::metadata(src).map_err(|e| tf("impossibile leggere {source}: {e}", &[("source", &source), ("e", &e)]))?;
    if meta.is_dir() {
        return Err(t("Le cartelle non si possono ancora rilasciare.").into());
    }

    let dir = inbox_dir();
    // Dragged from the tray back onto the island: it is already here.
    if in_dir(src, &dir) {
        return Ok(DroppedFile {
            name: src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "file".into()),
            path: src.to_string_lossy().to_string(),
            size: meta.len(),
        });
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let name = src
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".into());

    let dest = unique_dest(&dir, &name);
    std::fs::copy(src, &dest).map_err(|e| tf("copia non riuscita: {e}", &[("e", &e)]))?;
    // CopyFileEx carries the source's timestamps across, so a file last edited
    // three years ago would arrive already older than the sweep window and be
    // listed by its date as if dropped long ago. The tray sorts by when *we* copied it.
    if let Ok(file) = std::fs::File::options().write(true).open(&dest) {
        let _ = file.set_modified(SystemTime::now());
    }

    Ok(DroppedFile {
        name,
        path: dest.to_string_lossy().to_string(),
        size: meta.len(),
    })
}

/// `name` in `dir`, or "name (2).ext", "name (3).ext"… when it is taken.
pub(crate) fn unique_dest(dir: &Path, name: &str) -> PathBuf {
    let dest = dir.join(name);
    if !dest.exists() {
        return dest;
    }
    let p = Path::new(name);
    let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let ext = p.extension().map(|s| format!(".{}", s.to_string_lossy())).unwrap_or_default();
    (2..1000)
        .map(|i| dir.join(format!("{stem} ({i}){ext}")))
        .find(|c| !c.exists())
        .unwrap_or(dest)
}

/// A file made by EasyIsland itself (a screenshot, a picture from the clipboard)
/// lands in the inbox like a dropped one, so the chat and the tray ("Vassoio") see it.
pub fn save_new(name: &str, bytes: &[u8]) -> Result<DroppedFile, String> {
    let dir = inbox_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dest = unique_dest(&dir, name);
    std::fs::write(&dest, bytes).map_err(|e| tf("salvataggio non riuscito: {e}", &[("e", &e)]))?;
    Ok(DroppedFile {
        name: dest.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| name.to_string()),
        path: dest.to_string_lossy().to_string(),
        size: bytes.len() as u64,
    })
}

/// True when `path` is a file directly inside `dir` (paths compared without case, as Windows does).
fn in_dir(path: &Path, dir: &Path) -> bool {
    let norm = |p: &Path| std::fs::canonicalize(p).map(|c| c.to_string_lossy().to_lowercase()).unwrap_or_default();
    match path.parent() {
        Some(parent) => !norm(dir).is_empty() && norm(parent) == norm(dir),
        None => false,
    }
}

/// Drags `path` out of the island into another app (a mail, Teams, Explorer),
/// as a copy. Runs on the window's thread: Windows' own drag loop, with the
/// shell's data object and drop source, so nothing of ours has to be a COM object.
pub fn drag_out(hwnd: windows::Win32::Foundation::HWND, path: &Path) -> Result<(), String> {
    use windows::core::HSTRING;
    use windows::Win32::System::Com::{IBindCtx, IDataObject};
    use windows::Win32::System::Ole::{IDropSource, OleInitialize, OleUninitialize, DROPEFFECT_COPY};
    use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName, SHDoDragDrop, BHID_DataObject};
    unsafe {
        // Already initialised on the window's thread (S_FALSE) in practice; balanced either way.
        let ole = OleInitialize(None).is_ok();
        let result = (|| -> windows::core::Result<()> {
            let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path.as_os_str()), None::<&IBindCtx>)?;
            let data: IDataObject = item.BindToHandler(None::<&IBindCtx>, &BHID_DataObject)?;
            SHDoDragDrop(Some(hwnd), &data, None::<&IDropSource>, DROPEFFECT_COPY).map(|_| ())
        })();
        if ole {
            OleUninitialize();
        }
        result.map_err(|e| tf("Trascinamento non riuscito: {e}", &[("e", &e.message())]))

    }
}

// ── The tray (the "Vassoio" view) ───────────────────────────────────────────

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InboxFile {
    pub name: String,
    pub path: String,
    pub size: u64,
    /// When it was dropped (the copy is stamped then), ms since 1970.
    pub at: u64,
    /// Pinned by the user: survives restarts and "Svuota".
    pub kept: bool,
    /// Received from a collaborator (easymemory_file.rs): who sent it, and the note.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub from: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
}

fn received_file() -> PathBuf {
    settings::local_dir().join("inbox-received.json")
}

/// Who sent the files received through easymemory (name in lower case → {from, note}).
fn received() -> std::collections::HashMap<String, (String, String)> {
    std::fs::read_to_string(received_file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

/// A file of the tray came from a collaborator.
pub fn set_received(name: &str, from: &str, note: &str) -> Result<(), String> {
    inbox_path(name)?;
    let mut all = received();
    // Only the files still in the tray.
    let here: HashSet<String> = std::fs::read_dir(inbox_dir())
        .map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect())
        .unwrap_or_default();
    all.retain(|k, _| here.contains(k));
    all.insert(name.to_lowercase(), (from.to_string(), note.to_string()));
    let json = serde_json::to_string(&all).map_err(|e| e.to_string())?;
    crate::settings::write_atomic(&received_file(), json.as_bytes()).map_err(|e| e.to_string())
}

fn kept_file() -> PathBuf {
    settings::local_dir().join("inbox-kept.json")
}

/// The names of the pinned files (lower case, as Windows compares them).
fn kept_names() -> HashSet<String> {
    std::fs::read_to_string(kept_file())
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|n| n.to_lowercase())
        .collect()
}

fn save_kept(names: &HashSet<String>) -> Result<(), String> {
    let mut list: Vec<&String> = names.iter().collect();
    list.sort();
    let json = serde_json::to_string(&list).map_err(|e| e.to_string())?;
    crate::settings::write_atomic(&kept_file(), json.as_bytes()).map_err(|e| tf("Salvataggio non riuscito: {e}", &[("e", &e)]))
}

/// Pins or unpins one file of the tray.
pub fn set_kept(name: &str, keep: bool) -> Result<(), String> {
    inbox_path(name)?;
    let mut names = kept_names();
    let key = name.to_lowercase();
    if keep { names.insert(key) } else { names.remove(&key) };
    save_kept(&names)
}

/// Every copy in the inbox, newest first.
pub fn list_inbox() -> Vec<InboxFile> {
    let kept = kept_names();
    let from = received();
    let Ok(entries) = std::fs::read_dir(inbox_dir()) else { return Vec::new() };
    let mut out: Vec<InboxFile> = entries
        .flatten()
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            if !meta.is_file() {
                return None;
            }
            let at = meta
                .modified()
                .ok()?
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            let name = e.file_name().to_string_lossy().to_string();
            let (sender, note) = from.get(&name.to_lowercase()).cloned().unwrap_or_default();
            Some(InboxFile {
                from: sender,
                note,
                kept: kept.contains(&name.to_lowercase()),
                name,
                path: e.path().to_string_lossy().to_string(),
                size: meta.len(),
                at,
            })
        })
        .collect();
    out.sort_by(|a, b| b.at.cmp(&a.at));
    out
}

/// A file of the inbox by name. Only a bare name is accepted, so nothing
/// outside the inbox can ever be reached.
pub fn inbox_path(name: &str) -> Result<PathBuf, String> {
    let bare = Path::new(name).file_name().map(|n| n.to_string_lossy().to_string());
    if bare.as_deref() != Some(name) || name.is_empty() || name == "." || name == ".." {
        return Err(t("Nome di file non valido").into());
    }
    let path = inbox_dir().join(name);
    if !path.is_file() {
        return Err(t("Il file non c'è più").into());
    }
    Ok(path)
}

/// Deletes one copy, pinned or not (the original the user dropped is never touched).
pub fn delete_from_inbox(name: &str) -> Result<(), String> {
    std::fs::remove_file(inbox_path(name)?).map_err(|e| tf("Eliminazione non riuscita: {e}", &[("e", &e)]))?;
    let mut names = kept_names();
    if names.remove(&name.to_lowercase()) {
        save_kept(&names)?;
    }
    Ok(())
}

/// Deletes every copy that is not pinned ("Svuota", and every start); returns
/// how many went. Pins whose file is gone are forgotten.
pub fn clear_inbox() -> usize {
    let files = list_inbox();
    let gone = files
        .iter()
        .filter(|f| !f.kept && std::fs::remove_file(&f.path).is_ok())
        .count();
    let present: HashSet<String> = files.iter().filter(|f| f.kept).map(|f| f.name.to_lowercase()).collect();
    if present != kept_names() {
        let _ = save_kept(&present);
    }
    gone
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_folder_outline_lists_and_skips() {
        let base = std::env::temp_dir().join(format!("easyisland-outline-{}", std::process::id()));
        std::fs::create_dir_all(base.join("src")).unwrap();
        std::fs::create_dir_all(base.join("node_modules").join("x")).unwrap();
        std::fs::write(base.join("src").join("main.rs"), "fn main() {}").unwrap();
        std::fs::write(base.join("leggimi.md"), "ciao").unwrap();
        let o = super::folder_outline(&base);
        assert!(o.contains("src/
  main.rs (1 KB)"), "{o}");
        assert!(o.contains("node_modules/ …") && !o.contains("  x/"), "{o}");
        assert!(o.contains("leggimi.md"), "{o}");
        let _ = std::fs::remove_dir_all(&base);
    }

    use super::*;

    #[test]
    fn inbox_names_cannot_leave_the_inbox() {
        for bad in ["", ".", "..", r"..\settings.json", "../x", r"C:\Windows\win.ini", "sub/a.txt"] {
            assert!(inbox_path(bad).is_err(), "{bad} was accepted");
        }
    }

    #[test]
    fn ingest_copies_and_never_overwrites() {
        let tmp = std::env::temp_dir().join(format!("easyisland-test-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let inbox = std::env::temp_dir().join(format!("easyisland-test-inbox-{}", std::process::id()));
        super::TEST_INBOX.with(|d| *d.borrow_mut() = Some(inbox.clone()));
        let source = tmp.join("note.txt");
        std::fs::write(&source, b"hello").unwrap();

        let first = ingest(source.to_str().unwrap()).unwrap();
        assert_eq!(first.name, "note.txt");
        assert_eq!(std::fs::read(&first.path).unwrap(), b"hello");

        // A second drop of the same name must not clobber the first copy.
        std::fs::write(&source, b"second").unwrap();
        let second = ingest(source.to_str().unwrap()).unwrap();
        assert_ne!(first.path, second.path);
        assert_eq!(std::fs::read(&first.path).unwrap(), b"hello");
        assert_eq!(std::fs::read(&second.path).unwrap(), b"second");

        // Folders are refused rather than silently ignored.
        assert!(ingest(tmp.to_str().unwrap()).is_err());

        // An ancient source is listed by when it was dropped, not by its own date.
        let old_source = tmp.join("ancient.txt");
        std::fs::write(&old_source, b"old").unwrap();
        let long_ago = SystemTime::now() - std::time::Duration::from_secs(30 * 24 * 60 * 60);
        std::fs::File::options()
            .write(true)
            .open(&old_source)
            .unwrap()
            .set_modified(long_ago)
            .unwrap();
        let aged = ingest(old_source.to_str().unwrap()).unwrap();
        let stamped = std::fs::metadata(&aged.path).unwrap().modified().unwrap();
        assert!(SystemTime::now().duration_since(stamped).unwrap().as_secs() < 60, "the copy keeps the source's date");

        // Dragged from the tray back onto the island: no second copy.
        let again = ingest(&aged.path).unwrap();
        assert_eq!(again.path, aged.path);
        let _ = std::fs::remove_file(&aged.path);

        let _ = std::fs::remove_file(&first.path);
        let _ = std::fs::remove_file(&second.path);
        let _ = std::fs::remove_dir_all(&tmp);
        let _ = std::fs::remove_dir_all(&inbox);
        super::TEST_INBOX.with(|d| *d.borrow_mut() = None);
    }
}

// ---------------------------------------------------------------- viewer

/// What the viewer of a card shows inline: pictures, audio, video, PDF.
const VIEW_BYTES: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "mp3", "wav", "ogg", "opus", "oga", "aac", "flac", "m4a", "weba", "mp4", "webm", "mov", "m4v", "ogv",
    "pdf",
];
/// …and as text.
const VIEW_TEXT: &[&str] = &["txt", "md", "csv", "json", "log", "xml", "html", "htm", "ini", "yaml", "yml"];
const VIEW_MAX: u64 = 200 * 1024 * 1024;
const VIEW_TEXT_MAX: usize = 200 * 1024;

fn ext_of(path: &Path) -> String {
    path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase()
}

/// The bytes of a file for the viewer: only the kinds it shows, at most 200 MB.
pub fn viewer_bytes(path: &str) -> Result<Vec<u8>, String> {
    let p = Path::new(path);
    if !VIEW_BYTES.contains(&ext_of(p).as_str()) {
        return Err(t("Questo tipo di file non si mostra qui.").into());
    }
    let meta = std::fs::metadata(p).map_err(|e| tf("File non leggibile: {e}", &[("e", &e)]))?;
    if meta.len() > VIEW_MAX {
        return Err(t("Il file supera i 200 MB: aprilo con il suo programma.").into());
    }
    std::fs::read(p).map_err(|e| tf("File non leggibile: {e}", &[("e", &e)]))
}

/// The text of a file for the viewer: text files as they are, Word as text.
pub fn viewer_text(path: &str) -> Result<String, String> {
    let p = Path::new(path);
    let ext = ext_of(p);
    let text = if matches!(ext.as_str(), "docx" | "dotx" | "docm" | "dotm" | "xlsx" | "xlsm") {
        crate::docx::text_of_file(p).unwrap_or_else(|| Err(t("Questo tipo di file non si mostra qui.").into()))?
    } else if VIEW_TEXT.contains(&ext.as_str()) {
        let bytes = std::fs::read(p).map_err(|e| tf("File non leggibile: {e}", &[("e", &e)]))?;
        String::from_utf8_lossy(bytes.get(..bytes.len().min(VIEW_TEXT_MAX)).unwrap_or_default()).into_owned()
    } else {
        return Err(t("Questo tipo di file non si mostra qui.").into());
    };
    Ok(text.chars().take(VIEW_TEXT_MAX).collect())
}
