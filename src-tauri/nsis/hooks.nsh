; Uninstall hooks for the NSIS installer.
;
; The app stages easyisland-hook.exe into %LOCALAPPDATA%\EasyIsland\bin at launch, so the
; installer never recorded it and the default uninstaller leaves it behind. The
; inbox and the log live in the same place and are ours too.
;
; Claude Code's own settings.json is deliberately NOT touched here: it belongs to
; the user, it may contain hooks from other tools, and rewriting somebody's
; config from an uninstaller with no diff and no consent is exactly what the rest
; of this app goes out of its way not to do. A relay that is gone exits 0 without
; printing anything, so a leftover entry costs nothing beyond a dead path.

!macro NSIS_HOOK_PREUNINSTALL
  ; The Windows taskbar back, if EasyIsland hid it (taskbar_hide.rs).
  ExecWait '"$INSTDIR\easyisland.exe" --ripristina-barra'
  ; «EasyIsland» out of Explorer's right-click menu (shell_menu.rs). The certificate
  ; stays in Trusted People: taking it out needs the administrator again.
  nsExec::Exec 'powershell.exe -NoProfile -NonInteractive -Command "Get-AppxPackage -Name EasyIsland.ShellMenu | Remove-AppxPackage"'
  RMDir /r "$LOCALAPPDATA\EasyIsland\bin"
  RMDir /r "$LOCALAPPDATA\EasyIsland\inbox"
  Delete "$LOCALAPPDATA\EasyIsland\easyisland.log"
  ; The Start menu folder with the integrations (startmenu.rs) and their icons.
  RMDir /r "$SMPROGRAMS\EasyIsland"
  RMDir /r "$LOCALAPPDATA\EasyIsland\start"
  Delete "$LOCALAPPDATA\EasyIsland\start-menu.json"
!macroend
