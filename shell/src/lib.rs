// «EasyIsland» in Explorer's right-click menu, the new one of Windows 11.
//
// That menu only takes an IExplorerCommand registered by a package: the sparse
// package (packaging/shell/AppxManifest.xml, src-tauri/src/shell_menu.rs)
// points Explorer at this DLL, which sits next to easyisland.exe. A flyout
// with two commands, for files and folders, one or many:
// - «Chiedi alla chat»: easyisland.exe --chiedi <paths>
// - «Invia a un collaboratore…»: easyisland.exe --invia <paths>, only while
//   EasyIsland is linked to easymemory (settings.json `easymemoryUrl`).
// The running EasyIsland gets them (single instance, lib.rs `shell_args`).
// Nothing here may panic: it runs inside Explorer's surrogate.

#![allow(non_snake_case)]

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};

use windows::core::{implement, Interface, Ref, Result, BOOL, GUID, HRESULT, HSTRING, PWSTR};
use windows::Win32::Foundation::{CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_NOTIMPL, E_POINTER, HINSTANCE, HMODULE, S_FALSE, S_OK};
use windows::Win32::System::Com::{CoTaskMemFree, IBindCtx, IClassFactory, IClassFactory_Impl};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows::Win32::UI::Shell::{
    IEnumExplorerCommand, IEnumExplorerCommand_Impl, IExplorerCommand, IExplorerCommand_Impl, IShellItemArray, SHStrDupW,
    ECF_DEFAULT, ECF_HASSUBCOMMANDS, ECS_ENABLED, ECS_HIDDEN, SIGDN_FILESYSPATH,
};

/// The class the package's manifest names (AppxManifest.xml, com:Class Id).
pub const CLSID_MENU: GUID = GUID::from_u128(0x7c7095ef_6035_45c4_8f7b_f0881d3847bd);

/// At most this many paths go on the command line (it has a 32 K limit).
const MAX_PATHS: u32 = 200;

static MODULE: AtomicIsize = AtomicIsize::new(0);

#[no_mangle]
extern "system" fn DllMain(hinst: HINSTANCE, reason: u32, _reserved: *mut c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        MODULE.store(hinst.0 as isize, Ordering::Relaxed);
    }
    true.into()
}

/// easyisland.exe, next to this DLL.
fn exe() -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(Some(HMODULE(MODULE.load(Ordering::Relaxed) as *mut c_void)), &mut buf) } as usize;
    let dll = PathBuf::from(String::from_utf16_lossy(buf.get(..n)?));
    Some(dll.parent()?.join("easyisland.exe"))
}

/// A string field of EasyIsland's settings.json, without a JSON parser: the
/// file is EasyIsland's own and these are plain strings.
fn setting(key: &str) -> Option<String> {
    let dir = std::env::var_os("APPDATA")?;
    let text = std::fs::read_to_string(PathBuf::from(dir).join("EasyIsland").join("settings.json")).ok()?;
    field(&text, key)
}

fn field(text: &str, key: &str) -> Option<String> {
    let at = text.find(&format!("\"{key}\""))? + key.len() + 2;
    let rest = text.get(at..)?.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(rest.get(..rest.find('"')?)?.to_string())
}

/// The interface's language: settings.json `language`, else Windows'.
fn english() -> bool {
    match setting("language").as_deref() {
        Some("en") => true,
        Some("it") => false,
        _ => (unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3ff) != 0x10,
    }
}

fn text(it: &str, en: &str) -> Result<PWSTR> {
    unsafe { SHStrDupW(&HSTRING::from(if english() { en } else { it })) }
}

/// The selected items' paths (files and folders of the file system only).
fn paths(items: Ref<'_, IShellItemArray>) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(items) = items.ok() else { return out };
    let count = unsafe { items.GetCount() }.unwrap_or(0).min(MAX_PATHS);
    for i in 0..count {
        let Ok(item) = (unsafe { items.GetItemAt(i) }) else { continue };
        if let Ok(p) = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) } {
            if let Ok(s) = unsafe { p.to_string() } {
                out.push(s);
            }
            unsafe { CoTaskMemFree(Some(p.0 as *const c_void)) };
        }
    }
    out
}

/// One argument for CreateProcess: quoted, a trailing backslash doubled
/// (`"D:\\"`: otherwise it would escape the closing quote).
fn quoted(arg: &str) -> String {
    let trail = arg.len() - arg.trim_end_matches('\\').len();
    format!("\"{}{}\"", arg, "\\".repeat(trail))
}

