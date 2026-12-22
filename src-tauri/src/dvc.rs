// Devolutions Cloud / Devolutions Hub inside the Remote Desktop Manager
// integration (asked by Edoardo on 4 November 2026, from @claudio's tests on
// the work PC, docs/idee.md → Devolutions Cloud). RDM's own module and MCP do
// not see the cloud vaults; the Hub cmdlets of `Devolutions.PowerShell` do,
// with an Application identity (Is enabled, Can access user vaults, no admin).
//
// - Address, Application Key and Secret: Impostazioni → Remote Desktop
//   Manager, kept in the Credential Manager (`dvc-url`, `dvc-key`,
//   `dvc-secret`); they reach PowerShell as environment variables of that one
//   process, cleared as soon as it has connected. One identity per PC.
// - Reading («Sincronizza»): vaults and entries with name, type, folder, host,
//   user name and id, never a password; kept encrypted for this Windows user
//   (`dvc-cache.bin`, DPAPI). The connections join RDM's search.
// - A password goes only to the clipboard, marked private (no Windows history,
//   no cloud clipboard, not in EasyIsland's Appunti), and is emptied after
//   `CLIP_SECONDS` if nothing else was copied meanwhile. Never on screen, never
//   to a chat engine, never in the log.
// - Writing: a credential or a «Lista Password» made from a folder's
//   credentials, after a preview and a click in the island; then read back with
//   the passwords resolved and compared (only right/wrong comes out). The
//   password goes to the Hub in clear: the Hub encrypts it when saving.
// - Nothing is ever deleted.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::i18n::{t, tf};
use crate::rdm::{guid, run, PRELUDE, READ_TIMEOUT};

/// Seconds a copied password stays on the clipboard.
pub const CLIP_SECONDS: u64 = 30;

/// Connects with the identity from the environment, then forgets it.
pub(crate) const CONNECT: &str = "$u = $env:EASYISLAND_DVC_URL; $k = $env:EASYISLAND_DVC_KEY; $s = $env:EASYISLAND_DVC_SECRET\n$env:EASYISLAND_DVC_KEY = $null; $env:EASYISLAND_DVC_SECRET = $null\nConnect-HubAccount -Url $u -ApplicationKey $k -ApplicationSecret $s | Out-Null\n$s = $null; $k = $null\n";

/// Where each type keeps its address (counted on a real vault, 16 Dec 2026: the
/// card showed none for a web portal or SSH): `web` a page's, `host` a computer's.
/// `Connection` has no `Host` of its own for any type seen there. Test: address_fields.
const ADDRESS: &str = r#"function Address($c) {
  $web = ''; $machine = ''
  foreach ($x in @($c.WebBrowserUrl, $c.IDrac.Url)) { if ($x) { $web = [string]$x; break } }
  foreach ($x in @($c.Host, $c.Terminal.Host, $c.FTP.Host, $c.VNC.Host, $c.VMWare.Server, $c.FileExplorer.Host)) { if ($x) { $machine = [string]$x; break } }
  if (-not $web -and -not $machine -and $c.Url) { if ([string]$c.ConnectionType -like 'RDP*') { $machine = [string]$c.Url } else { $web = [string]$c.Url } }
  [pscustomobject]@{ web = $web; machine = $machine }
}
"#;

/// Every vault but the System Vault, and every entry of each (no secrets). After ADDRESS.
const READ: &str = r#"$vaults = @(Get-HubVault | Where-Object { $_.Name -ne 'System Vault' })
$list = @(foreach ($v in $vaults) {
  $vid = [string]$v.Id
  foreach ($e in @(Get-HubEntry -VaultId $vid)) {
    $c = $e.Connection
    $kind = [string]$c.ConnectionType
    $path = [string]$c.Group
    $folder = if ($kind -eq 'Group') { ($path -split '\\' | Select-Object -SkipLast 1) -join '\' } else { $path }
    $a = Address $c; $h = if ($a.web) { $a.web } else { $a.machine }
    $u = [string]$c.Credentials.UserName
    if (-not $u) { foreach ($x in @($c.RDP.UserName, $c.Terminal.Username, $c.Web.UserName, $c.HostUserName, $c.Credentials.OTPQRCodeAccountName)) { if ($x) { $u = [string]$x; break } } }
    [pscustomobject]@{ id = [string]$c.ID; name = [string]$c.Name; kind = $kind; folder = $folder; path = $path; host = $h; user = $u; cred = [string]$c.Credentials.CredentialType; sub = [string]$c.ConnectionMasterSubType; vault = $vid; parent = [string]$c.ParentID }
  }
})
ConvertTo-Json -InputObject ([pscustomobject]@{ vaults = @($vaults | ForEach-Object { [pscustomobject]@{ id = [string]$_.Id; name = [string]$_.Name } }); entries = $list }) -Compress -Depth 4"#;

/// An entry's user, domain, password and address wherever its type keeps
/// them: a credential in `Credentials`, an RDP/SSH/web/VNC connection in its
/// own settings; a connection that uses another credential entry
/// (`CredentialConnectionID`) reads that one (asked by Edoardo on 4 Nov 2026:
/// the details showed only the description). Sets `$e`, `$c`, `$cr`, `$k`, `$linked`.
const CREDS: &str = r#"function Pick($objs, [string[]]$names) {
  foreach ($o in $objs) {
    if ($null -eq $o) { continue }
    foreach ($n in $names) { $p = $o.PSObject.Properties[$n]; if ($p -and $p.Value -is [string] -and $p.Value) { return [string]$p.Value } }
  }
  return ''
}
function Creds($c) {
  $parts = @($c.Credentials, $c.RDP, $c.Terminal, $c.Web, $c.WebBrowser, $c.VNC, $c.SSHShell, $c.FTP, $c)
  [pscustomobject]@{
    user = Pick $parts @('UserName', 'Username', 'User', 'Login')
    domain = Pick $parts @('Domain')
    password = Pick $parts @('Password', 'ClearPassword')
  }
}
$e = Get-HubEntryResolved -VaultId $env:EASYISLAND_DVC_VAULT -EntryId $env:EASYISLAND_DVC_ENTRY -ResolvePasswords -ResolveSensitives
$c = $e.Connection; $cr = $c.Credentials
$k = Creds $c; $a = Address $c
$linked = ''
$lid = [string]$c.CredentialConnectionID
if (-not $k.user -and -not $k.password -and $lid -and $lid -ne '00000000-0000-0000-0000-000000000000' -and $lid -ne [string]$c.ID) {
  try {
    $l = Get-HubEntryResolved -VaultId $env:EASYISLAND_DVC_VAULT -EntryId $lid -ResolvePasswords -ResolveSensitives -ErrorAction Stop
    $k = Creds $l.Connection; $linked = [string]$l.Connection.Name
  } catch {}
}
"#;

/// One entry's details: password and rows only as their length. `fields`: what
/// an information entry (e-mail account, note, card, licence, Wi-Fi…), an OTP or
/// a document keeps, each as {key, value, secret, length}; a secret field
/// (`secret_field`) only as its length. `otp`: a code can be asked (otp()).
const DETAILS: &str = r#"$fields = @()
if ([string]$c.ConnectionType -eq 'DataEntry' -and $c.DataEntry) {
  foreach ($p in $c.DataEntry.PSObject.Properties) {
    $v = $null; try { $v = $p.Value } catch { continue }
    if ($v -isnot [string] -or -not $v -or $p.Name -match 'ControlId$|Encrypted|^Safe|Rtf$|^SecureNote$') { continue }
    $sec = $p.Name -match 'Password|Pin$|Secret|Cvv|Key$|Number$|Code$'
    $fields += [pscustomobject]@{ key = $p.Name; value = $(if ($sec) { '' } else { $v }); secret = $sec; length = $v.Length }
  }
  $note = [string]$c.DataEntry.SecureNoteRtf
  if (-not $note) { $note = [string]$c.DataEntry.SecureNote }
  if ($note) { $fields += [pscustomobject]@{ key = 'SecureNote'; value = ''; secret = $true; length = $note.Length } }
}
foreach ($n in 'OTPQRCodeAccountName', 'OTPQRCodeApplicationName') { $v = [string]$cr.$n; if ($v) { $fields += [pscustomobject]@{ key = $n; value = $v; secret = $false; length = $v.Length } } }
if ([string]$c.ConnectionType -eq 'Document' -and $c.Document) { $v = [string]$c.Document.Filename; if ($v) { $fields += [pscustomobject]@{ key = 'Filename'; value = $v; secret = $false; length = $v.Length } } }
$otp = ([string]$cr.CredentialType -eq 'OTP') -or [bool]([string]$cr.OTPKey)
$rows = @()
if ([string]$cr.CredentialType -eq 'PasswordList') {
  $rows = @($cr.PasswordList | ForEach-Object { [pscustomobject]@{ name = [string]$_.Name; host = [string]$_.Host; user = [string]$_.User; domain = [string]$_.Domain; length = ([string]$_.Password).Length; description = [string]$_.Description } })
}
ConvertTo-Json -InputObject ([pscustomobject]@{ name = [string]$c.Name; kind = [string]$c.ConnectionType; cred = [string]$cr.CredentialType; folder = [string]$c.Group; host = $a.machine; url = $a.web; user = $k.user; domain = $k.domain; length = ([string]$k.password).Length; linked = $linked; description = [string]$c.Description; rows = $rows; sub = [string]$c.ConnectionMasterSubType; otp = $otp; fields = @($fields) }) -Compress -Depth 4"#;

/// One password (of the entry, or of row EASYISLAND_DVC_ROW of a list), for the clipboard or the eye.
const PASSWORD: &str = r#"$p = if ($env:EASYISLAND_DVC_FIELD) { $f = $env:EASYISLAND_DVC_FIELD; if ($f -eq 'SecureNote') { $x = [string]$c.DataEntry.SecureNoteRtf; if (-not $x) { $x = [string]$c.DataEntry.SecureNote }; $x } else { [string]$c.DataEntry.$f } } elseif ($env:EASYISLAND_DVC_ROW) { $r = @($cr.PasswordList)[[int]$env:EASYISLAND_DVC_ROW]; if ($r) { [string]$r.Password } else { '' } } else { [string]$k.password }
ConvertTo-Json -InputObject ([pscustomobject]@{ p = $p }) -Compress"#;

/// A new entry object in folder EASYISLAND_DVC_PARENT (as DevolutionsCloud.psm1 New-DVCEntryObject).
const NEW_ENTRY: &str = r#"function New-Entry([string]$Name, [string]$Folder, [string]$Parent, [string]$Type = 'Credential') {
  $conn = New-Object Devolutions.RemoteDesktopManager.Business.Connection
  $conn.ID = [guid]::NewGuid()
  $conn.ConnectionType = [Devolutions.RemoteDesktopManager.ConnectionType]$Type
  $conn.Name = $Name
  $conn.Group = $Folder
  $meta = New-Object Devolutions.Hub.PowerShell.Entities.Hub.PSEntryMetadata
  $meta.Name = $Name
  $meta.ConnectionType = [int][Devolutions.RemoteDesktopManager.ConnectionType]$Type
  $meta.ParentId = [guid]$Parent
  $entry = New-Object Devolutions.Hub.PowerShell.Entities.Hub.PSDecryptedEntry
  $entry.Connection = $conn
  $entry.PsMetadata = $meta
  $entry
}
function Assert-Free([string]$Vault, [string]$Folder, [string]$Name) {
  foreach ($x in @(Get-HubEntry -VaultId $Vault)) {
    $c = $x.Connection
    if ([string]$c.ConnectionType -ne 'Group' -and [string]$c.Group -eq $Folder -and [string]$c.Name -eq $Name) { throw "EASYISLAND_DUPLICATE" }
  }
}
"#;

/// A credential: user, domain, password (in clear: the Hub encrypts it), read back and compared.
const NEW_CREDENTIAL: &str = r#"$vault = $env:EASYISLAND_DVC_VAULT; $folder = $env:EASYISLAND_DVC_FOLDER; $name = $env:EASYISLAND_DVC_NAME
$pw = $env:EASYISLAND_DVC_PW; $env:EASYISLAND_DVC_PW = $null
Assert-Free $vault $folder $name
$entry = New-Entry $name $folder $env:EASYISLAND_DVC_PARENT
$cr = $entry.Connection.Credentials
$cr.UserName = $env:EASYISLAND_DVC_USER
$cr.Domain = $env:EASYISLAND_DVC_DOMAIN
if ($pw) { $cr.Password = $pw }
$entry.Connection.Description = $env:EASYISLAND_DVC_DESC
New-HubEntry -VaultId $vault -PSDecryptedEntry $entry | Out-Null
$id = [string]$entry.Connection.ID
$chk = Get-HubEntryResolved -VaultId $vault -EntryId $id -ResolvePasswords
$ok = if ($pw) { [string]$chk.Connection.Credentials.Password -ceq $pw } else { $true }
$pw = $null
ConvertTo-Json -InputObject ([pscustomobject]@{ id = $id; rows = @([pscustomobject]@{ row = $name; userOk = ([string]$chk.Connection.Credentials.UserName -ceq [string]$env:EASYISLAND_DVC_USER); passwordOk = $ok }) }) -Compress -Depth 4"#;

/// A «Lista Password» from the credentials EASYISLAND_DVC_SOURCES, checked row by row.
const NEW_LIST: &str = r#"$vault = $env:EASYISLAND_DVC_VAULT; $folder = $env:EASYISLAND_DVC_FOLDER; $name = $env:EASYISLAND_DVC_NAME
Assert-Free $vault $folder $name
$src = @(foreach ($id in ($env:EASYISLAND_DVC_SOURCES -split ',')) { if ($id) { Get-HubEntryResolved -VaultId $vault -EntryId $id -ResolvePasswords } })
$src = @($src | Where-Object { [string]$_.Connection.Credentials.CredentialType -ne 'PasswordList' } | Sort-Object { $_.Connection.Name })
if ($src.Count -eq 0) { throw "EASYISLAND_NOSOURCE" }
$items = New-Object System.Collections.Generic.List[Devolutions.RemoteDesktopManager.Business.PasswordListItem]
$prio = 0
foreach ($e in $src) {
  $c = $e.Connection; $cr = $c.Credentials
  $i = New-Object Devolutions.RemoteDesktopManager.Business.PasswordListItem
  $i.Name = $c.Name; $i.Host = $c.Host; $i.User = $cr.UserName; $i.Domain = $cr.Domain
  $i.Password = $cr.Password
  $i.Description = $c.Description
  $i.SortPriority = $prio++
  $items.Add($i)
}
$entry = New-Entry $name $folder $env:EASYISLAND_DVC_PARENT
$entry.Connection.Credentials.CredentialType = [Devolutions.RemoteDesktopManager.CredentialResolverConnectionType]::PasswordList
$entry.Connection.Credentials.PasswordList = $items.ToArray()
New-HubEntry -VaultId $vault -PSDecryptedEntry $entry | Out-Null
$newId = [string]$entry.Connection.ID
$chk = Get-HubEntryResolved -VaultId $vault -EntryId $newId -ResolvePasswords
$rows = @(foreach ($e in $src) {
  $r = @($chk.Connection.Credentials.PasswordList | Where-Object { $_.Name -eq $e.Connection.Name })[0]
  [pscustomobject]@{ row = [string]$e.Connection.Name; userOk = ([string]$r.User -ceq [string]$e.Connection.Credentials.UserName); passwordOk = ([string]$r.Password -ceq [string]$e.Connection.Credentials.Password) }
})
ConvertTo-Json -InputObject ([pscustomobject]@{ id = $newId; rows = $rows }) -Compress -Depth 4"#;

// ── Connection and the list ───────────────────────────────────────────────────

/// Address, key and secret from the Credential Manager.
/// The identity, for the ready process (dvc_live.rs).
pub(crate) fn identity_pub() -> Result<(String, String, String), String> {
    identity()
}

fn identity() -> Result<(String, String, String), String> {
    let url = crate::secrets::get("dvc-url").unwrap_or_default().trim().trim_end_matches('/').to_string();
    if !url.starts_with("https://") {
        return Err(t("Scrivi l'indirizzo di Devolutions Cloud (https://…) in Impostazioni → Remote Desktop Manager").into());
    }
    let key = crate::secrets::get("dvc-key").map(|k| k.trim().to_string()).filter(|k| !k.is_empty());
    let secret = crate::secrets::get("dvc-secret").filter(|s| !s.is_empty());
    match (key, secret) {
        (Some(k), Some(s)) => Ok((url, k, s)),
        _ => Err(t("Incolla Application Key e Application Secret in Impostazioni → Remote Desktop Manager").into()),
    }
}

/// Devolutions Cloud chosen in the settings, with its address, key and secret saved.
pub fn on() -> bool {
    let chosen = crate::brain_watch::app()
        .and_then(|app| tauri::Manager::try_state::<crate::Shared>(app).map(|s| s.settings.lock().unwrap().integration_config.dvc_on))
        .unwrap_or(false);
    chosen && identity().is_ok()
}

/// A script with the Hub connected; `env` reaches it as $env:… (ids, names, the password to write).
async fn hub(script: &str, env: &[(&str, &str)]) -> Result<String, String> {
    let (url, key, secret) = identity()?;
    let mut all: Vec<(&str, &str)> = vec![("EASYISLAND_DVC_URL", &url), ("EASYISLAND_DVC_KEY", &key), ("EASYISLAND_DVC_SECRET", &secret)];
    all.extend_from_slice(env);
    run(&format!("{PRELUDE}{CONNECT}{script}"), &all, READ_TIMEOUT).await.map_err(|e| hub_problem(&e))
}

