// «EasyIsland» in Explorer's right-click menu, the new one of Windows 11
// (Edoardo, 29/11/2026: not under «Mostra altre opzioni»).
//
// That menu takes only commands of a package: easyisland-shell.msix (a sparse
// package, packaging/shell/AppxManifest.xml, signed with the EasyIsland
// certificate by scripts/shell-pack.mjs) sits next to easyisland.exe with
// easyisland_shell.dll (shell/) and easyisland.cer. Turned on in Impostazioni
// → Generale, after a click: Windows trusts the certificate (Trusted People of
// the PC: one UAC prompt) and the package is registered for this user with
// EasyIsland's folder as its external location. A new version of EasyIsland
// registers its own package at start (`refresh`). The DLL starts
// easyisland.exe --chiedi|--invia <paths>: `take` hands them to the island.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::i18n::{t, tf};
use crate::zip::powershell;

const PACKAGE: &str = "EasyIsland.ShellMenu";

/// Paths from the menu, waiting for the island: ("chiedi" | "invia", paths).
static PENDING: Mutex<Option<(String, Vec<String>)>> = Mutex::new(None);

#[derive(Serialize)]
pub struct Status {
    /// The package and the DLL are next to easyisland.exe (an installed EasyIsland).
    pub available: bool,
    /// Registered for this user.
    pub on: bool,
    /// The registered package is this version's.
    pub current: bool,
}

fn dir() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(PathBuf::from)
}

fn files() -> Option<(PathBuf, PathBuf, PathBuf)> {
    let d = dir()?;
    let (msix, dll, cer) = (d.join("easyisland-shell.msix"), d.join("easyisland_shell.dll"), d.join("easyisland.cer"));
    (msix.is_file() && dll.is_file() && cer.is_file()).then_some((msix, dll, cer))
}

fn version() -> String {
    format!("{}.0", env!("CARGO_PKG_VERSION"))
}

async fn registered() -> Option<String> {
    let v = powershell(&format!("(Get-AppxPackage -Name {PACKAGE}).Version"), &[], Duration::from_secs(30)).await.ok()?;
    let v = v.trim().to_string();
    (!v.is_empty()).then_some(v)
}

pub async fn status() -> Status {
    let reg = registered().await;
    Status { available: files().is_some(), on: reg.is_some(), current: reg.as_deref() == Some(version().as_str()) }
}

const TRUST: &str = r#"$ErrorActionPreference='Stop'
$c=New-Object Security.Cryptography.X509Certificates.X509Certificate2 $env:EI_CER
if (Test-Path ("Cert:\LocalMachine\TrustedPeople\" + $c.Thumbprint)) { 'ok'; exit }
$p=Start-Process -FilePath certutil.exe -ArgumentList @('-addstore','TrustedPeople',('"' + $env:EI_CER + '"')) -Verb RunAs -WindowStyle Hidden -Wait -PassThru
if (Test-Path ("Cert:\LocalMachine\TrustedPeople\" + $c.Thumbprint)) { 'ok' } else { 'no' }"#;

const REGISTER: &str = r#"$ErrorActionPreference='Stop'
Add-AppxPackage -Path $env:EI_MSIX -ExternalLocation $env:EI_DIR -ForceUpdateFromAnyVersion"#;

const UNREGISTER: &str = r#"$ErrorActionPreference='Stop'
Get-AppxPackage -Name EasyIsland.ShellMenu | Remove-AppxPackage"#;

async fn register(msix: &PathBuf) -> Result<(), String> {
    let d = dir().ok_or_else(|| t("Cartella di EasyIsland non trovata."))?;
    powershell(REGISTER, &[("EI_MSIX", &msix.to_string_lossy()), ("EI_DIR", &d.to_string_lossy())], Duration::from_secs(120))
        .await
        .map(|_| ())
        .map_err(|e| tf("Windows non ha accettato la voce del menu: {e}", &[("e", &e)]))
}

/// On (after the user's click in Impostazioni) or off.
pub async fn set(on: bool) -> Result<Status, String> {
    if on {
        let (msix, _, cer) = files().ok_or_else(|| t("Manca il pacchetto del menu: reinstalla EasyIsland dall'installer."))?;
        let need = t("Serve il permesso di amministratore, una volta sola, perché Windows si fidi del certificato di EasyIsland.");
        // UAC answered «No» (or left to expire): Start-Process says «annullata dall'utente».
        let trusted = powershell(TRUST, &[("EI_CER", &cer.to_string_lossy())], Duration::from_secs(180))
            .await
            .map_err(|e| if e.contains("1223") || e.to_lowercase().contains("annullat") || e.to_lowercase().contains("cancel") { need.to_string() } else { tf("Certificato non installato: {e}", &[("e", &e)]) })?;
        if trusted.lines().last().map(str::trim) != Some("ok") {
            return Err(need.into());
        }
        register(&msix).await?;
    } else {
        powershell(UNREGISTER, &[], Duration::from_secs(60))
            .await
            .map_err(|e| tf("Voce non tolta: {e}", &[("e", &e)]))?;
    }
    Ok(status().await)
}

/// At start: a registered package of another version follows this one (its
/// manifest, its DLL). Silent: the user turned it on already.
pub async fn refresh() {
    let Some(reg) = registered().await else { return };
    if reg == version() {
        return;
    }
    if let Some((msix, _, _)) = files() {
        match register(&msix).await {
            Ok(()) => crate::log::line(format!("menu di Esplora file: {reg} → {}", version())),
            Err(e) => crate::log::line(format!("menu di Esplora file non aggiornato: {e}")),
        }
    }
}

/// `--chiedi <paths>` or `--invia <paths>` on the command line (from the DLL).
pub fn args(argv: &[String]) -> Option<(String, Vec<String>)> {
    let at = argv.iter().position(|a| a == "--chiedi" || a == "--invia")?;
    let kind = argv.get(at)?.trim_start_matches("--").to_string();
    let paths: Vec<String> = argv.iter().skip(at + 1).filter(|p| !p.starts_with("--")).cloned().collect();
    (!paths.is_empty()).then_some((kind, paths))
}

/// Kept for the island, which asks for it (`take`) at start and on the event.
pub fn keep(kind: String, paths: Vec<String>) {
    if let Ok(mut p) = PENDING.lock() {
        *p = Some((kind, paths));
    }
}

pub fn deliver(app: &AppHandle, kind: String, paths: Vec<String>) {
    keep(kind, paths);
    let _ = app.emit_to(crate::island::WINDOW_LABEL, "shell-menu", ());
}

pub fn take() -> Option<(String, Vec<String>)> {
    PENDING.lock().ok()?.take()
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_the_arguments() {
        let a = |v: &[&str]| super::args(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(a(&["--chiedi", r"C:\a.txt", r"D:\"]), Some(("chiedi".into(), vec![r"C:\a.txt".into(), r"D:\".into()])));
        assert_eq!(a(&["--invia", r"C:\x"]).map(|x| x.0), Some("invia".into()));
        assert_eq!(a(&["--invia"]), None);
        assert_eq!(a(&["--settings"]), None);
    }
}