/// easyisland.exe with the paths, outside this package: Explorer's surrogate
/// runs with the package's identity, and a child that kept it could see a
/// redirected AppData (docs/sviluppo.md). The desktop app policy «override»
/// starts it as an ordinary desktop process.
fn start(exe: &std::path::Path, flag: &str, list: &[String]) -> Result<()> {
    use windows::Win32::System::Threading::{
        CreateProcessW, DeleteProcThreadAttributeList, InitializeProcThreadAttributeList, UpdateProcThreadAttribute,
        EXTENDED_STARTUPINFO_PRESENT, LPPROC_THREAD_ATTRIBUTE_LIST, PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_DESKTOP_APP_POLICY,
        STARTUPINFOEXW,
    };
    use windows::Win32::Foundation::CloseHandle;
    const BREAKAWAY_OVERRIDE: u32 = 0x04;
    let exe_s = exe.to_string_lossy().to_string();
    let mut line = quoted(&exe_s);
    line.push(' ');
    line.push_str(flag);
    for p in list {
        line.push(' ');
        line.push_str(&quoted(p));
    }
    let mut wide: Vec<u16> = line.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let mut size = 0usize;
        let _ = InitializeProcThreadAttributeList(None, 1, None, &mut size);
        let mut buf = vec![0u8; size.max(64)];
        let attrs = LPPROC_THREAD_ATTRIBUTE_LIST(buf.as_mut_ptr() as *mut c_void);
        let mut si = STARTUPINFOEXW::default();
        si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        let policy: u32 = BREAKAWAY_OVERRIDE;
        let with_policy = InitializeProcThreadAttributeList(Some(attrs), 1, None, &mut size).is_ok()
            && UpdateProcThreadAttribute(attrs, 0, PROC_THREAD_ATTRIBUTE_DESKTOP_APP_POLICY as usize,
                Some(&policy as *const u32 as *const c_void), std::mem::size_of::<u32>(), None, None).is_ok();
        if with_policy {
            si.lpAttributeList = attrs;
        }
        let mut pi = PROCESS_INFORMATION::default();
        let dir = exe.parent().map(|d| HSTRING::from(d.as_os_str())).unwrap_or_default();
        let made = CreateProcessW(&HSTRING::from(exe_s.as_str()), Some(PWSTR(wide.as_mut_ptr())), None, None, false,
            if with_policy { EXTENDED_STARTUPINFO_PRESENT } else { Default::default() }, None, &dir,
            &si.StartupInfo, &mut pi);
        if with_policy {
            DeleteProcThreadAttributeList(attrs);
        }
        made?;
        let _ = CloseHandle(pi.hThread);
        let _ = CloseHandle(pi.hProcess);
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Ask,
    Send,
}

/// The flyout «EasyIsland».
#[implement(IExplorerCommand)]
struct Root;

impl IExplorerCommand_Impl for Root_Impl {
    fn GetTitle(&self, _: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        text("EasyIsland", "EasyIsland")
    }
    fn GetIcon(&self, _: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        let exe = exe().ok_or(windows::core::Error::from(E_POINTER))?;
        unsafe { SHStrDupW(&HSTRING::from(format!("{},0", exe.display()))) }
    }
    fn GetToolTip(&self, _: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        Err(E_NOTIMPL.into())
    }
    fn GetCanonicalName(&self) -> Result<GUID> {
        Ok(CLSID_MENU)
    }
    fn GetState(&self, _: Ref<'_, IShellItemArray>, _: BOOL) -> Result<u32> {
        Ok(ECS_ENABLED.0 as u32)
    }
    fn Invoke(&self, _: Ref<'_, IShellItemArray>, _: Ref<'_, IBindCtx>) -> Result<()> {
        Ok(())
    }
    fn GetFlags(&self) -> Result<u32> {
        Ok(ECF_HASSUBCOMMANDS.0 as u32)
    }
    fn EnumSubCommands(&self) -> Result<IEnumExplorerCommand> {
        Ok(Subs { items: vec![Command(Kind::Ask).into(), Command(Kind::Send).into()], at: AtomicUsize::new(0) }.into())
    }
}

/// One of the two commands of the flyout.
#[implement(IExplorerCommand)]
struct Command(Kind);