/// A read at a click (details, a password): in the ready process
/// (dvc_live.rs), which is signed in already; if that fails, in a process of
/// its own as before. `env`: ids only (checked by `known`), set as $env:… in
/// front of the script.
async fn read(script: &str, env: &[(&str, &str)]) -> Result<String, String> {
    let quoted = |v: &str| format!("'{}'", v.replace('\'', "''"));
    let head: String = env.iter().map(|(k, v)| format!("$env:{k} = {}\n", quoted(v))).collect();
    let clear: String = env.iter().map(|(k, _)| format!("$env:{k} = $null\n")).collect();
    let at = std::time::Instant::now();
    match crate::dvc_live::run(&format!("{head}try {{\n{script}\n}} finally {{\n{clear}}}")).await {
        Ok(out) => {
            crate::log::line(format!("dvc: lettura dalla connessione pronta in {} ms", at.elapsed().as_millis()));
            Ok(out)
        }
        // The script itself failed (no such entry, no permission): its error, as before.
        Err(e) if e.starts_with("RDM: ") => Err(hub_problem(&e)),
        Err(_) => hub(script, env).await,
    }
}

/// RDM's wording of an error, for the cloud.
fn hub_problem(e: &str) -> String {
    let low = e.to_lowercase();
    if low.contains("easyisland_duplicate") {
        return t("Esiste già una voce con questo nome nella cartella: scegli un altro nome.").into();
    }
    if low.contains("easyisland_changed") {
        return t("La voce è cambiata in Devolutions: riaprila.").into();
    }
    if low.contains("easyisland_nosource") {
        return t("Nella cartella non ci sono credenziali da unire.").into();
    }
    if low.contains("401") || low.contains("unauthorized") || low.contains("invalid_client") || low.contains("application key") {
        return t("Devolutions Cloud ha rifiutato l'accesso: controlla indirizzo, Application Key e Secret, e che l'identità sia abilitata.").into();
    }
    if low.contains("403") || low.contains("forbidden") || low.contains("permission") {
        return t("L'identità non ha il permesso: in Devolutions Cloud dalle i permessi sul vault, o «Can access user vaults» per il vault personale.").into();
    }
    match e.strip_prefix("RDM: ") {
        Some(rest) => format!("Devolutions Cloud: {rest}"),
        None => e.to_string(),
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Vault {
    pub id: String,
    pub name: String,
}

/// An entry of a vault, without any secret.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Item {
    pub id: String,
    pub name: String,
    /// RDM's type: Group (a folder), Credential, RDPConfigured, SSHShell…
    #[serde(default)]
    pub kind: String,
    /// RDM's subtype (ConnectionMasterSubType): OTP, AccessCode, SecureNote,
    /// EmailAccount, ITAsset, Image, Customer… Empty for most connections.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sub: String,
    /// The folder it is in ("Easytech\\CLIENTE").
    #[serde(default)]
    pub folder: String,
    /// For a folder, its own path (folder + name).
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub user: String,
    /// The credential's kind: Default, PasswordList…
    #[serde(default)]
    pub cred: String,
    pub vault: String,
    /// RDM's ParentID: an entry under another entry (not a folder), as RDM
    /// shows ILO and Proxmox under a «Nuovo Server» information entry.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub parent: String,
    /// For an entry that holds others (made a folder by `nest`): RDM's own
    /// Group of it, where a new entry under it goes with ParentID = its id.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
}

/// Entries under another entry (ParentID, 19 Nov 2026: at a customer «Nuovo Server»
/// is an information entry with ILO, Proxmox and the terminal server under it,
/// all with Group «10 - Clienti\<cliente>»): the holder becomes a folder at
/// «folder\name», its entries go inside it. A real folder as parent changes nothing.
fn nest(entries: &mut [Item]) {
    use std::collections::HashMap;
    let idx: HashMap<(String, String), usize> = entries.iter().enumerate().map(|(i, e)| ((e.vault.clone(), e.id.to_lowercase()), i)).collect();
    let parent_of = |e: &Item| -> Option<usize> {
        if e.parent.is_empty() || e.parent.eq_ignore_ascii_case(&e.id) {
            return None;
        }
        idx.get(&(e.vault.clone(), e.parent.to_lowercase())).copied()
    };
    let holders: std::collections::HashSet<usize> = entries.iter().filter_map(|e| parent_of(e)).filter(|&p| entries.get(p).is_some_and(|h| h.kind != "Group")).collect();
    if holders.is_empty() {
        return;
    }
    let parents: Vec<Option<usize>> = entries.iter().map(|e| parent_of(e).filter(|p| holders.contains(p))).collect();
    // A holder may sit under another holder: its own path first, a few levels at most.
    let mut path_of: HashMap<usize, String> = HashMap::new();
    for _ in 0..6 {
        for &h in &holders {
            let Some(e) = entries.get(h) else { continue };
            let base = match parents.get(h).copied().flatten() {
                Some(p) => match path_of.get(&p) {
                    Some(pp) => pp.clone(),
                    None => continue,
                },
                None => e.folder.clone(),
            };
            path_of.insert(h, if base.is_empty() { e.name.clone() } else { format!("{base}\\{}", e.name) });
        }
    }
    for i in 0..entries.len() {
        let inside = parents.get(i).copied().flatten().and_then(|p| path_of.get(&p).cloned());
        let own = path_of.get(&i).cloned();
        let Some(e) = entries.get_mut(i) else { continue };
        if let Some(own) = own {
            e.group = e.folder.clone();
            e.kind = "Group".into();
            e.path = own;
        }
        if let Some(folder) = inside {
            e.folder = folder;
        }
    }
}

/// Where a new entry goes in RDM for folder `f`: (Group, ParentID).
fn write_place(f: &Item) -> (String, String) {
    (if f.group.is_empty() { f.path.clone() } else { f.group.clone() }, f.id.clone())
}

#[derive(Default, Serialize, Deserialize)]
struct Index {
    vaults: Vec<Vault>,
    entries: Vec<Item>,
    /// Seconds since 1970 of the last good read.
    at: i64,
    /// What the entries carry: below INDEX_VERSION a cache written by an
    /// older EasyIsland (before 19 Nov 2026 no ParentID: entries under an
    /// information entry stayed outside it on the laptop until «Sincronizza»).
    #[serde(default)]
    version: u32,
    #[serde(skip)]
    error: Option<String>,
}

/// 2: entries carry ParentID and are nested (nest).
/// 3: entries carry their subtype (`sub`: OTP, notes, IT assets…, 1 Dec 2026).
/// 5: the address of web portals, SSH, iDRAC, VMware, SFTP (ADDRESS, 16 Dec 2026).
const INDEX_VERSION: u32 = 5;
/// An old cache was sent to be read again (once per run).
static REREAD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

static INDEX: Mutex<Option<Index>> = Mutex::new(None);

/// The read's JSON → vaults and entries (a missing or odd id dropped).
fn parse_read(json: &str) -> Result<(Vec<Vault>, Vec<Item>), String> {
    let v: Value = serde_json::from_str(json.trim()).map_err(|_| t("Risposta di Devolutions Cloud non leggibile.").to_string())?;
    let list = |k: &str| match v.get(k) {
        Some(Value::Array(a)) => a.clone(),
        Some(o @ Value::Object(_)) => vec![o.clone()],
        _ => Vec::new(),
    };
    let vaults: Vec<Vault> = list("vaults").into_iter().filter_map(|x| serde_json::from_value::<Vault>(x).ok()).filter(|x| guid(&x.id)).collect();
    let entries = list("entries")
        .into_iter()
        .filter_map(|x| serde_json::from_value::<Item>(x).ok())
        .filter(|x| guid(&x.id) && guid(&x.vault) && !x.name.trim().is_empty())
        .collect::<Vec<Item>>();
    let mut entries = entries;
    nest(&mut entries);
    Ok((vaults, entries))
}

fn cache_path() -> std::path::PathBuf {
    crate::settings::config_dir().join("dvc-cache.bin")
}

fn save_cache(index: &Index) {
    let Ok(json) = serde_json::to_vec(index) else { return };
    match crate::secrets::dpapi(&json, true) {
        Some(sealed) => {
            if let Err(e) = crate::settings::write_atomic(&cache_path(), &sealed) {
                crate::log::line(format!("dvc: elenco non salvato ({e})"));
            }
        }
        None => crate::log::line("dvc: elenco non cifrato, non salvato"),
    }
}

fn load_cache() {
    let Ok(mut g) = INDEX.lock() else { return };
    if g.as_ref().is_some_and(|i| i.at > 0) {
        return;
    }
    let Some(cache) = std::fs::read(cache_path()).ok().and_then(|b| crate::secrets::dpapi(&b, false)).and_then(|j| serde_json::from_slice::<Index>(&j).ok()) else { return };
    if cache.version < INDEX_VERSION && !REREAD.swap(true, std::sync::atomic::Ordering::SeqCst) {
        // Shown meanwhile, read again from Devolutions once, right away.
        crate::log::line("dvc: elenco salvato di una versione precedente, lo rileggo");
        tauri::async_runtime::spawn(refresh());
    }
    *g = Some(cache);
}

/// Reads the vaults again («Sincronizza» of RDM, or after a write).
pub async fn refresh() {
    let result = hub(&format!("{ADDRESS}{READ}"), &[]).await.and_then(|out| parse_read(&out));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    load_cache();
    let Ok(mut g) = INDEX.lock() else { return };
    let index = g.get_or_insert_with(Index::default);
    match result {
        Ok((vaults, entries)) => {
            crate::log::line(format!("dvc: {} voci lette da {} vault", entries.len(), vaults.len()));
            index.error = if vaults.is_empty() {
                Some(t("Nessun vault visibile: dai i permessi sul vault all'identità, o «Can access user vaults» per il vault personale.").into())
            } else {
                None
            };
            index.vaults = vaults;
            index.entries = entries;
            index.at = now;
            index.version = INDEX_VERSION;
            save_cache(index);
        }
        Err(e) => {
            crate::log::line(format!("dvc: elenco non letto ({e})"));
            index.error = Some(e);
        }
    }
}

/// The cloud's connections, as RDM's own entries (search, open).
pub fn connections() -> Vec<crate::rdm::Entry> {
    if !on() {
        return Vec::new();
    }
    load_cache();
    let Ok(g) = INDEX.lock() else { return Vec::new() };
    g.as_ref()
        .map(|i| {
            i.entries
                .iter()
                .filter(|e| crate::rdm::is_connection(&e.kind))
                .map(|e| crate::rdm::Entry { id: e.id.clone(), name: e.name.clone(), group: e.folder.clone(), host: e.host.clone(), kind: e.kind.clone(), repository: e.vault.clone() })
                .collect()
        })
        .unwrap_or_default()
}

/// The island's search field (src/views/search.ts) and the RDM card's: every
/// entry — folders, connections, credentials, password lists — whose name,
/// folder, user or host has every word typed (asked by Edoardo on 4 Nov 2026:
/// the cloud's folders too, and all of it). Best first: name, then the rest.
pub fn search(query: &str, limit: usize) -> Vec<Item> {
    if !on() {
        return Vec::new();
    }
    let words: Vec<String> = query.to_lowercase().split_whitespace().take(6).map(String::from).collect();
    if words.is_empty() {
        return Vec::new();
    }
    load_cache();
    let Ok(g) = INDEX.lock() else { return Vec::new() };
    let Some(index) = g.as_ref() else { return Vec::new() };
    let mut found: Vec<(u32, &Item)> = index
        .entries
        .iter()
        .filter_map(|e| {
            let (name, rest) = (e.name.to_lowercase(), format!("{} {} {} {}", e.folder, e.user, e.host, type_words(e)).to_lowercase());
            let mut total = 0;
            for w in &words {
                total += if name.starts_with(w.as_str()) { 6 } else if name.contains(w.as_str()) { 4 } else if rest.contains(w.as_str()) { 2 } else { return None };
            }
            // A folder named like the words first: «rossi» → the customer's folder.
            if e.kind == "Group" {
                total += 1;
            }
            Some((total, e))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase())));
    found.into_iter().take(limit.clamp(1, 100)).map(|(_, e)| e.clone()).collect()
}

/// Words that find an entry by its type too («otp rossi», «nota», «ssh»).
fn type_words(e: &Item) -> String {
    let it = match (e.kind.as_str(), e.cred.as_str(), e.sub.as_str()) {
        (_, "OTP", _) | (_, _, "OTP") => "otp 2fa codice",
        (_, "PasswordList", _) => "lista",
        (_, "AccessCode", _) => "codice accesso",
        (_, _, "SecureNote") => "nota note",
        (_, _, "EmailAccount") => "email posta account",
        (_, _, "ITAsset") => "risorsa asset",
        ("Document", _, _) => "documento",
        ("Credential", _, _) => "credenziale",
        _ => "",
    };
    format!("{} {} {it}", e.kind, e.sub)
}

/// For the card and the settings: on, how many entries, vaults, when, the error.
pub fn summary() -> Value {
    if !on() {
        return json!({ "on": false });
    }
    load_cache();
    let g = INDEX.lock().ok();
    let i = g.as_ref().and_then(|g| g.as_ref());
    json!({
        "on": true,
        "count": i.map(|i| i.entries.iter().filter(|e| e.kind != "Group").count()).unwrap_or(0),
        "vaults": i.map(|i| i.vaults.clone()).unwrap_or_default(),
        "at": i.map(|i| i.at).unwrap_or(0),
        "error": i.and_then(|i| i.error.clone()),
    })
}

/// «Prova»: connects and lists the vaults, without touching the saved list.
pub async fn test() -> Result<Vec<Vault>, String> {
    let out = hub("ConvertTo-Json -InputObject @(Get-HubVault | ForEach-Object { [pscustomobject]@{ id = [string]$_.Id; name = [string]$_.Name } }) -Compress", &[]).await?;
    let v: Value = serde_json::from_str(out.trim()).map_err(|_| t("Risposta di Devolutions Cloud non leggibile.").to_string())?;
    let list = match v {
        Value::Array(a) => a,
        o @ Value::Object(_) => vec![o],
        _ => Vec::new(),
    };
    Ok(list.into_iter().filter_map(|x| serde_json::from_value::<Vault>(x).ok()).collect())
}

// ── Browsing the folders ──────────────────────────────────────────────────────

fn norm(path: &str) -> String {
    path.replace('/', "\\").trim_matches('\\').to_string()
}

fn same(a: &str, b: &str) -> bool {
    norm(a).eq_ignore_ascii_case(&norm(b))
}

/// The folder right under `parent` that `folder` is in (or is), if any.
fn child_of(parent: &str, folder: &str) -> Option<String> {
    let (p, f) = (norm(parent), norm(folder));
    let rest = if p.is_empty() {
        f.as_str()
    } else {
        let head = f.get(..p.len())?;
        if !head.eq_ignore_ascii_case(&p) {
            return None;
        }
        f.get(p.len()..)?.strip_prefix('\\')?
    };
    rest.split('\\').next().filter(|s| !s.is_empty()).map(str::to_string)
}

#[derive(Serialize, Debug)]
pub struct Folder {
    pub name: String,
    pub path: String,
    /// Entries in it and below (folders not counted).
    pub count: usize,
}

#[derive(Serialize)]
pub struct Browse {
    pub vault: String,
    pub path: String,
    pub vaults: Vec<Vault>,
    pub folders: Vec<Folder>,
    pub entries: Vec<Item>,
}

fn browse_in(index: &Index, vault: &str, path: &str) -> Browse {
    let path = norm(path);
    let in_vault: Vec<&Item> = index.entries.iter().filter(|e| e.vault == vault).collect();
    let mut folders: Vec<Folder> = Vec::new();
    for e in &in_vault {
        let at = if e.kind == "Group" { e.path.as_str() } else { e.folder.as_str() };
        if let Some(name) = child_of(&path, at) {
            let full = if path.is_empty() { name.clone() } else { format!("{path}\\{name}") };
            let counted = e.kind != "Group";
            match folders.iter_mut().find(|f| f.name.eq_ignore_ascii_case(&name)) {
                Some(f) => f.count += usize::from(counted),
                None => folders.push(Folder { name, path: full, count: usize::from(counted) }),
            }
        }
    }
    folders.sort_by_key(|f| f.name.to_lowercase());
    let mut entries: Vec<Item> = in_vault.into_iter().filter(|e| e.kind != "Group" && same(&e.folder, &path)).cloned().collect();
    entries.sort_by_key(|e| e.name.to_lowercase());
    Browse { vault: vault.to_string(), path, vaults: index.vaults.clone(), folders, entries }
}

/// A folder of a vault (the first vault when none is given).
pub fn browse(vault: &str, path: &str) -> Browse {
    load_cache();
    let g = INDEX.lock().ok();
    let empty = Index::default();
    let index = g.as_ref().and_then(|g| g.as_ref()).unwrap_or(&empty);
    let vault = if index.vaults.iter().any(|v| v.id == vault) { vault.to_string() } else { index.vaults.first().map(|v| v.id.clone()).unwrap_or_default() };
    browse_in(index, &vault, path)
}

/// Folders whose path has every word (for the chat and to tie a customer).
fn find_folders(index: &Index, query: &str, max: usize) -> Vec<(String, String)> {
    let words: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
    let mut out: Vec<(String, String)> = index
        .entries
        .iter()
        .filter(|e| e.kind == "Group")
        .filter(|e| { let p = e.path.to_lowercase(); !words.is_empty() && words.iter().all(|w| p.contains(w.as_str())) })
        .map(|e| (e.vault.clone(), norm(&e.path)))
        .collect();
    out.sort_by_key(|(_, p)| (p.matches('\\').count(), p.to_lowercase()));
    out.dedup();
    out.truncate(max);
    out
}

