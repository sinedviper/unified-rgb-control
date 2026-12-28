; The display of the cooler can hang if the app is killed while it sends a
; picture, so it is asked to quit first.
!macro ASK_APP_TO_QUIT
  nsis_tauri_utils::FindProcess "${MAINBINARYNAME}.exe"
  Pop $R0
  ${If} $R0 = 0
  ${AndIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    nsExec::Exec '"$INSTDIR\${MAINBINARYNAME}.exe" --quit'
    Pop $R0
    ${For} $R1 1 32
      nsis_tauri_utils::FindProcess "${MAINBINARYNAME}.exe"
      Pop $R0
      ${If} $R0 <> 0
        ${ExitFor}
      ${EndIf}
      Sleep 250
    ${Next}
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro ASK_APP_TO_QUIT
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro ASK_APP_TO_QUIT
  ${If} $UpdateMode <> 1
    ReadRegStr $R0 HKLM "SYSTEM\CurrentControlSet\Services\UnifiedRgbFanHelper" "ImagePath"
    ${If} $R0 != ""
      ; Windows asks for permission. If it is refused, the service stays.
      ExecShellWait "runas" "$INSTDIR\${MAINBINARYNAME}.exe" "--remove-fan-helper" SW_HIDE
    ${EndIf}
  ${EndIf}
!macroend