impl IExplorerCommand_Impl for Command_Impl {
    fn GetTitle(&self, _: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        match self.0 {
            Kind::Ask => text("Chiedi alla chat", "Ask the chat"),
            Kind::Send => text("Invia a un collaboratore…", "Send to a collaborator…"),
        }
    }
    fn GetIcon(&self, _: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        Err(E_NOTIMPL.into())
    }
    fn GetToolTip(&self, _: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        Err(E_NOTIMPL.into())
    }
    fn GetCanonicalName(&self) -> Result<GUID> {
        Ok(match self.0 {
            Kind::Ask => GUID::from_u128(0x7c7095ef_6035_45c4_8f7b_f0881d3847be),
            Kind::Send => GUID::from_u128(0x7c7095ef_6035_45c4_8f7b_f0881d3847bf),
        })
    }
    fn GetState(&self, _: Ref<'_, IShellItemArray>, _: BOOL) -> Result<u32> {
        // Sending needs the group's service.
        let linked = setting("easymemoryUrl").is_some_and(|u| !u.trim().is_empty());
        Ok(if self.0 == Kind::Send && !linked { ECS_HIDDEN.0 as u32 } else { ECS_ENABLED.0 as u32 })
    }
    fn Invoke(&self, items: Ref<'_, IShellItemArray>, _: Ref<'_, IBindCtx>) -> Result<()> {
        let list = paths(items);
        if list.is_empty() {
            return Ok(());
        }
        let exe = exe().ok_or(windows::core::Error::from(E_POINTER))?;
        let flag = if self.0 == Kind::Ask { "--chiedi" } else { "--invia" };
        start(&exe, flag, &list)
    }
    fn GetFlags(&self) -> Result<u32> {
        Ok(ECF_DEFAULT.0 as u32)
    }
    fn EnumSubCommands(&self) -> Result<IEnumExplorerCommand> {
        Err(E_NOTIMPL.into())
    }
}

#[implement(IEnumExplorerCommand)]
struct Subs {
    items: Vec<IExplorerCommand>,
    at: AtomicUsize,
}

impl IEnumExplorerCommand_Impl for Subs_Impl {
    fn Next(&self, celt: u32, out: *mut Option<IExplorerCommand>, fetched: *mut u32) -> HRESULT {
        if out.is_null() {
            return E_POINTER;
        }
        let mut n = 0u32;
        while n < celt {
            let i = self.at.fetch_add(1, Ordering::Relaxed);
            let Some(c) = self.items.get(i) else { break };
            unsafe { out.add(n as usize).write(Some(c.clone())) };
            n += 1;
        }
        if !fetched.is_null() {
            unsafe { fetched.write(n) };
        }
        if n == celt { S_OK } else { S_FALSE }
    }
    fn Skip(&self, celt: u32) -> Result<()> {
        self.at.fetch_add(celt as usize, Ordering::Relaxed);
        Ok(())
    }
    fn Reset(&self) -> Result<()> {
        self.at.store(0, Ordering::Relaxed);
        Ok(())
    }
    fn Clone(&self) -> Result<IEnumExplorerCommand> {
        Ok(Subs { items: self.items.clone(), at: AtomicUsize::new(self.at.load(Ordering::Relaxed)) }.into())
    }
}

#[implement(IClassFactory)]
struct Factory;

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(&self, outer: Ref<'_, windows::core::IUnknown>, riid: *const GUID, ppv: *mut *mut c_void) -> Result<()> {
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        if riid.is_null() || ppv.is_null() {
            return Err(E_POINTER.into());
        }
        let root: IExplorerCommand = Root.into();
        unsafe { root.query(riid, ppv).ok() }
    }
    fn LockServer(&self, _: BOOL) -> Result<()> {
        Ok(())
    }
}

#[no_mangle]
extern "system" fn DllGetClassObject(clsid: *const GUID, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    if clsid.is_null() || riid.is_null() || ppv.is_null() {
        return E_POINTER;
    }
    if unsafe { *clsid } != CLSID_MENU {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let factory: IClassFactory = Factory.into();
    unsafe { factory.query(riid, ppv) }
}

#[no_mangle]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_a_setting() {
        let text = r#"{ "language": "en", "easymemoryUrl" : "https://x", "vuoto": "" }"#;
        assert_eq!(super::field(text, "easymemoryUrl").as_deref(), Some("https://x"));
        assert_eq!(super::field(text, "language").as_deref(), Some("en"));
        assert_eq!(super::field(text, "vuoto").as_deref(), Some(""));
        assert_eq!(super::field(text, "manca"), None);
        assert_eq!(super::quoted(r"C:\a b\c.txt"), r#""C:\a b\c.txt""#);
        assert_eq!(super::quoted("D:\\"), "\"D:\\\\\"");
    }
}