/// For the chat (agent.rs rdm_search): connections, credentials and folders of the cloud with these words.
pub fn search_text(query: &str) -> String {
    if !on() {
        return String::new();
    }
    load_cache();
    let Ok(g) = INDEX.lock() else { return String::new() };
    let Some(index) = g.as_ref() else { return String::new() };
    let words: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
    let mut lines: Vec<String> = Vec::new();
    for (vault, path) in find_folders(index, query, 5) {
        let vname = index.vaults.iter().find(|v| v.id == vault).map(|v| v.name.as_str()).unwrap_or("");
        lines.push(format!("cartella «{path}» (vault {vname})"));
    }
    for e in index.entries.iter().filter(|e| e.kind != "Group") {
        let hay = format!("{} {} {}", e.name, e.folder, e.host).to_lowercase();
        if !words.is_empty() && words.iter().all(|w| hay.contains(w.as_str())) {
            let what = if crate::rdm::is_connection(&e.kind) { format!("connessione {}", e.kind) } else if e.cred == "PasswordList" { "lista password".into() } else { "credenziale".into() };
            lines.push(format!("{what} «{}» in «{}»{}{} id {}", e.name, e.folder, if e.host.is_empty() { String::new() } else { format!(", host {}", e.host) }, if e.user.is_empty() { String::new() } else { format!(", utente {}", e.user) }, e.id));
        }
        if lines.len() >= 25 {
            break;
        }
    }
    lines.join("\n")
}

// ── An entry: details, a password to the clipboard ───────────────────────────

fn known(vault: &str, id: &str) -> Result<Item, String> {
    if !guid(vault) || !guid(id) {
        return Err(t("Voce non valida").into());
    }
    load_cache();
    let g = INDEX.lock().map_err(|_| t("Voce non valida").to_string())?;
    g.as_ref()
        .and_then(|i| i.entries.iter().find(|e| e.id == id && e.vault == vault).cloned())
        .ok_or_else(|| t("Voce non trovata: premi Sincronizza").to_string())
}

/// Name, user, domain, host, description, the password's length; a list's rows likewise.
pub async fn details(vault: &str, id: &str) -> Result<Value, String> {
    known(vault, id)?;
    let out = read(&format!("{ADDRESS}{CREDS}{DETAILS}"), &[("EASYISLAND_DVC_VAULT", vault), ("EASYISLAND_DVC_ENTRY", id)]).await?;
    serde_json::from_str(out.trim()).map_err(|_| t("Risposta di Devolutions Cloud non leggibile.").to_string())
}

/// The password of an entry (or of row `row` of a list), read right now.
async fn password_of(vault: &str, id: &str, row: Option<usize>) -> Result<(Item, String), String> {
    secret_of(vault, id, row, None).await
}

/// A field name of `fields` (DETAILS): letters and digits only, it goes into the script.
fn secret_field(f: &str) -> Option<&str> {
    (!f.is_empty() && f.len() <= 64 && f.chars().all(|c| c.is_ascii_alphanumeric())).then_some(f)
}

/// The password, or the secret field `field` of an information entry (a note,
/// an e-mail password, a card number…), read right now.
async fn secret_of(vault: &str, id: &str, row: Option<usize>, field: Option<&str>) -> Result<(Item, String), String> {
    let item = known(vault, id)?;
    let row_s = row.map(|r| r.to_string()).unwrap_or_default();
    let field = match field.filter(|f| !f.is_empty()) {
        Some(f) => secret_field(f).ok_or_else(|| t("Voce non valida").to_string())?,
        None => "",
    };
    let out = read(&format!("{ADDRESS}{CREDS}{PASSWORD}"), &[("EASYISLAND_DVC_VAULT", vault), ("EASYISLAND_DVC_ENTRY", id), ("EASYISLAND_DVC_ROW", &row_s), ("EASYISLAND_DVC_FIELD", field)]).await?;
    let secret = serde_json::from_str::<Value>(out.trim())
        .ok()
        .and_then(|v| v.get("p")?.as_str().map(str::to_string))
        .ok_or_else(|| t("Risposta di Devolutions Cloud non leggibile.").to_string())?;
    drop(out);
    if secret.is_empty() {
        return Err(if field.is_empty() {
            tf("«{name}» non ha una password salvata.", &[("name", &item.name)])
        } else {
            tf("«{name}» non ha questo dato.", &[("name", &item.name)])
        });
    }
    let secret = if field == "SecureNote" { rtf_text(&secret) } else { secret };
    Ok((item, secret))
}

/// A note saved as RTF → its text (control words and groups like the font table dropped).
fn rtf_text(s: &str) -> String {
    if !s.trim_start().starts_with("{\\rtf") {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    // Depth of each group, and from which depth on text is skipped (font table, colours…).
    let (mut depth, mut skip_from): (usize, Option<usize>) = (0, None);
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        match c {
            '{' => {
                depth += 1;
                if chars.get(i + 1) == Some(&'\\') && chars.get(i + 2) == Some(&'*') && skip_from.is_none() {
                    skip_from = Some(depth);
                }
                i += 1;
            }
            '}' => {
                if skip_from == Some(depth) {
                    skip_from = None;
                }
                depth = depth.saturating_sub(1);
                i += 1;
            }
            '\\' => {
                let next = chars.get(i + 1).copied().unwrap_or(' ');
                if next == '\\' || next == '{' || next == '}' {
                    if skip_from.is_none() {
                        out.push(next);
                    }
                    i += 2;
                } else if next == '\'' {
                    let hex: String = chars.iter().skip(i + 2).take(2).collect();
                    if let (Ok(b), None) = (u8::from_str_radix(&hex, 16), skip_from) {
                        out.push(if b < 0x80 { b as char } else { char::from_u32(b as u32).unwrap_or('?') });
                    }
                    i += 4;
                } else {
                    let mut j = i + 1;
                    let mut word = String::new();
                    while let Some(&w) = chars.get(j).filter(|w| w.is_ascii_alphabetic()) {
                        word.push(w);
                        j += 1;
                    }
                    while chars.get(j).is_some_and(|d| d.is_ascii_digit() || *d == '-') {
                        j += 1;
                    }
                    if chars.get(j) == Some(&' ') {
                        j += 1;
                    }
                    if matches!(word.as_str(), "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict") && skip_from.is_none() {
                        skip_from = Some(depth);
                    }
                    if skip_from.is_none() && matches!(word.as_str(), "par" | "line") {
                        out.push('\n');
                    }
                    if skip_from.is_none() && word == "tab" {
                        out.push('\t');
                    }
                    i = j.max(i + 1);
                }
            }
            '\r' | '\n' => i += 1,
            _ => {
                if skip_from.is_none() {
                    out.push(c);
                }
                i += 1;
            }
        }
    }
    out.trim().to_string()
}

/// An OTP entry's code right now and its seconds left (Get-HubEntryOTP: the
/// secret stays in the Hub). Shown in the card only, never to a chat engine.
const OTP: &str = r#"$x = Get-HubEntryOTP -VaultId $env:EASYISLAND_DVC_VAULT -EntryId $env:EASYISLAND_DVC_ENTRY
ConvertTo-Json -InputObject ([pscustomobject]@{ code = [string]$x['Code']; left = [int]$x['RemainingSeconds'] }) -Compress"#;

async fn otp_of(vault: &str, id: &str) -> Result<(Item, String, u64), String> {
    let item = known(vault, id)?;
    let out = read(OTP, &[("EASYISLAND_DVC_VAULT", vault), ("EASYISLAND_DVC_ENTRY", id)]).await?;
    let v: Value = serde_json::from_str(out.trim()).map_err(|_| t("Risposta di Devolutions Cloud non leggibile.").to_string())?;
    let code: String = v.get("code").and_then(Value::as_str).unwrap_or("").chars().filter(|c| !c.is_whitespace()).collect();
    if code.is_empty() {
        return Err(tf("«{name}» non ha un codice OTP.", &[("name", &item.name)]));
    }
    Ok((item, code, v.get("left").and_then(Value::as_u64).unwrap_or(30).clamp(1, 120)))
}

/// The code for the card: {code, left}.
pub async fn otp(vault: &str, id: &str) -> Result<Value, String> {
    let (item, code, left) = otp_of(vault, id).await?;
    crate::log::line(format!("dvc: codice OTP di «{}» mostrato nella scheda", item.name));
    Ok(json!({ "code": code, "left": left }))
}

/// The code on the clipboard, private, emptied when it expires (at most CLIP_SECONDS).
pub async fn copy_otp(vault: &str, id: &str) -> Result<u64, String> {
    let (item, code, left) = otp_of(vault, id).await?;
    let seq = tauri::async_runtime::spawn_blocking(move || private_clipboard(&code)).await.map_err(|e| e.to_string())??;
    let wait = left.min(CLIP_SECONDS);
    crate::log::line(format!("dvc: codice OTP di «{}» negli appunti per {wait} s", item.name));
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(wait));
        clear_if_unchanged(seq);
    });
    Ok(wait)
}

/// The eye on a password (asked by Edoardo on 4 Nov 2026): shown in the card
/// until it hides it again (or 30 s), never logged, never on the clipboard.
pub async fn reveal(vault: &str, id: &str, row: Option<usize>, field: Option<&str>) -> Result<String, String> {
    let (item, secret) = secret_of(vault, id, row, field).await?;
    crate::log::line(format!("dvc: password di «{}» mostrata nella scheda", item.name));
    Ok(secret)
}

/// The password of an entry (or of row `row` of a list) on the clipboard, private, emptied after CLIP_SECONDS.
pub async fn copy_password(vault: &str, id: &str, row: Option<usize>, field: Option<&str>) -> Result<(), String> {
    let (item, secret) = secret_of(vault, id, row, field).await?;
    copy_private(secret).await?;
    crate::log::line(format!("dvc: password di «{}» negli appunti per {CLIP_SECONDS} s", item.name));
    Ok(())
}

/// A secret on the private clipboard, emptied after CLIP_SECONDS (logins.rs too).
pub(crate) async fn copy_private(secret: String) -> Result<(), String> {
    let seq = tauri::async_runtime::spawn_blocking(move || private_clipboard(&secret)).await.map_err(|e| e.to_string())??;
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(CLIP_SECONDS));
        clear_if_unchanged(seq);
    });
    Ok(())
}

