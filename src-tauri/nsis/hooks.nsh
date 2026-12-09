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

;
; Before an update: easyisland_shell.dll (the right-click menu, shell_menu.rs) is
; loaded by File Explorer, so it cannot be overwritten («Errore nell'apertura del
; file per la scrittura», 9 Dec 2026). A DLL in use can still be renamed: the old
; one moves aside and the new one is written; Explorer takes it at its next start.
; The copies moved aside go at the next update, once Explorer let them go.

!macro NSIS_HOOK_PREINSTALL
  Delete "$INSTDIR\easyisland_shell.old*.dll"
  IfFileExists "$INSTDIR\easyisland_shell.dll" 0 shell_dll_done
  StrCpy $R9 1
  shell_dll_name:
    IfFileExists "$INSTDIR\easyisland_shell.old$R9.dll" 0 shell_dll_move
    IntOp $R9 $R9 + 1
    IntCmp $R9 50 shell_dll_done shell_dll_name shell_dll_done
  shell_dll_move:
    ClearErrors
    Delete "$INSTDIR\easyisland_shell.dll"
    IfErrors 0 shell_dll_done
    Rename "$INSTDIR\easyisland_shell.dll" "$INSTDIR\easyisland_shell.old$R9.dll"
  shell_dll_done:
!macroend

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
