; Replaces an installed Electron version of OpenInventory, up to 0.11 and any later one.
;
; Its installer (electron-builder, one click, per user) filed itself under a GUID made from the app
; id and lives in another folder, so Tauri's installer does not see it. Its own updater also starts
; this installer, with its own command line: `--updated`, `/S` when the app was only closed, and
; `--force-run` when the user chose to restart.

; uuid5(50e065bc-3134-11e6-9bab-38c9862bdaf3, "com.openinventory.app")
!define ELECTRON_KEY "Software\4992a1eb-eb22-553e-9dd4-938504c955f7"
!define ELECTRON_UNINSTALLER "Uninstall OpenInventory.exe"
!define ELECTRON_UPDATE_CACHE "$LOCALAPPDATA\openinventory-updater"
!define ELECTRON_UNINSTALL_ATTEMPTS 5

; An update shows its progress and asks nothing, as the one-click installer did.
!define MUI_CUSTOMFUNCTION_GUIINIT PassiveForElectronUpdate

; Not a page hook: this is the first one that comes after the installer's variables.
!macro NSIS_HOOK_PREFINISHPAGE
  Function PassiveForElectronUpdate
    ${GetOptions} $InstallerArgs "--updated" $R0
    ${IfNot} ${Errors}
      StrCpy $PassiveMode 1
    ${EndIf}
  FunctionEnd
!macroend

!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R1 HKCU "${ELECTRON_KEY}" "InstallLocation"
  ${If} $R1 != ""
  ${AndIf} ${FileExists} "$R1\${ELECTRON_UNINSTALLER}"
    DetailPrint "Removing the previous version"
    ; It deletes its own folder, so a copy of it runs. It closes the app if it is still open. It
    ; leaves the user's data, which it only deletes when told to.
    InitPluginsDir
    CopyFiles /SILENT "$R1\${ELECTRON_UNINSTALLER}" "$PLUGINSDIR\electron-uninstaller.exe"
    StrCpy $R2 0
    ${Do}
      IntOp $R2 $R2 + 1
      ClearErrors
      ExecWait '"$PLUGINSDIR\electron-uninstaller.exe" /S /KEEP_APP_DATA /currentuser _?=$R1' $R3
      ${If} ${Errors}
        StrCpy $R3 1
      ${EndIf}
      ${If} $R3 = 0
        ${ExitDo}
      ${EndIf}
      Sleep 1000
    ${LoopUntil} $R2 >= ${ELECTRON_UNINSTALL_ATTEMPTS}
    ; Installers its updater kept. This one may be running from there, and then stays.
    RMDir /r "${ELECTRON_UPDATE_CACHE}"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${GetOptions} $InstallerArgs "--force-run" $R0
  ${IfNot} ${Errors}
    nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
  ${EndIf}
!macroend