/// Text on the clipboard marked private: no Windows history, no cloud clipboard,
/// skipped by clipboard monitors (EasyIsland's Appunti too). Its sequence number.
fn private_clipboard(text: &str) -> Result<u32, String> {
    use windows::core::w;
    use windows::Win32::Foundation::{GlobalFree, HANDLE};
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, OpenClipboard, RegisterClipboardFormatW, SetClipboardData};
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::CF_UNICODETEXT;

    unsafe fn put(format: u32, bytes: &[u8]) -> Result<(), String> {
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)).map_err(|e| e.to_string())?;
        let ptr = GlobalLock(mem) as *mut u8;
        if ptr.is_null() {
            let _ = GlobalFree(Some(mem));
            return Err(t("memoria non disponibile").into());
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
        let _ = GlobalUnlock(mem);
        if SetClipboardData(format, Some(HANDLE(mem.0))).is_err() {
            let _ = GlobalFree(Some(mem));
            return Err(t("copia non riuscita").into());
        }
        Ok(())
    }

    let mut wide: Vec<u8> = text.encode_utf16().chain(std::iter::once(0)).flat_map(|u| u.to_le_bytes()).collect();
    unsafe {
        let mut opened = false;
        for _ in 0..5 {
            if OpenClipboard(None).is_ok() {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        if !opened {
            wide.fill(0);
            return Err(t("Gli appunti sono occupati da un'altra app").into());
        }
        let result = (|| {
            EmptyClipboard().map_err(|e| e.to_string())?;
            // The marks first: a monitor woken by the text already sees them.
            let zero = 0u32.to_le_bytes();
            put(RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")), &[0])?;
            put(RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory")), &zero)?;
            put(RegisterClipboardFormatW(w!("CanUploadToCloudClipboard")), &zero)?;
            put(CF_UNICODETEXT.0 as u32, &wide)
        })();
        let _ = CloseClipboard();
        wide.fill(0);
        result.map(|_| GetClipboardSequenceNumber())
    }
}

/// Empties the clipboard if nothing was copied since the password.
fn clear_if_unchanged(seq: u32) {
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, OpenClipboard};
    unsafe {
        if GetClipboardSequenceNumber() != seq {
            return;
        }
        for _ in 0..10 {
            if OpenClipboard(None).is_ok() {
                if GetClipboardSequenceNumber() == seq {
                    let _ = EmptyClipboard();
                }
                let _ = CloseClipboard();
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
}

// ── Writing: a preview, then the entry, read back and checked ────────────────

/// What a write will do (preview) or did (rows checked).
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Outcome {
    /// Lines of the preview.
    #[serde(default)]
    pub preview: Vec<String>,
    /// The new entry's id, after the write.
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub rows: Vec<RowCheck>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RowCheck {
    pub row: String,
    pub user_ok: bool,
    pub password_ok: bool,
}

/// A name for a new entry: one line, not empty, not too long.
fn clean_name(name: &str) -> Result<String, String> {
    let n: String = name.trim().chars().filter(|c| !c.is_control()).collect();
    if n.is_empty() || n.chars().count() > 120 {
        return Err(t("Scrivi un nome per la voce (al massimo 120 caratteri).").into());
    }
    Ok(n)
}

/// The folder's own entry (its id is the new entry's parent).
fn folder_entry(index: &Index, vault: &str, folder: &str) -> Option<Item> {
    index.entries.iter().find(|e| e.vault == vault && e.kind == "Group" && same(&e.path, folder)).cloned()
}

fn taken(index: &Index, vault: &str, folder: &str, name: &str) -> bool {
    index.entries.iter().any(|e| e.vault == vault && e.kind != "Group" && same(&e.folder, folder) && e.name.eq_ignore_ascii_case(name))
}

/// The credentials a list would join: in `source` (and below, with `recurse`), never a list.
fn list_sources(index: &Index, vault: &str, source: &str, recurse: bool, skip: &str) -> Vec<Item> {
    let src = norm(source);
    let mut list: Vec<Item> = index
        .entries
        .iter()
        .filter(|e| e.vault == vault && e.kind.starts_with("Credential") && e.cred != "PasswordList" && !e.name.eq_ignore_ascii_case(skip))
        .filter(|e| same(&e.folder, &src) || (recurse && child_of(&src, &e.folder).is_some()))
        .cloned()
        .collect();
    list.sort_by_key(|e| e.name.to_lowercase());
    list
}

pub struct NewCredential {
    pub vault: String,
    pub folder: String,
    pub name: String,
    pub user: String,
    pub domain: String,
    pub password: String,
    pub description: String,
}

/// A credential: `confirm` false = the preview only.
pub async fn new_credential(c: NewCredential, confirm: bool) -> Result<Outcome, String> {
    let name = clean_name(&c.name)?;
    let (parent, folder, group) = {
        load_cache();
        let g = INDEX.lock().map_err(|e| e.to_string())?;
        let index = g.as_ref().ok_or_else(|| t("Premi Sincronizza prima di scrivere").to_string())?;
        let f = folder_entry(index, &c.vault, &c.folder).ok_or_else(|| t("Cartella non trovata: premi Sincronizza").to_string())?;
        if taken(index, &c.vault, &f.path, &name) {
            return Err(t("Esiste già una voce con questo nome nella cartella: scegli un altro nome.").into());
        }
        let (group, parent) = write_place(&f);
        (parent, f.path, group)
    };
    if !confirm {
        let mut preview = vec![tf("Nuova credenziale «{name}» in «{folder}»", &[("name", &name), ("folder", &folder)])];
        preview.push(tf("Utente: {u}", &[("u", &if c.domain.trim().is_empty() { c.user.trim().to_string() } else { format!("{}\\{}", c.domain.trim(), c.user.trim()) })]));
        preview.push(if c.password.is_empty() { t("Senza password").to_string() } else { tf("Password: {n} caratteri", &[("n", &c.password.chars().count())]) });
        if !c.description.trim().is_empty() {
            preview.push(tf("Descrizione: {d}", &[("d", &c.description.trim())]));
        }
        return Ok(Outcome { preview, ..Default::default() });
    }
    let out = hub(
        &format!("{NEW_ENTRY}{NEW_CREDENTIAL}"),
        &[
            ("EASYISLAND_DVC_VAULT", &c.vault),
            ("EASYISLAND_DVC_FOLDER", &group),
            ("EASYISLAND_DVC_PARENT", &parent),
            ("EASYISLAND_DVC_NAME", &name),
            ("EASYISLAND_DVC_USER", c.user.trim()),
            ("EASYISLAND_DVC_DOMAIN", c.domain.trim()),
            ("EASYISLAND_DVC_PW", &c.password),
            ("EASYISLAND_DVC_DESC", c.description.trim()),
        ],
    )
    .await?;
    let outcome: Outcome = serde_json::from_str(out.trim()).map_err(|_| t("Risposta di Devolutions Cloud non leggibile.").to_string())?;
    crate::log::line(format!("dvc: creata la credenziale «{name}» in «{folder}»"));
    refresh().await;
    Ok(outcome)
}

/// Where a list's rows come from: a folder's credentials (and below), or given ones.
pub enum Sources {
    Folder { path: String, recurse: bool },
    Ids(Vec<String>),
}

/// The credentials with these ids (never a list), in the vault.
fn sources_by_id(index: &Index, vault: &str, ids: &[String]) -> Vec<Item> {
    let mut list: Vec<Item> = index
        .entries
        .iter()
        .filter(|e| e.vault == vault && e.kind.starts_with("Credential") && e.cred != "PasswordList" && ids.iter().any(|i| i.trim_matches(['{', '}']).eq_ignore_ascii_case(&e.id)))
        .cloned()
        .collect();
    list.sort_by_key(|e| e.name.to_lowercase());
    list
}

/// A «Lista Password» in `folder` from `from`: `confirm` false = the preview only.
pub async fn new_password_list(vault: &str, folder: &str, name: &str, from: Sources, confirm: bool) -> Result<Outcome, String> {
    let name = clean_name(name)?;
    let (parent, folder, group, sources) = {
        load_cache();
        let g = INDEX.lock().map_err(|e| e.to_string())?;
        let index = g.as_ref().ok_or_else(|| t("Premi Sincronizza prima di scrivere").to_string())?;
        let f = folder_entry(index, vault, folder).ok_or_else(|| t("Cartella non trovata: premi Sincronizza").to_string())?;
        if taken(index, vault, &f.path, &name) {
            return Err(t("Esiste già una voce con questo nome nella cartella: scegli un altro nome.").into());
        }
        let sources = match &from {
            Sources::Folder { path, recurse } => list_sources(index, vault, path, *recurse, &name),
            Sources::Ids(ids) => sources_by_id(index, vault, ids),
        };
        if sources.is_empty() {
            return Err(t("Nella cartella non ci sono credenziali da unire.").into());
        }
        let (group, parent) = write_place(&f);
        (parent, f.path, group, sources)
    };
    if !confirm {
        let mut preview = vec![tf("Nuova «{name}» in «{folder}» con {n} righe:", &[("name", &name), ("folder", &folder), ("n", &sources.len())])];
        preview.extend(sources.iter().map(|s| if s.user.is_empty() { format!("• {}", s.name) } else { format!("• {} — {}", s.name, s.user) }));
        preview.push(t("Le credenziali di partenza restano dove sono.").into());
        return Ok(Outcome { preview, ..Default::default() });
    }
    let ids = sources.iter().map(|s| s.id.as_str()).collect::<Vec<_>>().join(",");
    let out = hub(
        &format!("{NEW_ENTRY}{NEW_LIST}"),
        &[("EASYISLAND_DVC_VAULT", vault), ("EASYISLAND_DVC_FOLDER", &group), ("EASYISLAND_DVC_PARENT", &parent), ("EASYISLAND_DVC_NAME", &name), ("EASYISLAND_DVC_SOURCES", &ids)],
    )
    .await?;
    let outcome: Outcome = serde_json::from_str(out.trim()).map_err(|_| t("Risposta di Devolutions Cloud non leggibile.").to_string())?;
    crate::log::line(format!("dvc: creata «{name}» in «{folder}» ({} righe)", outcome.rows.len()));
    refresh().await;
    Ok(outcome)
}

// ── Any other type: OTP, access code, note, e-mail, Wi-Fi, IT asset, RDP, SSH, web ──

/// Every other type, built like the entries already in the vault (fields read
/// with `shape_of_entries`), then read back: the secret compared, an OTP's code
/// asked once. Sets `ok_main` (address, account…) and `ok_secret`.
const NEW_ANY: &str = r#"$vault = $env:EASYISLAND_DVC_VAULT; $folder = $env:EASYISLAND_DVC_FOLDER; $name = $env:EASYISLAND_DVC_NAME; $kind = $env:EASYISLAND_DVC_KIND
$sec = $env:EASYISLAND_DVC_PW; $env:EASYISLAND_DVC_PW = $null
$f = @{}; foreach ($n in 'HOST','PORT','USER','DOMAIN','EMAIL','SERVER','ACCOUNT','SERVICE','NETWORK','LINKED','OTPSIZE','OTPALG','OTPSTEP') { $f[$n] = [string](Get-Item "env:EASYISLAND_DVC_$n" -ErrorAction SilentlyContinue).Value }
Assert-Free $vault $folder $name
$type = switch ($kind) { 'otp' { 'Credential' } 'code' { 'Credential' } 'rdp' { 'RDPConfigured' } 'ssh' { 'SSHShell' } 'web' { 'WebBrowser' } default { 'DataEntry' } }
$entry = New-Entry $name $folder $env:EASYISLAND_DVC_PARENT $type
$c = $entry.Connection
$c.Description = $env:EASYISLAND_DVC_DESC
function Info([string]$t) { $i = New-Object Devolutions.RemoteDesktopManager.Business.DataEntryConnectionTypeInfo; $i.DataEntryConnectionType = $t; $c.DataEntry.ConnectionTypeInfos = @($i) }
switch ($kind) {
  'otp' { $cr = $c.Credentials; $cr.CredentialType = 'OTP'; $cr.OTPKey = $sec; $cr.OTPQRCodeAccountName = $f.ACCOUNT; $cr.OTPQRCodeApplicationName = $f.SERVICE; $cr.OTPCodeSize = $f.OTPSIZE; $cr.OTPHashAlgorithm = $f.OTPALG; $cr.OTPTimeStep = [int]$f.OTPSTEP }
  'code' { $c.Credentials.CredentialType = 'AccessCode'; $c.Credentials.Password = $sec }
  'note' { Info 'SecureNote'; $c.DataEntry.SecureNoteType = 'Text'; $c.DataEntry.SecureNoteRtf = $sec }
  'email' { Info 'EmailAccount'; $c.DataEntry.Email = $f.EMAIL; $c.DataEntry.EmailIMAPHostName = $f.SERVER; $c.DataEntry.EmailIMAPUserName = $f.USER; if ($sec) { $c.DataEntry.EmailIMAPPassword = $sec } }
  'wifi' { Info 'Wifi'; $c.DataEntry.WifiNetworkName = $f.NETWORK; if ($sec) { $c.DataEntry.WifiWirelessNetworkPassword = $sec } }
  'asset' { Info 'ITAsset' }
  'rdp' { $c.Url = $f.HOST; $c.RDP.UserName = $f.USER; $c.RDP.Domain = $f.DOMAIN; if ($sec) { $c.RDP.Password = $sec } }
  'ssh' { $c.Terminal.Host = $f.HOST; if ($f.PORT) { $c.Terminal.HostPort = [int]$f.PORT }; $c.Terminal.Username = $f.USER; if ($sec) { $c.Terminal.Password = $sec } }
  'web' { $c.WebBrowserUrl = $f.HOST; $c.Web.UserName = $f.USER; if ($sec) { $c.Web.Password = $sec } }
}
if ($f.LINKED -and $kind -in 'rdp','ssh','web') { $c.CredentialConnectionID = $f.LINKED }
New-HubEntry -VaultId $vault -PSDecryptedEntry $entry | Out-Null
$id = [string]$c.ID
$k = (Get-HubEntryResolved -VaultId $vault -EntryId $id -ResolvePasswords -ResolveSensitives).Connection
$main = switch ($kind) {
  'otp' { [string]$k.Credentials.OTPQRCodeAccountName -ceq $f.ACCOUNT }
  'email' { [string]$k.DataEntry.Email -ceq $f.EMAIL -and [string]$k.DataEntry.EmailIMAPUserName -ceq $f.USER }
  'wifi' { [string]$k.DataEntry.WifiNetworkName -ceq $f.NETWORK }
  'rdp' { [string]$k.Url -ceq $f.HOST -and [string]$k.RDP.UserName -ceq $f.USER }
  'ssh' { [string]$k.Terminal.Host -ceq $f.HOST -and [string]$k.Terminal.Username -ceq $f.USER }
  'web' { [string]$k.WebBrowserUrl -ceq $f.HOST -and [string]$k.Web.UserName -ceq $f.USER }
  default { $true }
}
if ($f.LINKED -and $kind -in 'rdp','ssh','web') { $main = $main -and ([string]$k.CredentialConnectionID -eq $f.LINKED) }
$got = switch ($kind) {
  'code' { [string]$k.Credentials.Password }
  'note' { [string]$k.DataEntry.SecureNoteRtf }
  'email' { [string]$k.DataEntry.EmailIMAPPassword }
  'wifi' { [string]$k.DataEntry.WifiWirelessNetworkPassword }
  'rdp' { [string]$k.RDP.Password }
  'ssh' { [string]$k.Terminal.Password }
  'web' { [string]$k.Web.Password }
  default { '' }
}
$okSec = if ($kind -eq 'otp') {
  try { $o = Get-HubEntryOTP -VaultId $vault -EntryId $id -ErrorAction Stop; ([string]$o['Code']) -match '^\d{6,8}$' } catch { $false }
} elseif ($sec) { ($got -replace "`r`n", "`n") -ceq ($sec -replace "`r`n", "`n") } else { $true }
$sec = $null; $got = $null
ConvertTo-Json -InputObject ([pscustomobject]@{ id = $id; rows = @([pscustomobject]@{ row = $name; userOk = [bool]$main; passwordOk = [bool]$okSec }) }) -Compress -Depth 4"#;

// ── Changing an entry that is already there ───────────────────────────────────

/// What kind of entry the form edits: the `KINDS`, «cred» (user and password),
/// «other» (only name and description: lists, documents, other connections).
const KIND_OF: &str = r#"function Kind-Of($c) {
  switch ([string]$c.ConnectionType) {
    'Credential' { switch ([string]$c.Credentials.CredentialType) { 'Default' { 'cred' } 'OTP' { 'otp' } 'AccessCode' { 'code' } default { 'other' } } }
    'DataEntry' { switch ([string]$c.ConnectionMasterSubType) { 'SecureNote' { 'note' } 'EmailAccount' { 'email' } 'Wifi' { 'wifi' } 'ITAsset' { 'asset' } default { 'other' } } }
    'RDPConfigured' { 'rdp' }
    'SSHShell' { 'ssh' }
    'WebBrowser' { 'web' }
    default { 'other' }
  }
}
"#;

/// The values the form shows, never a secret.
const EDIT_READ: &str = r#"$e = Get-HubEntry -VaultId $env:EASYISLAND_DVC_VAULT -EntryId $env:EASYISLAND_DVC_ENTRY
$c = $e.Connection; $cr = $c.Credentials; $d = $c.DataEntry
$kind = Kind-Of $c
$f = @{}
switch ($kind) {
  'cred' { $f.user = [string]$cr.UserName; $f.domain = [string]$cr.Domain }
  'otp' { $f.account = [string]$cr.OTPQRCodeAccountName; $f.service = [string]$cr.OTPQRCodeApplicationName }
  'email' { $f.email = [string]$d.Email; $f.server = [string]$d.EmailIMAPHostName; $f.user = [string]$d.EmailIMAPUserName }
  'wifi' { $f.network = [string]$d.WifiNetworkName }
  'rdp' { $f.host = [string]$c.Url; $f.user = [string]$c.RDP.UserName; $f.domain = [string]$c.RDP.Domain }
  'ssh' { $f.host = [string]$c.Terminal.Host; $f.port = if ($c.Terminal.HostPort) { [string]$c.Terminal.HostPort } else { '' }; $f.user = [string]$c.Terminal.Username }
  'web' { $f.host = [string]$c.WebBrowserUrl; $f.user = [string]$c.Web.UserName }
}
if ($kind -in 'rdp','ssh','web') { $f.linked = [string]$c.CredentialConnectionID }
ConvertTo-Json -InputObject ([pscustomobject]@{ kind = $kind; name = [string]$c.Name; description = [string]$c.Description; fields = [pscustomobject]$f }) -Compress -Depth 4"#;

/// The entry as it is, changed where asked, written back with Set-HubEntry and read
/// again. A secret left empty stays as it was: put back from the entry read before
/// the change (inside the script, never through the app) and compared after it.
const EDIT: &str = r#"$vault = $env:EASYISLAND_DVC_VAULT; $id = $env:EASYISLAND_DVC_ENTRY; $kind = $env:EASYISLAND_DVC_KIND; $name = $env:EASYISLAND_DVC_NAME
$sec = $env:EASYISLAND_DVC_PW; $env:EASYISLAND_DVC_PW = $null
$f = @{}; foreach ($n in 'HOST','PORT','USER','DOMAIN','EMAIL','SERVER','ACCOUNT','SERVICE','NETWORK','LINKED','OTPSIZE','OTPALG','OTPSTEP') { $f[$n] = [string](Get-Item "env:EASYISLAND_DVC_$n" -ErrorAction SilentlyContinue).Value }
$entry = Get-HubEntry -VaultId $vault -EntryId $id
$c = $entry.Connection
if ((Kind-Of $c) -ne $kind) { throw "EASYISLAND_CHANGED" }
$own = -not ($kind -in 'rdp','ssh','web' -and [string]$c.CredentialConnectionID)
$was = (Get-HubEntryResolved -VaultId $vault -EntryId $id -ResolvePasswords -ResolveSensitives).Connection
function Secret-Of($k) {
  switch ($kind) {
    'cred' { [string]$k.Credentials.Password }
    'otp' { [string]$k.Credentials.OTPKey }
    'code' { [string]$k.Credentials.Password }
    'note' { [string]$k.DataEntry.SecureNoteRtf }
    'email' { [string]$k.DataEntry.EmailIMAPPassword }
    'wifi' { [string]$k.DataEntry.WifiWirelessNetworkPassword }
    'rdp' { [string]$k.RDP.Password }
    'ssh' { [string]$k.Terminal.Password }
    'web' { [string]$k.Web.Password }
    default { '' }
  }
}
function Secret-Set($v) {
  switch ($kind) {
    'cred' { $c.Credentials.Password = $v }
    'otp' { $c.Credentials.OTPKey = $v }
    'code' { $c.Credentials.Password = $v }
    'note' { $c.DataEntry.SecureNoteRtf = $v }
    'email' { $c.DataEntry.EmailIMAPPassword = $v }
    'wifi' { $c.DataEntry.WifiWirelessNetworkPassword = $v }
    'rdp' { $c.RDP.Password = $v }
    'ssh' { $c.Terminal.Password = $v }
    'web' { $c.Web.Password = $v }
  }
}
$keep = if ($own) { Secret-Of $was } else { '' }
$c.Name = $name
if ($entry.PsMetadata) { $entry.PsMetadata.Name = $name }
$c.Description = $env:EASYISLAND_DVC_DESC
$cr = $c.Credentials; $d = $c.DataEntry
switch ($kind) {
  'cred' { $cr.UserName = $f.USER; $cr.Domain = $f.DOMAIN }
  'otp' { $cr.OTPQRCodeAccountName = $f.ACCOUNT; $cr.OTPQRCodeApplicationName = $f.SERVICE; if ($sec) { $cr.OTPCodeSize = $f.OTPSIZE; $cr.OTPHashAlgorithm = $f.OTPALG; $cr.OTPTimeStep = [int]$f.OTPSTEP } }
  'email' { $d.Email = $f.EMAIL; $d.EmailIMAPHostName = $f.SERVER; $d.EmailIMAPUserName = $f.USER }
  'wifi' { $d.WifiNetworkName = $f.NETWORK }
  'rdp' { $c.Url = $f.HOST; if (-not $f.LINKED) { $c.RDP.UserName = $f.USER; $c.RDP.Domain = $f.DOMAIN } }
  'ssh' { $c.Terminal.Host = $f.HOST; if ($f.PORT) { $c.Terminal.HostPort = [int]$f.PORT }; if (-not $f.LINKED) { $c.Terminal.Username = $f.USER } }
  'web' { $c.WebBrowserUrl = $f.HOST; if (-not $f.LINKED) { $c.Web.UserName = $f.USER } }
}
if ($kind -in 'rdp','ssh','web') { $c.CredentialConnectionID = $f.LINKED }
if ($sec) { Secret-Set $sec } elseif ($keep) { Secret-Set $keep }
Set-HubEntry -VaultId $vault -EntryId $id -PSDecryptedEntry $entry | Out-Null
$k = (Get-HubEntryResolved -VaultId $vault -EntryId $id -ResolvePasswords -ResolveSensitives).Connection
$main = switch ($kind) {
  'cred' { [string]$k.Credentials.UserName -ceq $f.USER }
  'otp' { [string]$k.Credentials.OTPQRCodeAccountName -ceq $f.ACCOUNT }
  'email' { [string]$k.DataEntry.Email -ceq $f.EMAIL -and [string]$k.DataEntry.EmailIMAPUserName -ceq $f.USER }
  'wifi' { [string]$k.DataEntry.WifiNetworkName -ceq $f.NETWORK }
  'rdp' { [string]$k.Url -ceq $f.HOST }
  'ssh' { [string]$k.Terminal.Host -ceq $f.HOST }
  'web' { [string]$k.WebBrowserUrl -ceq $f.HOST }
  default { $true }
}
$main = $main -and ([string]$k.Name -ceq $name) -and ([string]$k.Description -ceq [string]$env:EASYISLAND_DVC_DESC)
if ($kind -in 'rdp','ssh','web') { $main = $main -and ([string]$k.CredentialConnectionID -eq $f.LINKED) }
$okSec = if ($kind -eq 'otp' -and $sec) {
  try { $o = Get-HubEntryOTP -VaultId $vault -EntryId $id -ErrorAction Stop; ([string]$o['Code']) -match '^\d{6,8}$' } catch { $false }
} elseif ($sec) { ((Secret-Of $k) -replace "`r`n", "`n") -ceq ($sec -replace "`r`n", "`n") }
elseif ($keep) { (Secret-Of $k) -ceq $keep } else { $true }
$sec = $null; $keep = $null; $was = $null
ConvertTo-Json -InputObject ([pscustomobject]@{ id = $id; rows = @([pscustomobject]@{ row = $name; userOk = [bool]$main; passwordOk = [bool]$okSec }) }) -Compress -Depth 4"#;

/// The form's starting values for an entry (EDIT_READ): never a secret.
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct EditValues {
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub fields: std::collections::HashMap<String, String>,
}

pub async fn edit_values(vault: &str, id: &str) -> Result<EditValues, String> {
    let item = known(vault, id)?;
    if item.kind == "Group" {
        return Err(t("Le cartelle si rinominano in RDM.").into());
    }
    let out = read(&format!("{KIND_OF}{EDIT_READ}"), &[("EASYISLAND_DVC_VAULT", vault), ("EASYISLAND_DVC_ENTRY", id)]).await?;
    let mut v: EditValues = serde_json::from_str(out.trim()).map_err(|_| t("Risposta di Devolutions Cloud non leggibile.").to_string())?;
    v.fields.retain(|_, x| !x.is_empty());
    Ok(v)
}

/// A change to an entry: the same fields as `NewEntry`; `secret` empty = unchanged.
#[derive(Default)]
pub struct EditEntry {
    pub vault: String,
    pub id: String,
    pub kind: String,
    pub name: String,
    pub fields: std::collections::HashMap<String, String>,
    pub secret: String,
    pub description: String,
}

/// One line of the preview: what a field was and what it becomes; None when the same.
fn change_line(label: &str, old: &str, new: &str) -> Option<String> {
    let (old, new) = (old.trim(), new.trim());
    (old != new).then(|| match (old.is_empty(), new.is_empty()) {
        (true, _) => format!("{label}: {new}"),
        (false, true) => tf("{l}: tolto «{o}»", &[("l", &label), ("o", &old)]),
        _ => format!("{label}: {old} → {new}"),
    })
}

/// Preview (what changes, against the vault as it is now), or the change written,
/// read back and checked. Never deletes, never moves.
pub async fn edit_entry(mut e: EditEntry, confirm: bool) -> Result<Outcome, String> {
    let item = known(&e.vault, &e.id)?;
    let kind = e.kind.trim().to_ascii_lowercase();
    if !(KINDS.contains(&kind.as_str()) || kind == "cred" || kind == "other") || item.kind == "Group" {
        return Err(t("Questa voce non si può modificare da qui: aprila in RDM.").into());
    }
    let name = clean_name(&e.name)?;
    let mut f: std::collections::HashMap<String, String> = ["host", "port", "user", "domain", "email", "server", "account", "service", "network", "linked"].iter().map(|k| (k.to_string(), one_line(&e.fields, k))).collect();
    let mut otp = None;
    match kind.as_str() {
        "otp" if !e.secret.trim().is_empty() => otp = Some(otp_seed(&e.secret)?),
        "wifi" if f["network"].is_empty() => return Err(t("Scrivi il nome della rete Wi-Fi.").into()),
        "email" if f["email"].is_empty() && f["user"].is_empty() => return Err(t("Scrivi l'indirizzo email o l'utente.").into()),
        "rdp" | "ssh" if f["host"].is_empty() => return Err(t("Scrivi l'indirizzo del computer (nome o IP).").into()),
        "web" => {
            let u = f["host"].clone();
            if u.is_empty() {
                return Err(t("Scrivi l'indirizzo del sito.").into());
            }
            if !u.contains("://") {
                f.insert("host".into(), format!("https://{u}"));
            }
        }
        _ => {}
    }
    if kind == "ssh" && !f["port"].is_empty() && !f["port"].parse::<u16>().is_ok_and(|p| p > 0) {
        return Err(t("La porta è un numero da 1 a 65535.").into());
    }
    if kind == "note" && e.secret.chars().count() > 20_000 {
        return Err(t("La nota è troppo lunga (al massimo 20.000 caratteri).").into());
    }
    let linked_name = {
        load_cache();
        let g = INDEX.lock().map_err(|e| e.to_string())?;
        let index = g.as_ref().ok_or_else(|| t("Premi Sincronizza prima di scrivere").to_string())?;
        if !name.eq_ignore_ascii_case(&item.name) && taken(index, &e.vault, &item.folder, &name) {
            return Err(t("Esiste già una voce con questo nome nella cartella: scegli un altro nome.").into());
        }
        let linked = f["linked"].trim_matches(['{', '}']).to_string();
        if linked.is_empty() || !["rdp", "ssh", "web"].contains(&kind.as_str()) {
            f.insert("linked".into(), String::new());
            String::new()
        } else {
            let c = index
                .entries
                .iter()
                .find(|x| x.vault == e.vault && x.id.eq_ignore_ascii_case(&linked) && x.kind.starts_with("Credential") && x.cred != "OTP")
                .ok_or_else(|| t("La credenziale da usare non è in questo vault: scegline un'altra o premi Sincronizza.").to_string())?;
            f.insert("linked".into(), c.id.clone());
            c.name.clone()
        }
    };
    let secret = match &otp {
        Some(s) => s.key.clone(),
        None if kind == "note" => e.secret.replace("\r\n", "\n").replace('\n', "\r\n"),
        None if kind == "asset" || kind == "other" => String::new(),
        None => e.secret.clone(),
    };
    if !confirm {
        let now = edit_values(&e.vault, &e.id).await?;
        if now.kind != kind {
            return Err(t("La voce è cambiata in Devolutions: riaprila.").into());
        }
        let old = |k: &str| now.fields.get(k).cloned().unwrap_or_default();
        let mut p = vec![tf("Modifica di «{name}» ({type}) in «{folder}»", &[("name", &item.name), ("type", &kind_words(&kind)), ("folder", &item.folder)])];
        p.extend(change_line(&t("Nome"), &now.name, &name));
        match kind.as_str() {
            "rdp" | "ssh" => p.extend(change_line(&t("Computer"), &old("host"), &f["host"])),
            "web" => p.extend(change_line(&t("Indirizzo"), &old("host"), &f["host"])),
            _ => {}
        }
        for (k, label) in [("port", t("Porta")), ("account", t("Account")), ("service", t("Servizio")), ("email", t("Email")), ("server", t("Server")), ("network", t("Rete"))] {
            p.extend(change_line(&label, &old(k), &f[k]));
        }
        if f["linked"].is_empty() {
            p.extend(change_line(&t("Utente"), &old("user"), &f["user"]));
            p.extend(change_line(&t("Dominio"), &old("domain"), &f["domain"]));
        }
        if !old("linked").trim_matches(['{', '}']).eq_ignore_ascii_case(&f["linked"]) {
            p.push(if linked_name.is_empty() { t("Credenziali: utente e password propri").to_string() } else { tf("Usa la credenziale: {n}", &[("n", &linked_name)]) });
        }
        p.extend(change_line(&t("Descrizione"), &now.description, &e.description));
        if let Some(s) = &otp {
            p.push(tf("Nuova chiave OTP: codice di {d} cifre ogni {s} secondi ({a})", &[("d", &s.digits), ("s", &s.period), ("a", &s.algorithm)]));
        } else if !secret.is_empty() {
            p.push(match kind.as_str() {
                "note" => tf("Nuovo testo: {n} caratteri", &[("n", &secret.chars().count())]),
                "code" => tf("Nuovo codice: {n} caratteri", &[("n", &secret.chars().count())]),
                _ => tf("Nuova password: {n} caratteri", &[("n", &secret.chars().count())]),
            });
        }
        if p.len() == 1 {
            return Err(t("Non hai cambiato niente.").into());
        }
        return Ok(Outcome { preview: p, ..Default::default() });
    }
    let (size, alg, step) = match &otp {
        Some(s) => (if s.digits == 8 { "Eight" } else { "Six" }.to_string(), s.algorithm.clone(), s.period.to_string()),
        None => ("Six".into(), "SHA1".into(), "30".into()),
    };
    let up = |k: &str| f.get(k).cloned().unwrap_or_default();
    let env: Vec<(String, String)> = vec![
        ("EASYISLAND_DVC_VAULT".into(), e.vault.clone()),
        ("EASYISLAND_DVC_ENTRY".into(), e.id.clone()),
        ("EASYISLAND_DVC_NAME".into(), name.clone()),
        ("EASYISLAND_DVC_KIND".into(), kind.clone()),
        ("EASYISLAND_DVC_DESC".into(), e.description.trim().to_string()),
        ("EASYISLAND_DVC_HOST".into(), up("host")),
        ("EASYISLAND_DVC_PORT".into(), up("port")),
        ("EASYISLAND_DVC_USER".into(), up("user")),
        ("EASYISLAND_DVC_DOMAIN".into(), up("domain")),
        ("EASYISLAND_DVC_EMAIL".into(), up("email")),
        ("EASYISLAND_DVC_SERVER".into(), up("server")),
        ("EASYISLAND_DVC_ACCOUNT".into(), up("account")),
        ("EASYISLAND_DVC_SERVICE".into(), up("service")),
        ("EASYISLAND_DVC_NETWORK".into(), up("network")),
        ("EASYISLAND_DVC_LINKED".into(), up("linked")),
        ("EASYISLAND_DVC_OTPSIZE".into(), size),
        ("EASYISLAND_DVC_OTPALG".into(), alg),
        ("EASYISLAND_DVC_OTPSTEP".into(), step),
        ("EASYISLAND_DVC_PW".into(), secret),
    ];
    e.secret.clear();
    let pairs: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let out = hub(&format!("{KIND_OF}{EDIT}"), &pairs).await;
    drop(pairs);
    drop(env);
    let outcome: Outcome = serde_json::from_str(out?.trim()).map_err(|_| t("Risposta di Devolutions Cloud non leggibile.").to_string())?;
    crate::log::line(format!("dvc: modificata la voce «{name}» ({kind}) in «{}»", item.folder));
    refresh().await;
    Ok(outcome)
}

/// Before a deletion, from the vault as it is now: what the entry is, the
/// entries under it and the ones that sign in with it.
const DELETE_CHECK: &str = r#"$vault = $env:EASYISLAND_DVC_VAULT; $id = $env:EASYISLAND_DVC_ENTRY
$all = @(Get-HubEntry -VaultId $vault | ForEach-Object { $_.Connection })
$c = $all | Where-Object { [string]$_.ID -eq $id } | Select-Object -First 1
if (-not $c) { throw "EASYISLAND_CHANGED" }
$under = @($all | Where-Object { [string]$_.ParentID -eq $id -and [string]$_.ID -ne $id } | ForEach-Object { [string]$_.Name })
$used = @($all | Where-Object { [string]$_.CredentialConnectionID -eq $id -and [string]$_.ID -ne $id } | ForEach-Object { [string]$_.Name })
$now = [pscustomobject]@{ name = [string]$c.Name; kind = [string]$c.ConnectionType; folder = [string]$c.Group; under = $under; used = $used }
"#;

/// Deletes it and looks at the vault again: gone or not. `EASYISLAND_DVC_NAME`:
/// the name shown in the preview; another name now, or entries under it, and nothing is deleted.
const DELETE: &str = r#"if ($now.name -cne $env:EASYISLAND_DVC_NAME -or $now.kind -eq 'Group' -or $under.Count) { throw "EASYISLAND_CHANGED" }
Remove-HubEntry -VaultId $vault -EntryId $id -ErrorAction Stop | Out-Null
$left = @(Get-HubEntry -VaultId $vault | Where-Object { [string]$_.Connection.ID -eq $id }).Count
ConvertTo-Json -InputObject ([pscustomobject]@{ gone = ($left -eq 0) }) -Compress"#;

#[derive(Deserialize, Debug, Default)]
struct DeleteCheck {
    name: String,
    kind: String,
    #[serde(default)]
    folder: String,
    #[serde(default)]
    under: Vec<String>,
    #[serde(default)]
    used: Vec<String>,
}

/// The preview of a deletion, or why it cannot be done.
fn delete_lines(c: &DeleteCheck) -> Result<Vec<String>, String> {
    let some = |l: &[String]| {
        let mut s = l.iter().take(6).cloned().collect::<Vec<_>>().join(", ");
        if l.len() > 6 {
            s.push('…');
        }
        s
    };
    if c.kind == "Group" {
        return Err(t("Le cartelle si eliminano in RDM.").into());
    }
    if !c.under.is_empty() {
        return Err(tf("Non la elimino: contiene altre voci ({list}). Spostale o eliminale prima.", &[("list", &some(&c.under))]));
    }
    let mut p = vec![tf("Elimino «{n}» da «{f}»", &[("n", &c.name), ("f", &c.folder)])];
    if !c.used.is_empty() {
        p.push(tf("Attenzione: la usano per accedere {n} voci, che resteranno senza credenziale: {list}", &[("n", &c.used.len()), ("list", &some(&c.used))]));
    }
    p.push(t("Sparisce per chiunque usi questo vault e da EasyIsland non si può annullare.").into());
    Ok(p)
}

/// «Elimina» in an entry's details (asked by Edoardo on 16 Dec 2026): only from
/// the card, with a preview and a second click; never a tool of the chat. One
/// entry at a time, never a folder nor an entry that holds others. `name`: the
/// one shown in the preview.
pub async fn delete_entry(vault: &str, id: &str, name: &str, confirm: bool) -> Result<Outcome, String> {
    let item = known(vault, id)?;
    if !confirm {
        let script = format!("{DELETE_CHECK}ConvertTo-Json -InputObject $now -Compress -Depth 3");
        let out = read(&script, &[("EASYISLAND_DVC_VAULT", vault), ("EASYISLAND_DVC_ENTRY", id)]).await?;
        let check: DeleteCheck = serde_json::from_str(out.trim()).map_err(|_| t("Risposta di Devolutions Cloud non leggibile.").to_string())?;
        return Ok(Outcome { preview: delete_lines(&check)?, id: check.name, ..Default::default() });
    }
    let out = hub(&format!("{DELETE_CHECK}{DELETE}"), &[("EASYISLAND_DVC_VAULT", vault), ("EASYISLAND_DVC_ENTRY", id), ("EASYISLAND_DVC_NAME", name)]).await;
    if out.is_err() {
        // It may be gone all the same (an error after the deletion): the list says.
        refresh().await;
    }
    let gone = serde_json::from_str::<Value>(out?.trim()).ok().and_then(|v| v.get("gone").and_then(Value::as_bool)).unwrap_or(false);
    crate::log::line(format!("dvc: eliminata la voce «{name}» in «{}» (verificata: {gone})", item.folder));
    refresh().await;
    if !gone {
        return Err(t("Devolutions ha accettato, ma la voce c'è ancora: controlla in RDM.").into());
    }
    Ok(Outcome { id: id.into(), ..Default::default() })
}

/// The types `new_entry` writes, with what each needs.
pub const KINDS: [&str; 9] = ["otp", "code", "note", "email", "wifi", "asset", "rdp", "ssh", "web"];

/// What a new entry of another type holds; `fields`: host (or web address),
/// port, user, domain, email, server, account, service, network, linked (a
/// credential's id). `secret`: the OTP key or otpauth:// link, the code, the
/// note's text, the password.
#[derive(Default)]
pub struct NewEntry {
    pub vault: String,
    pub folder: String,
    pub kind: String,
    pub name: String,
    pub fields: std::collections::HashMap<String, String>,
    pub secret: String,
    pub description: String,
}

/// An OTP key as RDM keeps it, from base32 text or an otpauth://totp/ link:
/// (key, account, service, digits, algorithm, seconds).
#[derive(Debug, PartialEq)]
pub(crate) struct OtpSeed {
    pub key: String,
    pub account: String,
    pub service: String,
    pub digits: u32,
    pub algorithm: String,
    pub period: u32,
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b.get(i) {
            Some(b'%') => {
                let hex = b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
                if let Some(v) = hex {
                    out.push(v);
                    i += 3;
                    continue;
                }
                out.push(b'%');
            }
            Some(b'+') => out.push(b' '),
            Some(&c) => out.push(c),
            None => {}
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Base32 without spaces, dashes or padding, upper case; None if it is not base32.
fn base32_key(s: &str) -> Option<String> {
    let k: String = s.chars().filter(|c| !c.is_whitespace() && *c != '-' && *c != '=').map(|c| c.to_ascii_uppercase()).collect();
    (k.len() >= 8 && k.len() <= 256 && k.chars().all(|c| c.is_ascii_uppercase() || ('2'..='7').contains(&c))).then_some(k)
}

pub(crate) fn otp_seed(text: &str) -> Result<OtpSeed, String> {
    let text = text.trim();
    let bad = || t("La chiave OTP non è valida: incolla la chiave segreta (lettere A–Z e cifre 2–7) o il collegamento otpauth:// del codice QR.").to_string();
    if !text.to_ascii_lowercase().starts_with("otpauth://") {
        let key = base32_key(text).ok_or_else(bad)?;
        return Ok(OtpSeed { key, account: String::new(), service: String::new(), digits: 6, algorithm: "SHA1".into(), period: 30 });
    }
    let rest = text.get("otpauth://".len()..).unwrap_or("");
    let (kind, rest) = rest.split_once('/').ok_or_else(bad)?;
    if !kind.eq_ignore_ascii_case("totp") {
        return Err(t("Solo i codici a tempo (TOTP): questo collegamento è di un altro tipo.").into());
    }
    let (label, query) = rest.split_once('?').unwrap_or((rest, ""));
    let label = percent_decode(label);
    let (mut service, account) = match label.split_once(':') {
        Some((s, a)) => (s.trim().to_string(), a.trim().to_string()),
        None => (String::new(), label.trim().to_string()),
    };
    let mut seed = OtpSeed { key: String::new(), account, service: String::new(), digits: 6, algorithm: "SHA1".into(), period: 30 };
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let v = percent_decode(v);
        match k.to_ascii_lowercase().as_str() {
            "secret" => seed.key = base32_key(&v).ok_or_else(bad)?,
            "issuer" if !v.trim().is_empty() => service = v.trim().to_string(),
            "digits" => seed.digits = v.trim().parse().unwrap_or(6),
            "period" => seed.period = v.trim().parse().unwrap_or(30),
            "algorithm" => seed.algorithm = v.trim().to_ascii_uppercase(),
            _ => {}
        }
    }
    if seed.key.is_empty() {
        return Err(bad());
    }
    if !matches!(seed.digits, 6 | 8) || !["SHA1", "SHA256", "SHA512"].contains(&seed.algorithm.as_str()) || !(10..=120).contains(&seed.period) {
        return Err(t("Questo codice OTP usa impostazioni che RDM non accetta (6 o 8 cifre, SHA1/SHA256/SHA512).").into());
    }
    seed.service = service;
    Ok(seed)
}

/// What «Leggi il QR» found: the otpauth:// link (it holds the secret: only into the
/// form's hidden field, never in the log) and what it says in clear.
#[derive(Serialize, Debug)]
pub struct QrScan {
    pub link: String,
    pub account: String,
    pub service: String,
    /// "screen" or "clipboard"
    pub from: &'static str,
}

/// The OTP link among the texts of the QR codes read from `from`; None when there were none.
pub(crate) fn otp_from_qr(texts: &[String], from: &'static str) -> Option<Result<QrScan, String>> {
    if texts.is_empty() {
        return None;
    }
    let starts = |p: &str| texts.iter().find(|x| x.trim().to_ascii_lowercase().starts_with(p));
    if let Some(link) = starts("otpauth://totp/") {
        return Some(otp_seed(link).map(|seed| QrScan { link: link.trim().to_string(), account: seed.account, service: seed.service, from }));
    }
    Some(Err(if starts("otpauth-migration://").is_some() {
        t("Questo QR esporta più account insieme e non si può importare: sul sito scegli di configurare un nuovo dispositivo e leggi quel QR.").to_string()
    } else if starts("otpauth://").is_some() {
        t("Solo i codici a tempo (TOTP): questo collegamento è di un altro tipo.").to_string()
    } else {
        t("Il codice QR trovato non è di un codice OTP.").to_string()
    }))
}

/// The type in words, for the preview and the log.
fn kind_words(kind: &str) -> String {
    match kind {
        "otp" => t("OTP"),
        "code" => t("Codice di accesso"),
        "note" => t("Nota sicura"),
        "email" => t("Account email"),
        "wifi" => t("Wi-Fi"),
        "asset" => t("Risorsa IT"),
        "rdp" => t("Connessione RDP"),
        "ssh" => t("Connessione SSH"),
        "web" => t("Sito web"),
        _ => t("Voce"),
    }
    .to_string()
}

/// A value of `fields`, one line, trimmed.
fn one_line(fields: &std::collections::HashMap<String, String>, key: &str) -> String {
    fields.get(key).map(|v| v.trim().chars().filter(|c| !c.is_control()).collect()).unwrap_or_default()
}

/// Any type in `KINDS`: `confirm` false = the preview only.
pub async fn new_entry(mut e: NewEntry, confirm: bool) -> Result<Outcome, String> {
    let kind = e.kind.trim().to_ascii_lowercase();
    if !KINDS.contains(&kind.as_str()) {
        return Err(tf("Tipo di voce sconosciuto: «{k}».", &[("k", &kind)]));
    }
    let name = clean_name(&e.name)?;
    let mut f: std::collections::HashMap<String, String> = ["host", "port", "user", "domain", "email", "server", "account", "service", "network", "linked"].iter().map(|k| (k.to_string(), one_line(&e.fields, k))).collect();
    let mut otp = None;
    match kind.as_str() {
        "otp" => {
            let seed = otp_seed(&e.secret)?;
            if f["account"].is_empty() {
                f.insert("account".into(), seed.account.clone());
            }
            if f["service"].is_empty() {
                f.insert("service".into(), seed.service.clone());
            }
            otp = Some(seed);
        }
        "code" | "note" if e.secret.trim().is_empty() => {
            return Err(if kind == "code" { t("Scrivi il codice.") } else { t("Scrivi il testo della nota.") }.into());
        }
        "wifi" if f["network"].is_empty() => return Err(t("Scrivi il nome della rete Wi-Fi.").into()),
        "email" if f["email"].is_empty() && f["user"].is_empty() => return Err(t("Scrivi l'indirizzo email o l'utente.").into()),
        "rdp" | "ssh" if f["host"].is_empty() => return Err(t("Scrivi l'indirizzo del computer (nome o IP).").into()),
        "web" => {
            let u = f["host"].clone();
            if u.is_empty() {
                return Err(t("Scrivi l'indirizzo del sito.").into());
            }
            if !u.contains("://") {
                f.insert("host".into(), format!("https://{u}"));
            }
        }
        _ => {}
    }
    if kind == "ssh" && !f["port"].is_empty() && !f["port"].parse::<u16>().is_ok_and(|p| p > 0) {
        return Err(t("La porta è un numero da 1 a 65535.").into());
    }
    if kind == "note" && e.secret.chars().count() > 20_000 {
        return Err(t("La nota è troppo lunga (al massimo 20.000 caratteri).").into());
    }
    let (parent, folder, group, linked_name) = {
        load_cache();
        let g = INDEX.lock().map_err(|e| e.to_string())?;
        let index = g.as_ref().ok_or_else(|| t("Premi Sincronizza prima di scrivere").to_string())?;
        let fe = folder_entry(index, &e.vault, &e.folder).ok_or_else(|| t("Cartella non trovata: premi Sincronizza").to_string())?;
        if taken(index, &e.vault, &fe.path, &name) {
            return Err(t("Esiste già una voce con questo nome nella cartella: scegli un altro nome.").into());
        }
        let linked = f["linked"].trim_matches(['{', '}']).to_string();
        let linked_name = if linked.is_empty() || !["rdp", "ssh", "web"].contains(&kind.as_str()) {
            String::new()
        } else {
            let c = index
                .entries
                .iter()
                .find(|x| x.vault == e.vault && x.id.eq_ignore_ascii_case(&linked) && x.kind.starts_with("Credential") && x.cred != "OTP")
                .ok_or_else(|| t("La credenziale da usare non è in questo vault: scegline un'altra o premi Sincronizza.").to_string())?;
            f.insert("linked".into(), c.id.clone());
            c.name.clone()
        };
        if linked_name.is_empty() {
            f.insert("linked".into(), String::new());
        }
        let (group, parent) = write_place(&fe);
        (parent, fe.path, group, linked_name)
    };
    let secret = match &otp {
        Some(s) => s.key.clone(),
        // RDM keeps a note's lines as Windows lines.
        None if kind == "note" => e.secret.replace("\r\n", "\n").replace('\n', "\r\n"),
        None if kind == "asset" => String::new(),
        None => e.secret.clone(),
    };
    if !confirm {
        let mut p = vec![tf("Nuova voce «{name}» ({type}) in «{folder}»", &[("name", &name), ("type", &kind_words(&kind)), ("folder", &folder)])];
        let mut add = |label: &str, v: &str| {
            if !v.is_empty() {
                p.push(format!("{label}: {v}"));
            }
        };
        match kind.as_str() {
            "rdp" | "ssh" => add(&t("Computer"), &f["host"]),
            "web" => add(&t("Indirizzo"), &f["host"]),
            _ => {}
        }
        add(&t("Porta"), &f["port"]);
        add(&t("Account"), &f["account"]);
        add(&t("Servizio"), &f["service"]);
        add(&t("Email"), &f["email"]);
        add(&t("Server"), &f["server"]);
        add(&t("Rete"), &f["network"]);
        let user = if f["domain"].is_empty() { f["user"].clone() } else { format!("{}\\{}", f["domain"], f["user"]) };
        add(&t("Utente"), &user);
        add(&t("Usa la credenziale"), &linked_name);
        if let Some(s) = &otp {
            p.push(tf("Codice di {d} cifre ogni {s} secondi ({a})", &[("d", &s.digits), ("s", &s.period), ("a", &s.algorithm)]));
        } else if kind == "note" {
            p.push(tf("Testo: {n} caratteri", &[("n", &secret.chars().count())]));
        } else if kind == "code" {
            p.push(tf("Codice: {n} caratteri", &[("n", &secret.chars().count())]));
        } else if kind != "asset" {
            p.push(if secret.is_empty() { t("Senza password").to_string() } else { tf("Password: {n} caratteri", &[("n", &secret.chars().count())]) });
        }
        if !e.description.trim().is_empty() {
            p.push(tf("Descrizione: {d}", &[("d", &e.description.trim())]));
        }
        return Ok(Outcome { preview: p, ..Default::default() });
    }
    let (size, alg, step) = match &otp {
        Some(s) => (if s.digits == 8 { "Eight" } else { "Six" }.to_string(), s.algorithm.clone(), s.period.to_string()),
        None => ("Six".into(), "SHA1".into(), "30".into()),
    };
    let up = |k: &str| f.get(k).cloned().unwrap_or_default();
    let env: Vec<(String, String)> = vec![
        ("EASYISLAND_DVC_VAULT".into(), e.vault.clone()),
        ("EASYISLAND_DVC_FOLDER".into(), group),
        ("EASYISLAND_DVC_PARENT".into(), parent),
        ("EASYISLAND_DVC_NAME".into(), name.clone()),
        ("EASYISLAND_DVC_KIND".into(), kind.clone()),
        ("EASYISLAND_DVC_DESC".into(), e.description.trim().to_string()),
        ("EASYISLAND_DVC_HOST".into(), up("host")),
        ("EASYISLAND_DVC_PORT".into(), up("port")),
        ("EASYISLAND_DVC_USER".into(), up("user")),
        ("EASYISLAND_DVC_DOMAIN".into(), up("domain")),
        ("EASYISLAND_DVC_EMAIL".into(), up("email")),
        ("EASYISLAND_DVC_SERVER".into(), up("server")),
        ("EASYISLAND_DVC_ACCOUNT".into(), up("account")),
        ("EASYISLAND_DVC_SERVICE".into(), up("service")),
        ("EASYISLAND_DVC_NETWORK".into(), up("network")),
        ("EASYISLAND_DVC_LINKED".into(), up("linked")),
        ("EASYISLAND_DVC_OTPSIZE".into(), size),
        ("EASYISLAND_DVC_OTPALG".into(), alg),
        ("EASYISLAND_DVC_OTPSTEP".into(), step),
        ("EASYISLAND_DVC_PW".into(), secret),
    ];
    e.secret.clear();
    let pairs: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let out = hub(&format!("{NEW_ENTRY}{NEW_ANY}"), &pairs).await;
    drop(pairs);
    drop(env);
    let outcome: Outcome = serde_json::from_str(out?.trim()).map_err(|_| t("Risposta di Devolutions Cloud non leggibile.").to_string())?;
    crate::log::line(format!("dvc: creata la voce «{name}» ({kind}) in «{folder}»"));
    refresh().await;
    Ok(outcome)
}

// ── The password window ───────────────────────────────────────────────────────
// A credential written from the chat: the password is never in the chat. The
// Windows credentials window asks it (twice, to catch a typo), it goes from
// there to the Hub and nowhere else.

/// What the window gave: the password, or nothing (cancelled).
fn prompt_once(caption: &str, message: &str, user: &str) -> Result<Option<String>, String> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{ERROR_CANCELLED, NO_ERROR};
    use windows::Win32::Security::Credentials::{
        CredUIPromptForCredentialsW, CREDUI_FLAGS_ALWAYS_SHOW_UI, CREDUI_FLAGS_DO_NOT_PERSIST, CREDUI_FLAGS_EXCLUDE_CERTIFICATES,
        CREDUI_FLAGS_GENERIC_CREDENTIALS, CREDUI_FLAGS_KEEP_USERNAME, CREDUI_INFOW,
    };
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (caption_w, message_w, target_w) = (wide(caption), wide(message), wide("EasyIsland · Devolutions Cloud"));
    let info = CREDUI_INFOW {
        cbSize: std::mem::size_of::<CREDUI_INFOW>() as u32,
        pszCaptionText: PCWSTR(caption_w.as_ptr()),
        pszMessageText: PCWSTR(message_w.as_ptr()),
        ..Default::default()
    };
    let mut name = [0u16; 514];
    for (i, u) in user.encode_utf16().take(512).enumerate() {
        name[i] = u;
    }
    let mut pass = [0u16; 512];
    let flags = CREDUI_FLAGS_GENERIC_CREDENTIALS | CREDUI_FLAGS_ALWAYS_SHOW_UI | CREDUI_FLAGS_DO_NOT_PERSIST | CREDUI_FLAGS_EXCLUDE_CERTIFICATES | CREDUI_FLAGS_KEEP_USERNAME;
    let err = unsafe { CredUIPromptForCredentialsW(Some(&info), PCWSTR(target_w.as_ptr()), None, 0, &mut name, &mut pass, None, flags) };
    let len = pass.iter().position(|&c| c == 0).unwrap_or(pass.len());
    let out = String::from_utf16_lossy(pass.get(..len).unwrap_or_default());
    pass.fill(0);
    if err == ERROR_CANCELLED {
        return Ok(None);
    }
    if err != NO_ERROR {
        return Err(tf("La finestra della password non si è aperta (errore {e}).", &[("e", &err.0)]));
    }
    Ok(Some(out))
}

/// The password for a new credential, typed twice in the Windows window. None = cancelled.
async fn ask_password(name: &str, folder: &str, user: &str) -> Result<Option<String>, String> {
    let caption = t("EasyIsland · password per Devolutions Cloud").to_string();
    let first = tf("Password della nuova credenziale «{name}» in «{folder}». Non passa dalla chat: va solo nel vault.", &[("name", &name), ("folder", &folder)]);
    let again = tf("Scrivi di nuovo la password di «{name}», per conferma.", &[("name", &name)]);
    let shown = if user.trim().is_empty() { name.to_string() } else { user.trim().to_string() };
    ask_twice(caption, first, again, shown).await
}

/// A secret typed twice in the Windows window (to catch a typo). None = cancelled.
async fn ask_twice(caption: String, first: String, again: String, shown: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(mut one) = prompt_once(&caption, &first, &shown)? else { return Ok(None) };
        let Some(mut two) = prompt_once(&caption, &again, &shown)? else {
            one.clear();
            return Ok(None);
        };
        let same = one == two;
        two.clear();
        if !same {
            one.clear();
            return Err(t("Le due password non coincidono: non ho scritto niente.").into());
        }
        Ok(Some(one))
    })
    .await
    .map_err(|e| e.to_string())?
}

// ── The chat's tools (agent.rs): the skill's functions through EasyIsland ─────
// dvc_vaults, dvc_entries, dvc_folder_id, dvc_show, dvc_password_list_preview
// read; dvc_new_credential and dvc_new_password_list ask Consenti / Nega
// (hook/src/tool_list.rs). Never a password in what goes back to the engine.

fn arg<'a>(args: &'a Value, key: &str) -> &'a str {
    args.get(key).and_then(Value::as_str).unwrap_or("").trim()
}

/// The vault by id or name; with one vault, that one (as Resolve-DVCVault).
fn vault_of(index: &Index, given: &str) -> Result<String, String> {
    let g = given.trim().trim_matches(['{', '}']);
    if !g.is_empty() {
        return index
            .vaults
            .iter()
            .find(|v| v.id.eq_ignore_ascii_case(g) || v.name.eq_ignore_ascii_case(g))
            .map(|v| v.id.clone())
            .ok_or_else(|| format!("Vault «{given}» non trovato: vedi dvc_vaults."));
    }
    match index.vaults.as_slice() {
        [one] => Ok(one.id.clone()),
        [] => Err("Nessun vault letto: l'utente preme Sincronizza nella scheda RDM.".into()),
        _ => Err("Più vault: indica vault (nome o id, vedi dvc_vaults).".into()),
    }
}

/// `*` and `?` as in PowerShell's -like, ignoring case.
fn like(text: &str, pattern: &str) -> bool {
    fn go(t: &[char], p: &[char]) -> bool {
        match p.split_first() {
            None => t.is_empty(),
            Some(('*', rest)) => (0..=t.len()).any(|i| go(t.get(i..).unwrap_or_default(), rest)),
            Some(('?', rest)) => !t.is_empty() && go(t.get(1..).unwrap_or_default(), rest),
            Some((c, rest)) => t.first().is_some_and(|x| x == c) && go(t.get(1..).unwrap_or_default(), rest),
        }
    }
    let t: Vec<char> = text.to_lowercase().chars().collect();
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    go(&t, &p)
}

fn ready() -> Result<(), String> {
    if !on() {
        return Err("Devolutions Cloud non è collegato: Impostazioni → Remote Desktop Manager → Devolutions Cloud (indirizzo, Application Key, Secret).".into());
    }
    load_cache();
    Ok(())
}

fn with_index<T>(f: impl FnOnce(&Index) -> Result<T, String>) -> Result<T, String> {
    let g = INDEX.lock().map_err(|e| e.to_string())?;
    let empty = Index::default();
    f(g.as_ref().unwrap_or(&empty))
}

fn synced_at(index: &Index) -> String {
    if index.at == 0 {
        return "mai sincronizzato".into();
    }
    let ago = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) - index.at).max(0) / 60;
    format!("elenco di {ago} minuti fa")
}

