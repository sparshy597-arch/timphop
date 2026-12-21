; The dock (timphop.exe) is a bundled sidecar, not the Tauri main binary, so the
; installer stops and starts it itself.
!include "${__FILEDIR__}\taskbar.nsh"
!define TIMPHOP_INSTALLER_DIRECTORY "${__FILEDIR__}"
!include "${__FILEDIR__}\privacy-preferences.nsh"

; Quits the dock, gives the Windows taskbar back and waits for every
; timphop.exe (dock and watchdog) to exit, so its file can be replaced.
!macro TIMPHOP_STOP_DOCK
  ${If} ${FileExists} "$INSTDIR\timphop.exe"
    ExecWait '"$INSTDIR\timphop.exe" --quit'
  ${EndIf}
  StrCpy $TimphopDockStopped 0
  StrCpy $R8 0
  ${Do}
    nsis_tauri_utils::FindProcessCurrentUser "timphop.exe"
    Pop $R9
    ${If} $R9 <> 0
      StrCpy $TimphopDockStopped 1
      ${Break}
    ${EndIf}
    ${If} $R8 >= 50
      ; Still running after 5 s: force it, then verify it really stopped.
      nsis_tauri_utils::KillProcessCurrentUser "timphop.exe"
      Pop $R9
      Sleep 300
      nsis_tauri_utils::FindProcessCurrentUser "timphop.exe"
      Pop $R9
      ${If} $R9 <> 0
        StrCpy $TimphopDockStopped 1
      ${EndIf}
      ${Break}
    ${EndIf}
    Sleep 100
    IntOp $R8 $R8 + 1
  ${Loop}
  StrCpy $TimphopTaskbarRestored 0
  ${If} $TimphopDockStopped = 1
    !insertmacro TIMPHOP_RESTORE_TASKBAR
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro TIMPHOP_STOP_DOCK
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} $TimphopPrivacyOffline = 1
    Push "$APPDATA\Timphop"
    Call TimphopApplyPrivacyPreferences
    ${If} ${Errors}
      Abort "Could not save privacy preferences. Timphop has not been started."
    ${EndIf}
  ${EndIf}
  ; Updates keep whatever the user chose in Settings.
  ${If} $UpdateMode <> 1
    ExecWait '"$INSTDIR\timphop.exe" --autostart on'
  ${EndIf}
  ; Unelevated, even if the installer was run as administrator.
  nsis_tauri_utils::RunAsUser "$INSTDIR\timphop.exe" ""
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro TIMPHOP_STOP_DOCK
  ${If} $TimphopTaskbarRestored <> 1
    SetErrorLevel 2
    Abort "Windows taskbar restoration could not be verified. Uninstall stopped before removing Timphop or recovery data. Retry when Explorer is responding."
  ${EndIf}
  ; Removes the logon task (and an older Run entry), which would otherwise
  ; keep pointing at the deleted timphop.exe. Updates keep it.
  ${If} $UpdateMode <> 1
  ${AndIf} ${FileExists} "$INSTDIR\timphop.exe"
    ExecWait '"$INSTDIR\timphop.exe" --autostart off'
    ; Claude Code would keep calling the deleted file.
    ExecWait '"$INSTDIR\timphop.exe" --remove-claude-hooks'
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    SetShellVarContext current
    ; Never erase a recovery record unless restoration has been confirmed.
    ${If} $TimphopTaskbarRestored = 1
      RmDir /r "$LOCALAPPDATA\Timphop"
    ${EndIf}
    ; Where Timphop remembers that it starts with Windows.
    DeleteRegKey HKCU "Software\Timphop"
    ${If} $DeleteAppDataCheckboxState = 1
      RmDir /r "$APPDATA\Timphop"
    ${EndIf}
  ${EndIf}
!macroend
