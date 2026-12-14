<#
.SYNOPSIS
  Misura memoria e processore di EasyIsland (con i processi di WebView2) in uno scenario.

.DESCRIPTION
  Somma l'albero dei processi di easyisland.exe (msedgewebview2.exe compresi) e campiona
  una volta al secondo per -Seconds secondi. Contano solo EasyIsland e WebView2: i programmi
  avviati dall'app (Claude Code, opencode, comandi della chat) restano fuori, a meno di -All.
  Campiona: working set privato, private bytes e CPU
  (percentuale di tutto il PC, come Gestione attività). Con -Save aggiunge una riga
  datata a docs/consumi.md. Solo lettura: non tocca l'app né le impostazioni.

  Prepara lo scenario prima di lanciarlo (isola ritirata, aperta, Launcher nascosto…)
  e non toccare il PC durante la misura.

.EXAMPLE
  .\scripts\consumi.ps1 -Scenario "isola ritirata" -Seconds 60 -Save
#>
param(
  [string]$Scenario = 'riposo',
  [ValidateRange(5, 3600)][int]$Seconds = 30,
  [string]$Process = 'easyisland',
  [switch]$All,
  [switch]$Save
)
$ErrorActionPreference = 'Stop'

$root = Get-Process -Name $Process -ErrorAction SilentlyContinue | Sort-Object StartTime | Select-Object -First 1
if (-not $root) {
  Write-Host "EasyIsland non è in esecuzione ($Process.exe)." -ForegroundColor Red
  exit 1
}
$cores = [Environment]::ProcessorCount

# The root and its descendants (WebView2 is started by the app). Without -All the walk
# goes only through EasyIsland's own processes and WebView2: an agent or a command
# started from the chat is not EasyIsland's cost.
function Get-TreeIds([int]$RootId) {
  $all = @(Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId, Name |
      Where-Object { $All -or $_.Name -match '^(easyisland|msedgewebview2)' })
  $ids = [System.Collections.Generic.HashSet[int]]::new()
  [void]$ids.Add($RootId)
  do {
    $added = 0
    foreach ($p in $all) {
      if ($ids.Contains([int]$p.ParentProcessId) -and $ids.Add([int]$p.ProcessId)) { $added++ }
    }
  } while ($added -gt 0)
  return , $ids
}

function Get-Sample([System.Collections.Generic.HashSet[int]]$Ids) {
  $procs = @(Get-Process -Id ([int[]]$Ids) -ErrorAction SilentlyContinue)
  $ws = @{}
  foreach ($c in Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Property IDProcess, WorkingSetPrivate) {
    if ($Ids.Contains([int]$c.IDProcess)) { $ws[[int]$c.IDProcess] = [double]$c.WorkingSetPrivate }
  }
  $cpu = @{}
  foreach ($p in $procs) { try { $cpu[$p.Id] = $p.TotalProcessorTime.TotalMilliseconds } catch { } }
  [pscustomobject]@{
    Time    = [DateTime]::UtcNow
    Count   = $procs.Count
    Private = ($procs | Measure-Object PrivateMemorySize64 -Sum).Sum
    WsPriv  = ($ws.Values | Measure-Object -Sum).Sum
    Cpu     = $cpu
    Names   = $procs | Group-Object ProcessName | ForEach-Object { "$($_.Name) x$($_.Count)" }
  }
}

Write-Host "Misuro '$Scenario' per $Seconds s (PID $($root.Id), $cores processori logici). Non toccare il PC."
$prev = Get-Sample (Get-TreeIds $root.Id)
$rows = [System.Collections.Generic.List[object]]::new()
for ($i = 1; $i -le $Seconds; $i++) {
  Start-Sleep -Seconds 1
  if ($root.HasExited) { Write-Host "EasyIsland si è chiuso durante la misura." -ForegroundColor Red; exit 1 }
  $now = Get-Sample (Get-TreeIds $root.Id)
  $elapsed = ($now.Time - $prev.Time).TotalMilliseconds
  $used = 0.0
  foreach ($id in $now.Cpu.Keys) {
    if ($prev.Cpu.ContainsKey($id)) { $used += [math]::Max(0, $now.Cpu[$id] - $prev.Cpu[$id]) }
  }
  $rows.Add([pscustomobject]@{
      Cpu     = if ($elapsed -gt 0) { 100 * $used / ($elapsed * $cores) } else { 0 }
      WsPriv  = $now.WsPriv / 1MB
      Private = $now.Private / 1MB
      Count   = $now.Count
    })
  Write-Progress -Activity "Consumi di EasyIsland" -Status "$i / $Seconds s" -PercentComplete (100 * $i / $Seconds)
  $prev = $now
}
Write-Progress -Activity "Consumi di EasyIsland" -Completed

$version = '?'
try { $version = (Get-Item $root.Path).VersionInfo.ProductVersion } catch { }
$r = [ordered]@{
  'Data'                      = (Get-Date -Format 'yyyy-MM-dd HH:mm')
  'Versione'                  = $version
  'Scenario'                  = $Scenario
  'Secondi'                   = $Seconds
  'Processi'                  = ($rows | Measure-Object Count -Maximum).Maximum
  'WS privato medio (MB)'     = [math]::Round(($rows | Measure-Object WsPriv -Average).Average, 1)
  'WS privato picco (MB)'     = [math]::Round(($rows | Measure-Object WsPriv -Maximum).Maximum, 1)
  'Private bytes medi (MB)'   = [math]::Round(($rows | Measure-Object Private -Average).Average, 1)
  'CPU media (%)'             = [math]::Round(($rows | Measure-Object Cpu -Average).Average, 2)
  'CPU picco (%)'             = [math]::Round(($rows | Measure-Object Cpu -Maximum).Maximum, 2)
}
[pscustomobject]$r | Format-List
Write-Host ("Processi: " + ($prev.Names -join ', '))

if ($Save) {
  $file = Join-Path $PSScriptRoot '..\docs\consumi.md'
  if (-not (Test-Path $file)) {
    $head = @(
      '# Consumi misurati'
      ''
      'Righe aggiunte da `scripts/consumi.ps1 -Save` (albero di easyisland.exe con WebView2; CPU in % di tutto il PC).'
      ''
      '| ' + ($r.Keys -join ' | ') + ' |'
      '|' + (($r.Keys | ForEach-Object { '---' }) -join '|') + '|'
    )
    Set-Content -Path $file -Value $head -Encoding UTF8
  }
  Add-Content -Path $file -Value ('| ' + ($r.Values -join ' | ') + ' |') -Encoding UTF8
  Write-Host "Riga aggiunta a $((Resolve-Path $file).Path)"
}