/// dvc_vaults (Get-DVCVault): the vaults read, the one used when none is given.
pub fn tool_vaults() -> Result<String, String> {
    ready()?;
    with_index(|i| {
        let default = vault_of(i, "").ok();
        let lines: Vec<String> = i.vaults.iter().map(|v| format!("{}{} — id {}", if default.as_deref() == Some(v.id.as_str()) { "* " } else { "" }, v.name, v.id)).collect();
        Ok(if lines.is_empty() { "Nessun vault: l'utente preme Sincronizza nella scheda RDM.".into() } else { format!("{} ({})", lines.join("\n"), synced_at(i)) })
    })
}

/// dvc_entries (Get-DVCEntries): path, recurse, name (with * and ?), type; refresh reads the vaults first.
pub async fn tool_entries(args: &Value) -> Result<String, String> {
    ready()?;
    if args.get("refresh").and_then(Value::as_bool) == Some(true) {
        refresh().await;
    }
    let (path, name, kind) = (norm(arg(args, "path")), arg(args, "name").to_string(), arg(args, "type").to_string());
    let recurse = args.get("recurse").and_then(Value::as_bool).unwrap_or(false);
    with_index(|i| {
        let vault = vault_of(i, arg(args, "vault"))?;
        let mut lines = Vec::new();
        for e in i.entries.iter().filter(|e| e.vault == vault) {
            if !path.is_empty() && !(same(&e.folder, &path) || (recurse && child_of(&path, &e.folder).is_some())) {
                continue;
            }
            if !name.is_empty() && !like(&e.name, &name) {
                continue;
            }
            let ty = if e.cred == "PasswordList" { "PasswordList" } else if !e.sub.is_empty() && e.kind != "Group" { e.sub.as_str() } else { e.kind.as_str() };
            if !kind.is_empty() && !ty.eq_ignore_ascii_case(&kind) && !e.kind.eq_ignore_ascii_case(&kind) {
                continue;
            }
            lines.push(format!("{} | {} | {} | {} | {} | {}", e.name, ty, e.folder, e.host, e.user, e.id));
            if lines.len() >= 200 {
                lines.push("… (altre voci: restringi con path, name o type)".into());
                break;
            }
        }
        Ok(if lines.is_empty() {
            format!("Nessuna voce ({}).", synced_at(i))
        } else {
            format!("Nome | Tipo | Cartella | Host | Utente | Id ({})\n{}", synced_at(i), lines.join("\n"))
        })
    })
}

