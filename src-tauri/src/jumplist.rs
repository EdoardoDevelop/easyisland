// The menu of the right click on EasyIsland in the taskbar (asked by Edoardo on
// 24 Oct 2026): the user's quick actions first, the integrations that are on
// with their icons (29 Nov 2026; drawn by the island for the Start menu,
// startmenu.rs `icon_file`, each opening in its own window like there), then
// EasyIsland's own tasks.
// Every entry starts easyisland.exe again with `--do <name>`: the second start
// lands in the single-instance handler (lib.rs), which hands the name to the
// island like a hotkey. Rebuilt at start and whenever the settings are saved.

use crate::i18n::t;
use crate::settings::Settings;
use windows::core::{Interface, GUID, HSTRING};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::Common::{IObjectArray, IObjectCollection};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{DestinationList, EnumerableObjectCollection, ICustomDestinationList, IShellLinkW, ShellLink};

/// System.Title: the text of a jump list entry.
const PKEY_TITLE: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xF29F85E0_4FF9_1068_AB91_08002B27B3D9), pid: 2 };

/// The AppUserModelID of the installer's shortcuts (`identifier` in
/// tauri.conf.json): the window, the pinned icon and this menu must share it,
/// or Windows refuses the list (0x80070005) and groups them apart.
const APP_ID: &str = "it.edoardo.easyisland";

/// Declared at start, before any window exists.
pub fn set_app_id() {
    unsafe {
        let _ = windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(APP_ID));
    }
}

/// At most this many quick actions in the menu (Windows shows about ten entries).
const MAX_ACTIONS: usize = 8;
/// At most this many integrations.
const MAX_INTEGRATIONS: usize = 12;

/// An entry: what (`--do` name or `--settings`), title, icon (.ico; none = EasyIsland's).
type Entry = (String, String, Option<std::path::PathBuf>);

/// The integrations from the island (`set_integrations`) and the rest from the
/// settings (`update`): either one rebuilds the menu with the other as it was.
static INTEGRATIONS: std::sync::Mutex<Vec<Entry>> = std::sync::Mutex::new(Vec::new());
static ACTIONS: std::sync::Mutex<Vec<Entry>> = std::sync::Mutex::new(Vec::new());
/// Only the latest rebuild writes (a slow older one would put an old menu back).
static ROUND: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The integrations that are on: (id, name, icon). Rebuilt only when they changed.
pub fn set_integrations(list: Vec<(String, String, Option<std::path::PathBuf>)>) {
    let mut list: Vec<Entry> = list.into_iter().map(|(id, name, icon)| (format!("integrazione:{}", id.replace('"', "")), name, icon)).collect();
    list.truncate(MAX_INTEGRATIONS);
    {
        let Ok(mut held) = INTEGRATIONS.lock() else { return };
        if *held == list {
            return;
        }
        *held = list;
    }
    rebuild();
}

/// Rebuilds the menu on a thread of its own (COM wants a single-threaded apartment).
pub fn update(settings: &Settings) {
    let mut actions: Vec<Entry> = settings
        .actions
        .iter()
        .filter_map(|a| {
            let id = a.get("id")?.as_str()?.trim();
            let name = a.get("name")?.as_str()?.trim();
            (!id.is_empty() && !name.is_empty()).then(|| (format!("action:{id}"), name.to_string(), None))
        })
        .collect();
    actions.truncate(MAX_ACTIONS);
    if let Ok(mut held) = ACTIONS.lock() {
        *held = actions;
    }
    rebuild();
}

fn rebuild() {
    let actions = ACTIONS.lock().map(|a| a.clone()).unwrap_or_default();
    let integrations = INTEGRATIONS.lock().map(|a| a.clone()).unwrap_or_default();
    let tasks: Vec<Entry> = vec![
        ("open".into(), t("Apri l'isola").into(), None),
        ("ask".into(), t("Chiedi alla chat").into(), None),
        ("screenshot".into(), t("Riquadra e chiedi").into(), None),
        ("--settings".into(), t("Impostazioni…").into(), None),
    ];
    let categories = [(t("Azioni rapide").to_string(), actions), (t("Integrazioni").to_string(), integrations)];
    let round = ROUND.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    std::thread::spawn(move || {
        if ROUND.load(std::sync::atomic::Ordering::Relaxed) != round {
            return;
        }
        if let Err(e) = build(&categories, &tasks) {
            crate::log::line(format!("jump list: {e}"));
        }
    });
}

fn build(categories: &[(String, Vec<Entry>)], tasks: &[Entry]) -> windows::core::Result<()> {
    let exe = std::env::current_exe().map_err(|_| windows::core::Error::empty())?;
    let exe = HSTRING::from(exe.as_os_str());
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let result = (|| {
            let list: ICustomDestinationList = CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER)?;
            list.SetAppID(&HSTRING::from(APP_ID))?;
            let mut slots = 0u32;
            let _removed: IObjectArray = list.BeginList(&mut slots)?;
            // A category of its own is refused (0x80070005) when Windows does not
            // keep recently opened items: its entries then go among the tasks.
            let mut to_tasks: Vec<&Entry> = Vec::new();
            for (name, entries) in categories {
                if entries.is_empty() {
                    continue;
                }
                let col: IObjectCollection = CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)?;
                for e in entries {
                    col.AddObject(&link(&exe, e)?)?;
                }
                if list.AppendCategory(&HSTRING::from(name.as_str()), &col.cast::<IObjectArray>()?).is_err() {
                    to_tasks.extend(entries.iter());
                }
            }
            let col: IObjectCollection = CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)?;
            for e in to_tasks.into_iter().chain(tasks.iter()) {
                col.AddObject(&link(&exe, e)?)?;
            }
            list.AddUserTasks(&col.cast::<IObjectArray>()?)?;
            list.CommitList()
        })();
        if init.is_ok() {
            CoUninitialize();
        }
        result
    }
}

/// One entry: easyisland.exe `--do <what>` (or `--settings`), with its title and icon.
unsafe fn link(exe: &HSTRING, (what, title, icon): &Entry) -> windows::core::Result<IShellLinkW> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(exe)?;
        let args = if what.starts_with("--") { what.to_string() } else { format!("--do \"{what}\"") };
        link.SetArguments(&HSTRING::from(args))?;
        match icon.as_ref().filter(|p| p.is_file()) {
            Some(p) => link.SetIconLocation(&HSTRING::from(p.as_os_str()), 0)?,
            None => link.SetIconLocation(exe, 0)?,
        }
        link.SetDescription(&HSTRING::from(title.as_str()))?;
        let store: IPropertyStore = link.cast()?;
        store.SetValue(&PKEY_TITLE, &PROPVARIANT::from(title.as_str()))?;
        store.Commit()?;
        Ok(link)
    }
}

/// `--do <name>` among the arguments of a second start, if any.
pub fn requested(argv: &[String]) -> Option<String> {
    let i = argv.iter().position(|a| a == "--do")?;
    argv.get(i + 1).map(|s| s.trim_matches('"').to_string()).filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::requested;

    #[test]
    fn reads_the_entry_of_a_second_start() {
        let argv = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(requested(&argv(&["easyisland.exe", "--do", "action:abc"])).as_deref(), Some("action:abc"));
        assert_eq!(requested(&argv(&["easyisland.exe", "--do", "\"ask\""])).as_deref(), Some("ask"));
        assert_eq!(requested(&argv(&["easyisland.exe", "--do"])), None);
        assert_eq!(requested(&argv(&["easyisland.exe", "--settings"])), None);
    }
}