/// dvc_folder_id (Get-DVCFolderId): the folder's id from its full path.
pub fn tool_folder_id(args: &Value) -> Result<String, String> {
    ready()?;
    with_index(|i| {
        let vault = vault_of(i, arg(args, "vault"))?;
        let path = arg(args, "path");
        let found: Vec<&Item> = i.entries.iter().filter(|e| e.vault == vault && e.kind == "Group" && same(&e.path, path)).collect();
        match found.as_slice() {
            [one] => Ok(one.id.clone()),
            [] => Err(format!("Cartella non trovata: {path} (cerca con dvc_entries type=Group).")),
            _ => Err(format!("Più cartelle con percorso {path}.")),
        }
    })
}

/// A login for a page of the preview (preview_login, asked by Edoardo on 12 Nov
/// 2026 for the suppliers' portals): the entry by id or name, its address, user
/// and password. The password goes straight into the page's field and nowhere
/// else: never to an engine, on screen or in the log.
pub(crate) struct WebLogin {
    pub name: String,
    pub url: String,
    pub user: String,
    pub password: String,
}

pub(crate) async fn web_login(entry: &str) -> Result<WebLogin, String> {
    let item = web_entry(entry)?;
    let d = details(&item.vault, &item.id).await?;
    let s = |k: &str| d.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    let url = [s("url"), s("host"), item.host.clone()].into_iter().find(|u| !u.trim().is_empty()).unwrap_or_default();
    let (_, password) = password_of(&item.vault, &item.id, None).await?;
    Ok(WebLogin { name: item.name, url, user: s("user"), password })
}

/// The entry can be found, from the list kept here: asked before the card (preview.rs `login_refused`).
pub(crate) fn web_entry_ok(entry: &str) -> Result<(), String> {
    web_entry(entry).map(|_| ())
}

fn web_entry(entry: &str) -> Result<Item, String> {
    ready()?;
    let want = entry.trim().trim_matches(['{', '}']).to_string();
    if want.is_empty() {
        return Err(t("Manca entry: la voce di Devolutions Cloud (nome o id).").into());
    }
    with_index(|i| {
        let all: Vec<&Item> = i.entries.iter().filter(|e| e.kind != "Group").collect();
        if let Some(e) = all.iter().find(|e| e.id.eq_ignore_ascii_case(&want)) {
            return Ok((*e).clone());
        }
        let named: Vec<&&Item> = all.iter().filter(|e| e.name.eq_ignore_ascii_case(&want)).collect();
        match named.as_slice() {
            [one] => Ok((**one).clone()),
            [] => Err(tf("Nessuna voce «{n}» in Devolutions Cloud (premi Sincronizza se è nuova).", &[("n", &want)])),
            many => Err(tf("Più voci si chiamano «{n}»: usa l'id. {list}", &[
                ("n", &want),
                ("list", &many.iter().take(8).map(|e| format!("{}\\{} ({})", e.folder, e.name, e.id)).collect::<Vec<_>>().join("; ")),
            ])),
        }
    })
}

/// dvc_show (Show-DVCEntry): details, the password only as its length; a list's rows too.
pub async fn tool_show(args: &Value) -> Result<String, String> {
    ready()?;
    let id = arg(args, "id").trim_matches(['{', '}']).to_string();
    let vault = with_index(|i| {
        let given = arg(args, "vault");
        if given.is_empty() {
            if let Some(e) = i.entries.iter().find(|e| e.id.eq_ignore_ascii_case(&id)) {
                return Ok(e.vault.clone());
            }
        }
        vault_of(i, given)
    })?;
    let d = details(&vault, &id).await?;
    let s = |k: &str| d.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let mut out = format!(
        "Nome: {}\nTipo: {}\nTipo credenziale: {}\nCartella: {}\nHost: {}\nIndirizzo web: {}\nUtente: {}\nDominio: {}\nLunghezza password: {}\nDescrizione: {}\nId: {id}",
        s("name"), s("kind"), s("cred"), s("folder"), s("host"), s("url"), s("user"), s("domain"), d.get("length").and_then(Value::as_u64).unwrap_or(0), s("description")
    );
    if let Some(rows) = d.get("rows").and_then(Value::as_array).filter(|r| !r.is_empty()) {
        out.push_str("\nRighe (nome | host | utente | dominio | lunghezza password | descrizione):");
        for r in rows {
            let g = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            out.push_str(&format!("\n{} | {} | {} | {} | {} | {}", g("name"), g("host"), g("user"), g("domain"), r.get("length").and_then(Value::as_u64).unwrap_or(0), g("description")));
        }
    }
    if !s("sub").is_empty() {
        out.push_str(&format!("\nSottotipo: {}", s("sub")));
    }
    for f in d.get("fields").and_then(Value::as_array).into_iter().flatten() {
        let key = f.get("key").and_then(Value::as_str).unwrap_or("");
        if f.get("secret").and_then(Value::as_bool).unwrap_or(true) {
            out.push_str(&format!("\n{key}: (segreto, {} caratteri: lo vede solo l'utente nella scheda)", f.get("length").and_then(Value::as_u64).unwrap_or(0)));
        } else {
            out.push_str(&format!("\n{key}: {}", f.get("value").and_then(Value::as_str).unwrap_or("")));
        }
    }
    if d.get("otp").and_then(Value::as_bool).unwrap_or(false) {
        out.push_str("\nOTP: sì (il codice lo vede solo l'utente nella scheda di RDM)");
    }
    Ok(out)
}

/// dvc_password_list_preview / dvc_new_password_list (New-DVCPasswordList, with and without -DryRun).
pub async fn tool_password_list(args: &Value, write: bool) -> Result<String, String> {
    ready()?;
    let vault = with_index(|i| vault_of(i, arg(args, "vault")))?;
    let folder = arg(args, "folder_path");
    let name = if arg(args, "name").is_empty() { "Lista Password" } else { arg(args, "name") };
    let ids: Vec<String> = args.get("source_ids").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
    let from = if !ids.is_empty() {
        Sources::Ids(ids)
    } else if !arg(args, "source_folder").is_empty() {
        Sources::Folder { path: arg(args, "source_folder").to_string(), recurse: args.get("recurse").and_then(Value::as_bool).unwrap_or(false) }
    } else {
        return Err("Indica source_ids oppure source_folder.".into());
    };
    let out = new_password_list(&vault, folder, name, from, write).await?;
    if !write {
        return Ok(format!("ANTEPRIMA, niente scritto:\n{}", out.preview.join("\n")));
    }
    if let Some(app) = crate::brain_watch::app() {
        crate::rdm::changed(app);
    }
    Ok(checked(&out, name, folder))
}

fn checked(out: &Outcome, name: &str, folder: &str) -> String {
    let all = out.rows.iter().all(|r| r.user_ok && r.password_ok);
    let rows: Vec<String> = out.rows.iter().map(|r| format!("{} — utente {} · password {}", r.row, if r.user_ok { "ok" } else { "DIVERSO" }, if r.password_ok { "ok" } else { "DIVERSA" })).collect();
    format!("Creata «{name}» in «{folder}» (id {}). Verifica: {}.\n{}", out.id, if all { "tutto ok" } else { "qualcosa non torna, controllare in RDM" }, rows.join("\n"))
}

/// dvc_new_credential (New-DVCCredential): the password, if any, in the Windows window, never in the chat.
pub async fn tool_new_credential(args: &Value) -> Result<String, String> {
    ready()?;
    let vault = with_index(|i| vault_of(i, arg(args, "vault")))?;
    let (folder, name, user) = (arg(args, "folder_path").to_string(), arg(args, "name").to_string(), arg(args, "user_name").to_string());
    let mut c = NewCredential { vault, folder: folder.clone(), name: name.clone(), user: user.clone(), domain: arg(args, "domain").to_string(), password: String::new(), description: arg(args, "description").to_string() };
    // Name and folder checked before the window opens.
    new_credential(NewCredential { password: String::new(), vault: c.vault.clone(), folder: folder.clone(), name: name.clone(), user: user.clone(), domain: c.domain.clone(), description: c.description.clone() }, false).await?;
    if args.get("password").and_then(Value::as_str).is_some_and(|p| !p.is_empty()) {
        return Err("La password non si passa dalla chat: togli «password»; EasyIsland la chiede in una finestra di Windows (ask_password=true).".into());
    }
    if args.get("ask_password").and_then(Value::as_bool).unwrap_or(true) {
        let asked = std::time::Instant::now();
        match ask_password(&name, &folder, &user).await? {
            Some(p) => c.password = p,
            None => return Ok("L'utente ha chiuso la finestra della password: niente scritto.".into()),
        }
        // The chat stops waiting at 330 s (hook/src/mcp.rs): too late, nothing is written.
        if asked.elapsed() > std::time::Duration::from_secs(280) {
            c.password.clear();
            return Ok("La password è arrivata troppo tardi (oltre 4 minuti e mezzo): niente scritto, riprova.".into());
        }
    }
    let had = !c.password.is_empty();
    let out = new_credential(c, true).await;
    let out = out?;
    if let Some(app) = crate::brain_watch::app() {
        crate::rdm::changed(app);
    }
    Ok(format!("{}{}", checked(&out, &name, &folder), if had { "" } else { "\n(senza password)" }))
}

/// dvc_new_entry: any type of `KINDS`. The OTP key, the code and the password
/// in the Windows window, never in the chat; a note's text only from the card.
pub async fn tool_new_entry(args: &Value, write: bool) -> Result<String, String> {
    ready()?;
    let vault = with_index(|i| vault_of(i, arg(args, "vault")))?;
    let kind = arg(args, "kind").to_ascii_lowercase();
    let (folder, name) = (arg(args, "folder_path").to_string(), arg(args, "name").to_string());
    if kind == "note" {
        return Err("Le note sicure si creano dalla scheda di Devolutions (+ Nuova voce): il testo non passa dalla chat. Dillo all'utente.".into());
    }
    for key in ["password", "secret", "otp_key", "code"] {
        if args.get(key).and_then(Value::as_str).is_some_and(|p| !p.is_empty()) {
            return Err(format!("«{key}» non si passa dalla chat: toglilo; EasyIsland lo chiede in una finestra di Windows (ask_secret=true)."));
        }
    }
    let mut fields = std::collections::HashMap::new();
    for (k, a) in [("host", "host"), ("port", "port"), ("user", "user_name"), ("domain", "domain"), ("email", "email"), ("server", "server"), ("account", "account"), ("service", "service"), ("network", "network"), ("linked", "credential_id")] {
        let v = match args.get(a) {
            Some(Value::Number(n)) => n.to_string(),
            _ => arg(args, a).to_string(),
        };
        fields.insert(k.to_string(), v);
    }
    if kind == "web" && fields["host"].is_empty() {
        fields.insert("host".into(), arg(args, "url").to_string());
    }
    let base = NewEntry { vault, folder: folder.clone(), kind: kind.clone(), name: name.clone(), fields, secret: String::new(), description: arg(args, "description").to_string() };
    // An OTP needs its key even for the preview: a placeholder checks the rest.
    let probe = NewEntry { secret: match kind.as_str() { "otp" => "AAAAAAAAAAAAAAAA".into(), "code" => "0".into(), _ => String::new() }, fields: base.fields.clone(), vault: base.vault.clone(), folder: folder.clone(), kind: kind.clone(), name: name.clone(), description: base.description.clone() };
    let preview = new_entry(probe, false).await?;
    if !write {
        let asks = matches!(kind.as_str(), "otp" | "code") || args.get("ask_secret").and_then(Value::as_bool).unwrap_or(false);
        let mut lines: Vec<String> = preview.preview.into_iter().filter(|l| !l.starts_with(&*t("Codice")) && !l.starts_with(&*t("Senza password"))).collect();
        if asks {
            lines.push("Il segreto (chiave OTP, codice o password) lo chiede EasyIsland in una finestra di Windows dopo il consenso.".into());
        }
        return Ok(format!("ANTEPRIMA, niente scritto:\n{}", lines.join("\n")));
    }
    let mut e = base;
    let needs = match kind.as_str() {
        "otp" | "code" => true,
        "asset" => false,
        _ => args.get("ask_secret").and_then(Value::as_bool).unwrap_or(false),
    };
    if needs {
        let caption = t("EasyIsland · Devolutions Cloud").to_string();
        let (first, again) = match kind.as_str() {
            "otp" => (
                tf("Chiave segreta dell'OTP «{name}» (o il collegamento otpauth:// del codice QR). Non passa dalla chat: va solo nel vault.", &[("name", &name)]),
                tf("Incolla di nuovo la chiave di «{name}», per conferma.", &[("name", &name)]),
            ),
            "code" => (
                tf("Codice di accesso di «{name}». Non passa dalla chat: va solo nel vault.", &[("name", &name)]),
                tf("Scrivi di nuovo il codice di «{name}», per conferma.", &[("name", &name)]),
            ),
            _ => (
                tf("Password di «{name}» in «{folder}». Non passa dalla chat: va solo nel vault.", &[("name", &name), ("folder", &folder)]),
                tf("Scrivi di nuovo la password di «{name}», per conferma.", &[("name", &name)]),
            ),
        };
        let asked = std::time::Instant::now();
        match ask_twice(caption, first, again, name.clone()).await? {
            Some(p) => e.secret = p,
            None => return Ok("L'utente ha chiuso la finestra: niente scritto.".into()),
        }
        if asked.elapsed() > std::time::Duration::from_secs(280) {
            e.secret.clear();
            return Ok("Il dato è arrivato troppo tardi (oltre 4 minuti e mezzo): niente scritto, riprova.".into());
        }
    }
    let out = new_entry(e, true).await?;
    if let Some(app) = crate::brain_watch::app() {
        crate::rdm::changed(app);
    }
    let ok = out.rows.iter().all(|r| r.user_ok && r.password_ok);
    Ok(format!("Creata «{name}» ({}) in «{folder}» (id {}). Verifica: {}.", kind_words(&kind), out.id, if ok { "tutto ok" } else { "qualcosa non torna, controllare in RDM" }))
}

#[cfg(test)]
mod nest_tests {
    use super::*;

    fn item(id: &str, name: &str, kind: &str, folder: &str, parent: &str) -> Item {
        let path = if kind == "Group" { format!("{folder}\\{name}") } else { String::new() };
        Item { id: id.into(), name: name.into(), kind: kind.into(), sub: String::new(), folder: folder.into(), path, host: String::new(), user: String::new(), cred: String::new(), vault: "v".into(), parent: parent.into(), group: String::new() }
    }

    #[test]
    fn entries_under_an_information_entry_go_inside_it() {
        let mut e = vec![
            item("a", "ROSSI", "Group", "10 - Clienti", ""),
            item("h", "Nuovo Server ROSSI", "DataEntry", "10 - Clienti\\ROSSI", ""),
            item("c1", "ILO", "Credential", "10 - Clienti\\ROSSI", "h"),
            item("c2", "Proxmox", "Credential", "10 - Clienti\\ROSSI", "H"),
            item("x", "SERVER-ROSSI", "DataEntry", "10 - Clienti\\ROSSI", ""),
            item("y", "Utenti VPN", "Credential", "10 - Clienti\\ROSSI", "a"),
        ];
        nest(&mut e);
        assert_eq!(e[1].kind, "Group");
        assert_eq!(e[1].path, "10 - Clienti\\ROSSI\\Nuovo Server ROSSI");
        assert_eq!(e[2].folder, "10 - Clienti\\ROSSI\\Nuovo Server ROSSI");
        assert_eq!(e[3].folder, e[2].folder);
        // Written in RDM where its children are: Group of the holder, ParentID = its id.
        assert_eq!(write_place(&e[1]), ("10 - Clienti\\ROSSI".to_string(), "h".to_string()));
        assert_eq!(write_place(&e[0]), ("10 - Clienti\\ROSSI".to_string(), "a".to_string()));
        // Without children an information entry stays an entry; a real folder as parent changes nothing.
        assert_eq!(e[4].kind, "DataEntry");
        assert_eq!(e[5].folder, "10 - Clienti\\ROSSI");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real window, on this PC: cargo test --lib dvc::tests::password_window -- --ignored --nocapture
    #[test]
    #[ignore]
    /// Which fields each type of entry fills: names and lengths only, never a value.
    /// `cargo test --lib dvc::tests::shape_of_entries -- --ignored --nocapture`
    fn shape_of_entries() {
        let script = r#"$vid = [string](@(Get-HubVault | Where-Object { $_.Name -ne 'System Vault' })[0].Id)
$all = @(Get-HubEntry -VaultId $vid)
$pick = @{}
foreach ($e in $all) { $c = $e.Connection; $k = "$($c.ConnectionType)/$($c.ConnectionMasterSubType)"; if (-not $pick.ContainsKey($k)) { $pick[$k] = [string]$c.ID } }
function Shape($o, [string]$pre, [int]$depth) {
  if ($null -eq $o -or $depth -gt 2) { return }
  foreach ($p in $o.PSObject.Properties) {
    $v = $null; try { $v = $p.Value } catch { continue }
    if ($null -eq $v) { continue }
    if ($v -is [string]) { if ($v) { "$pre$($p.Name)=str($($v.Length))" } }
    elseif ($v -is [enum]) { if ($p.Name -match 'Type$' -and [string]$v -ne 'Default' -and [string]$v -ne 'None') { "$pre$($p.Name)=$v" } }
    elseif ($v -is [ValueType]) { }
    elseif ($v -is [System.Collections.IEnumerable]) { $n = @($v).Count; if ($n) { "$pre$($p.Name)=list($n)" } }
    else { Shape $v "$pre$($p.Name)." ($depth + 1) }
  }
}
foreach ($k in ($pick.Keys | Sort-Object)) {
  "== $k ($(@($all | Where-Object { "$($_.Connection.ConnectionType)/$($_.Connection.ConnectionMasterSubType)" -eq $k }).Count))"
  try { $r = Get-HubEntryResolved -VaultId $vid -EntryId $pick[$k] -ResolvePasswords -ErrorAction Stop; Shape $r.Connection '' 0 | Where-Object { $_ -notmatch '^(ID|Name|Group|ParentID|CreationDate|UpdateDate|Stamp|SortPriority|ConnectionType)=' } } catch { "errore: $($_.Exception.Message)" }
}"#;
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        match rt.block_on(hub(script, &[])) {
            Ok(out) => println!("{out}"),
            Err(e) => println!("errore: {e}"),
        }
    }

    /// Where each type keeps its address: property names and counts only, never a value.
    /// `cargo test --lib dvc::tests::address_fields -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn address_fields() {
        let script = r#"$n = @{}; $tot = @{}
foreach ($v in @(Get-HubVault | Where-Object { $_.Name -ne 'System Vault' })) { foreach ($e in @(Get-HubEntry -VaultId ([string]$v.Id))) {
  $c = $e.Connection; $k = [string]$c.ConnectionType; $tot[$k]++
  foreach ($o in @(@('', $c), @('Web.', $c.Web), @('Terminal.', $c.Terminal), @('VNC.', $c.VNC), @('FTP.', $c.FTP), @('RDP.', $c.RDP))) { if ($o[1]) { foreach ($p in $o[1].PSObject.Properties) {
    if ($p.Name -match 'Url|Host|Server|Address' -and $p.Name -notmatch 'User|Password|Name$') { $x = $null; try { $x = $p.Value } catch { continue }; if ($x -is [string] -and $x) { $n["$k $($o[0])$($p.Name)"]++ } }
  } } }
} }
($tot.Keys | Sort-Object | ForEach-Object { "$_ = $($tot[$_])" }) -join "`n"
'--'
($n.Keys | Sort-Object | ForEach-Object { "$_ : $($n[$_])" }) -join "`n""#;
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        println!("{}", rt.block_on(hub(script, &[])).unwrap_or_else(|e| format!("errore: {e}")));
    }

    #[test]
    fn delete_preview_and_refusals() {
        let c = |kind: &str, under: &[&str], used: &[&str]| DeleteCheck {
            name: "ILO".into(), kind: kind.into(), folder: "Clienti\\ROSSI".into(),
            under: under.iter().map(|s| s.to_string()).collect(), used: used.iter().map(|s| s.to_string()).collect(),
        };
        assert_eq!(delete_lines(&c("WebBrowser", &[], &[])).unwrap().len(), 2);
        let used = delete_lines(&c("Credential", &[], &["SRV", "NAS"])).unwrap();
        assert!(used.len() == 3 && used[1].contains("SRV, NAS"));
        assert!(delete_lines(&c("DataEntry", &["ILO"], &[])).is_err());
        assert!(delete_lines(&c("Group", &[], &[])).is_err());
        // PowerShell's empty lists and lists of one stay lists.
        let j: DeleteCheck = serde_json::from_str(r#"{"name":"a","kind":"WebBrowser","folder":"","under":[],"used":["b"]}"#).unwrap();
        assert_eq!(j.used, vec!["b"]);
    }

    /// The real vault, read only: how many entries have an address now, and the check before a deletion.
    /// `cargo test --lib dvc::tests::addresses_read -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn addresses_read() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let (_, all) = parse_read(&rt.block_on(hub(&format!("{ADDRESS}{READ}"), &[])).unwrap()).unwrap();
        let mut n: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
        for e in &all {
            let x = n.entry(e.kind.as_str()).or_default();
            x.0 += 1;
            x.1 += usize::from(!e.host.is_empty());
        }
        println!("{n:?}");
        for kind in ["WebBrowser", "SSHShell", "RDPConfigured"] {
            let Some(e) = all.iter().find(|e| e.kind == kind && !e.host.is_empty()) else { continue };
            let env = [("EASYISLAND_DVC_VAULT", e.vault.as_str()), ("EASYISLAND_DVC_ENTRY", e.id.as_str())];
            let d: Value = serde_json::from_str(rt.block_on(hub(&format!("{ADDRESS}{CREDS}{DETAILS}"), &env)).unwrap().trim()).unwrap();
            let has = |k: &str| d.get(k).and_then(Value::as_str).is_some_and(|s| !s.is_empty());
            let c = rt.block_on(hub(&format!("{DELETE_CHECK}ConvertTo-Json -InputObject $now -Compress -Depth 3"), &env)).unwrap();
            let c: DeleteCheck = serde_json::from_str(c.trim()).unwrap();
            println!("{kind}: host {} url {} · controllo: sotto {} usata da {}", has("host"), has("url"), c.under.len(), c.used.len());
        }
    }

    #[test]
    fn edit_preview_lines() {
        assert_eq!(change_line("Nome", "A", " A "), None);
        assert_eq!(change_line("Nome", "A", "B").as_deref(), Some("Nome: A → B"));
        assert_eq!(change_line("Porta", "", "22").as_deref(), Some("Porta: 22"));
        assert!(change_line("Utente", "admin", "").unwrap().contains("admin"));
    }

    #[test]
    fn otp_links_from_qr_codes() {
        let link = "otpauth://totp/Ditta:mario%40ditta.it?secret=JBSWY3DPEHPK3PXP&issuer=Ditta".to_string();
        let found = otp_from_qr(&["https://altro.it".into(), link.clone()], "screen").unwrap().unwrap();
        assert_eq!((found.link.as_str(), found.account.as_str(), found.service.as_str()), (link.as_str(), "mario@ditta.it", "Ditta"));
        assert!(otp_from_qr(&[], "screen").is_none());
        assert!(otp_from_qr(&["otpauth-migration://offline?data=abc".into()], "clipboard").unwrap().is_err());
        assert!(otp_from_qr(&["otpauth://hotp/x?secret=JBSWY3DPEHPK3PXP".into()], "screen").unwrap().is_err());
        assert!(otp_from_qr(&["https://altro.it".into()], "screen").unwrap().is_err());
    }

    #[test]
    fn otp_keys_and_links() {
        let s = otp_seed(" jbsw y3dp-ehpk 3pxp ").unwrap();
        assert_eq!((s.key.as_str(), s.digits, s.period, s.algorithm.as_str()), ("JBSWY3DPEHPK3PXP", 6, 30, "SHA1"));
        let s = otp_seed("otpauth://totp/Microsoft%3Aadmin%40ditta.it?secret=JBSWY3DPEHPK3PXP&issuer=Microsoft&digits=8&period=60&algorithm=sha256").unwrap();
        assert_eq!((s.account.as_str(), s.service.as_str(), s.digits, s.period, s.algorithm.as_str()), ("admin@ditta.it", "Microsoft", 8, 60, "SHA256"));
        let s = otp_seed("otpauth://totp/solo?secret=JBSWY3DPEHPK3PXP").unwrap();
        assert_eq!((s.account.as_str(), s.service.as_str()), ("solo", ""));
        assert!(otp_seed("otpauth://hotp/x?secret=JBSWY3DPEHPK3PXP&counter=1").is_err());
        assert!(otp_seed("password1").is_err() && otp_seed("").is_err() && otp_seed("otpauth://totp/x?issuer=y").is_err());
        assert!(otp_seed("otpauth://totp/x?secret=JBSWY3DPEHPK3PXP&digits=7").is_err());
        assert_eq!(percent_decode("a%20b+c%zz%"), "a b c%zz%");
    }

    #[test]
    fn notes_and_fields() {
        assert_eq!(rtf_text("solo testo"), "solo testo");
        let rtf = r"{\rtf1\ansi{\fonttbl{\f0 Calibri;}}{\*\generator Riched20;}\f0 Router: admin\par Porta 8443 caff\'e8\par}";
        assert_eq!(rtf_text(rtf), "Router: admin\nPorta 8443 caff\u{e8}");
        assert_eq!(secret_field("EmailIMAPPassword"), Some("EmailIMAPPassword"));
        assert!(secret_field("a;b").is_none() && secret_field("").is_none() && secret_field("$x").is_none());
    }

    #[test]
    #[ignore]
    /// An OTP code from the first OTP entry of the saved list: only its shape.
    /// `cargo test --lib dvc::tests::otp_code_live -- --ignored --nocapture`
    fn otp_code_live() {
        load_cache();
        let first = INDEX.lock().ok().and_then(|g| g.as_ref().and_then(|i| i.entries.iter().find(|e| e.cred == "OTP").cloned()));
        let Some(e) = first else { println!("nessuna voce OTP nell'elenco"); return };
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        match rt.block_on(otp_of(&e.vault, &e.id)) {
            Ok((_, code, left)) => println!("codice di {} cifre (solo cifre: {}), scade tra {left} s", code.len(), code.chars().all(|c| c.is_ascii_digit())),
            Err(err) => println!("errore: {err}"),
        }
        let note = INDEX.lock().ok().and_then(|g| g.as_ref().and_then(|i| i.entries.iter().find(|e| e.sub == "SecureNote").cloned()));
        if let Some(n) = note {
            match rt.block_on(secret_of(&n.vault, &n.id, None, Some("SecureNote"))) {
                Ok((_, text)) => println!("nota: {} caratteri, rtf rimasto: {}", text.chars().count(), text.contains("\rtf")),
                Err(err) => println!("nota, errore: {err}"),
            }
        }
    }

    #[test]
    #[ignore]
    fn password_window() {
        let got = prompt_once("EasyIsland · prova", "Scrivi una password di prova (non va da nessuna parte)", "utente").unwrap();
        println!("{}", match got { Some(p) => format!("{} caratteri", p.chars().count()), None => "annullata".into() });
    }

    #[test]
    fn like_as_powershell() {
        assert!(like("Lista Password", "lista*"));
        assert!(like("NAS", "n?s"));
        assert!(!like("NAS2", "nas"));
        assert!(like("", "*"));
    }

    #[test]
    fn the_vault_by_id_name_or_alone() {
        let i = index();
        assert_eq!(vault_of(&i, "").unwrap(), V);
        assert_eq!(vault_of(&i, "edoardo").unwrap(), V);
        assert!(vault_of(&i, "altro").is_err());
        assert_eq!(sources_by_id(&i, V, &[format!("{{{C}}}"), E.to_string()]).len(), 1);
    }

    const V: &str = "11111111-1111-4111-8111-111111111111";
    const A: &str = "178c2fda-dab4-4f41-98df-6e3205c0a011";
    const B: &str = "474bcbcf-d507-435b-8c0a-a9e868781910";
    const C: &str = "574bcbcf-d507-435b-8c0a-a9e868781910";
    const D: &str = "674bcbcf-d507-435b-8c0a-a9e868781910";
    const E: &str = "774bcbcf-d507-435b-8c0a-a9e868781910";

    fn index() -> Index {
        let out = format!(r#"{{"vaults":[{{"id":"{V}","name":"Edoardo"}}],"entries":[
            {{"id":"{A}","name":"CLIENTE","kind":"Group","folder":"Easytech","path":"Easytech\\CLIENTE","vault":"{V}"}},
            {{"id":"{B}","name":"Server","kind":"Group","folder":"Easytech\\CLIENTE","path":"Easytech\\CLIENTE\\Server","vault":"{V}"}},
            {{"id":"{C}","name":"Admin","kind":"Credential","folder":"Easytech\\CLIENTE\\Server","user":"admin","cred":"Default","vault":"{V}"}},
            {{"id":"{D}","name":"NAS","kind":"RDPConfigured","folder":"Easytech\\CLIENTE","host":"10.0.0.5","vault":"{V}"}},
            {{"id":"{E}","name":"Lista Password","kind":"Credential","folder":"Easytech\\CLIENTE\\Server","cred":"PasswordList","vault":"{V}"}},
            {{"id":"nope","name":"Rotto","kind":"Credential","vault":"{V}"}}
        ]}}"#);
        let (vaults, entries) = parse_read(&out).unwrap();
        Index { vaults, entries, at: 1, version: INDEX_VERSION, error: None }
    }

    #[test]
    fn the_read_becomes_vaults_and_entries() {
        let i = index();
        assert_eq!(i.vaults.len(), 1);
        assert_eq!(i.entries.len(), 5);
        assert!(parse_read("Connect-HubAccount: …").is_err());
    }

    #[test]
    fn folders_and_entries_of_a_folder() {
        let i = index();
        let root = browse_in(&i, V, "");
        assert_eq!(root.folders.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), vec!["Easytech"]);
        assert_eq!(root.folders[0].count, 3);
        let c = browse_in(&i, V, "easytech/cliente/");
        assert_eq!(c.path, "easytech\\cliente");
        assert_eq!(c.folders.iter().map(|f| (f.name.as_str(), f.count)).collect::<Vec<_>>(), vec![("Server", 2)]);
        assert_eq!(c.entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), vec!["NAS"]);
        assert_eq!(child_of("Easytech", "Easytech2\\X"), None);
        assert_eq!(child_of("Easytech", "Easytech\\CLIENTE\\Server"), Some("CLIENTE".into()));
    }

    #[test]
    fn writing_checks_folder_name_and_sources() {
        let i = index();
        assert_eq!(folder_entry(&i, V, "Easytech\\CLIENTE\\Server").map(|f| f.id), Some(B.to_string()));
        assert!(folder_entry(&i, V, "Easytech\\Altro").is_none());
        assert!(taken(&i, V, "easytech\\cliente\\server", "admin"));
        assert!(!taken(&i, V, "Easytech\\CLIENTE", "Admin"));
        // The list joins credentials, never another list.
        assert_eq!(list_sources(&i, V, "Easytech\\CLIENTE\\Server", false, "Lista Password").iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), vec![C]);
        assert!(list_sources(&i, V, "Easytech\\CLIENTE", false, "x").is_empty());
        assert_eq!(list_sources(&i, V, "Easytech\\CLIENTE", true, "x").len(), 1);
        assert!(clean_name("  ").is_err());
        assert_eq!(clean_name(" Lista\tPassword ").unwrap(), "ListaPassword");
        assert_eq!(find_folders(&i, "cliente", 5), vec![(V.to_string(), "Easytech\\CLIENTE".to_string()), (V.to_string(), "Easytech\\CLIENTE\\Server".to_string())]);
    }

    #[test]
    fn errors_in_words_the_user_can_act_on() {
        assert!(hub_problem("RDM: EASYISLAND_DUPLICATE").contains("Esiste già"));
        assert!(hub_problem("RDM: Response status code does not indicate success: 401 (Unauthorized).").contains("rifiutato"));
        assert_eq!(hub_problem("RDM: qualcosa"), "Devolutions Cloud: qualcosa");
    }
}
