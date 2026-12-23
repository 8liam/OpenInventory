; The Windows installer: one click, for the current user, x64.
;
;   makensis -DVERSION=1.2.3 -DPROGRAM=<exe> -DNOTICES=<folder of notices.sh> -DOUTPUT=<exe> installer.nsi
;
; It takes the place of the installer electron-builder made for the Electron app. It uses the same
; folder, registry keys, file names and shortcuts, so Windows sees another version of the same app. It
; takes the same arguments, because electron-updater in the installed apps starts it:
;
;   --updated     an update: asks nothing and gives the app time to end
;   /S            shows nothing, and starts the app only with --force-run
;   --force-run   starts the app afterwards
;
; The uninstaller takes the arguments of electron-builder's too (/S, --updated, --keep-shortcuts, and
; /KEEP_APP_DATA, which is always so). An Electron installer can therefore replace this app again.

Unicode true
ManifestDPIAware true
ManifestSupportedOS Win10
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include LogicLib.nsh
!include FileFunc.nsh
!include x64.nsh
!include MUI2.nsh

!define NAME "OpenInventory"
!define PROGRAM_FILE "${NAME}.exe"
!define UNINSTALLER_FILE "Uninstall ${NAME}.exe"
; uuid5(50e065bc-3134-11e6-9bab-38c9862bdaf3, "com.openinventory.app"), as electron-builder makes it.
!define GUID "4992a1eb-eb22-553e-9dd4-938504c955f7"
!define INSTALL_KEY "Software\${GUID}"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${GUID}"
!define DEFAULT_FOLDER "$LOCALAPPDATA\Programs\openinventory"
; What electron-updater and this app download into.
!define UPDATE_CACHE "$LOCALAPPDATA\openinventory-updater"

; Seconds after which a running app is asked to close, ended by force, and given up on. An app that is
; being updated is closing already and may still have to finish something.
!define ASK_AFTER 0
!define ASK_AFTER_UPDATE 30
!define FORCE_AFTER 20
!define GIVE_UP_AFTER 30
!define UNINSTALL_ATTEMPTS 5
!define ERROR_ALREADY_EXISTS 183
!define SM_SHUTTINGDOWN 0x2000

Name "${NAME}"
OutFile "${OUTPUT}"
BrandingText "${NAME} ${VERSION}"
ShowInstDetails nevershow
ShowUninstDetails nevershow
AutoCloseWindow true

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${NAME}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "${NAME}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "8liam"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 8liam"

!define MUI_ICON "../icons/icon.ico"
!define MUI_UNICON "../icons/icon.ico"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Var isUpdate
Var isForceRun
Var keepsShortcuts

!macro ReadFlag FLAG VARIABLE
  ClearErrors
  ${GetOptions} $R9 "${FLAG}" $R8
  ${If} ${Errors}
    StrCpy ${VARIABLE} 0
  ${Else}
    StrCpy ${VARIABLE} 1
  ${EndIf}
!macroend

!macro Fail MESSAGE
  MessageBox MB_OK|MB_ICONSTOP "${MESSAGE}" /SD IDOK
  SetErrorLevel 2
  Quit
!macroend

; Waits until nothing runs from the folder any more. A program that runs cannot be opened for writing.
!macro WaitForApp PREFIX
Function ${PREFIX}WaitForApp
  ${If} $isUpdate = 1
    StrCpy $R1 ${ASK_AFTER_UPDATE}
  ${Else}
    StrCpy $R1 ${ASK_AFTER}
  ${EndIf}
  IntOp $R2 $R1 + ${FORCE_AFTER}
  IntOp $R3 $R1 + ${GIVE_UP_AFTER}
  StrCpy $R0 0
  ${Do}
    ${IfNot} ${FileExists} "$INSTDIR\${PROGRAM_FILE}"
      Return
    ${EndIf}
    ClearErrors
    FileOpen $R4 "$INSTDIR\${PROGRAM_FILE}" a
    ${IfNot} ${Errors}
      FileClose $R4
      Return
    ${EndIf}
    ${If} $R0 = $R1
      ${If} $isUpdate = 0
        MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "${NAME} is running. Click OK to close it." /SD IDOK IDOK close
        SetErrorLevel 1
        Quit
        close:
      ${EndIf}
      nsExec::Exec '"$SYSDIR\cmd.exe" /C taskkill /IM "${PROGRAM_FILE}" /FI "USERNAME eq %USERNAME%"'
      Pop $R4
    ${ElseIf} $R0 = $R2
      nsExec::Exec '"$SYSDIR\cmd.exe" /C taskkill /F /IM "${PROGRAM_FILE}" /FI "USERNAME eq %USERNAME%"'
      Pop $R4
    ${ElseIf} $R0 = $R3
      !insertmacro Fail "${NAME} cannot be closed. Close it and try again."
    ${EndIf}
    Sleep 1000
    IntOp $R0 $R0 + 1
  ${Loop}
FunctionEnd
!macroend
!insertmacro WaitForApp ""
!insertmacro WaitForApp "un."

Function .onInit
  ${IfNot} ${RunningX64}
    !insertmacro Fail "${NAME} needs a 64-bit version of Windows."
  ${EndIf}
  SetRegView 64

  ; One installer at a time, an Electron one included.
  System::Call 'kernel32::CreateMutex(p 0, i 1, t "${GUID}") ?e'
  Pop $0
  ${If} $0 = ${ERROR_ALREADY_EXISTS}
    SetErrorLevel 1
    Quit
  ${EndIf}

  ${GetParameters} $R9
  !insertmacro ReadFlag "--updated" $isUpdate
  !insertmacro ReadFlag "--force-run" $isForceRun

  ; /D= on the command line comes first.
  ${If} $INSTDIR == ""
    ReadRegStr $INSTDIR HKCU "${INSTALL_KEY}" "InstallLocation"
  ${EndIf}
  ${If} $INSTDIR == ""
    StrCpy $INSTDIR "${DEFAULT_FOLDER}"
  ${EndIf}
FunctionEnd

; The version that is there removes itself, whether it is an Electron one or one of ours. It keeps
; the user's data. When it fails it has put everything back, and nothing is installed.
Function RemoveOldVersion
  StrCpy $keepsShortcuts 0
  ReadRegStr $R0 HKCU "${UNINSTALL_KEY}" "UninstallString"
  ${If} $R0 == ""
  ${OrIfNot} ${FileExists} "$INSTDIR\${UNINSTALLER_FILE}"
    Return
  ${EndIf}
  StrCpy $R1 "/S /KEEP_APP_DATA /currentuser"
  ; Shortcuts stay as they are, also when the user has deleted them or pinned one to the taskbar.
  ReadRegStr $R2 HKCU "${INSTALL_KEY}" "KeepShortcuts"
  ${If} $R2 == "true"
  ${AndIf} ${FileExists} "$INSTDIR\${PROGRAM_FILE}"
    StrCpy $keepsShortcuts 1
    StrCpy $R1 "$R1 --keep-shortcuts"
  ${EndIf}
  ; It deletes the folder it is in, so a copy runs.
  CopyFiles /SILENT "$INSTDIR\${UNINSTALLER_FILE}" "$PLUGINSDIR\old-uninstaller.exe"
  StrCpy $R3 0
  ${Do}
    ClearErrors
    ExecWait '"$PLUGINSDIR\old-uninstaller.exe" $R1 --updated _?=$INSTDIR' $R4
    ${IfNot} ${Errors}
    ${AndIf} $R4 = 0
      Return
    ${EndIf}
    IntOp $R3 $R3 + 1
    ${If} $R3 = ${UNINSTALL_ATTEMPTS}
      RMDir /r "$INSTDIR.new"
      !insertmacro Fail "The old version of ${NAME} could not be removed. Restart Windows and try again."
    ${EndIf}
    Sleep 1000
  ${Loop}
FunctionEnd

Section
  InitPluginsDir
  Call WaitForApp

  ; Unpacked beside the old version first, so there is only a moment without an app.
  RMDir /r "$INSTDIR.new"
  ClearErrors
  SetOutPath "$INSTDIR.new"
  File "/oname=${PROGRAM_FILE}" "${PROGRAM}"
  File /r "${NOTICES}/*"
  WriteUninstaller "$INSTDIR.new\${UNINSTALLER_FILE}"
  SetOutPath "$TEMP"
  ${If} ${Errors}
    RMDir /r "$INSTDIR.new"
    !insertmacro Fail "${NAME} could not be unpacked. Is the disk full?"
  ${EndIf}

  ; An app that ends because Windows does starts its update too. Windows would stop it half way.
  System::Call 'user32::GetSystemMetrics(i ${SM_SHUTTINGDOWN}) i .r0'
  ${If} $0 <> 0
    RMDir /r "$INSTDIR.new"
    SetErrorLevel 1
    Quit
  ${EndIf}

  Call RemoveOldVersion

  RMDir "$INSTDIR"
  ClearErrors
  Rename "$INSTDIR.new" "$INSTDIR"
  ${If} ${Errors}
    ; Something of the user's is in the folder, or a program has it open.
    ClearErrors
    CreateDirectory "$INSTDIR"
    CopyFiles /SILENT "$INSTDIR.new\*.*" "$INSTDIR"
    ${If} ${Errors}
      !insertmacro Fail "${NAME} could not be installed in $INSTDIR."
    ${EndIf}
    RMDir /r "$INSTDIR.new"
  ${EndIf}

  WriteRegStr HKCU "${INSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${INSTALL_KEY}" "KeepShortcuts" "true"
  WriteRegStr HKCU "${INSTALL_KEY}" "ShortcutName" "${NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${NAME} ${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${PROGRAM_FILE},0"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "8liam"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\${UNINSTALLER_FILE}" /currentuser'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\${UNINSTALLER_FILE}" /currentuser /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0

  ; A shortcut starts the app in the folder that is the current one now.
  SetOutPath "$INSTDIR"
  ${If} $keepsShortcuts = 0
    CreateShortcut "$SMPROGRAMS\${NAME}.lnk" "$INSTDIR\${PROGRAM_FILE}"
    CreateShortcut "$DESKTOP\${NAME}.lnk" "$INSTDIR\${PROGRAM_FILE}"
  ${EndIf}
  ${RefreshShellIcons}

  ${If} ${Silent}
  ${AndIf} $isForceRun = 0
    Return
  ${EndIf}
  HideWindow
  ; The shortcut has the identity the taskbar knows a pinned app by.
  ${If} ${FileExists} "$SMPROGRAMS\${NAME}.lnk"
    ExecShell "open" "$SMPROGRAMS\${NAME}.lnk"
  ${Else}
    ExecShell "open" "$INSTDIR\${PROGRAM_FILE}"
  ${EndIf}
SectionEnd

Function un.onInit
  SetRegView 64
  ${GetParameters} $R9
  !insertmacro ReadFlag "--updated" $isUpdate
  !insertmacro ReadFlag "--keep-shortcuts" $keepsShortcuts
  MessageBox MB_OKCANCEL|MB_ICONQUESTION "Remove ${NAME}? Your data stays on this computer." /SD IDOK IDOK remove
  SetErrorLevel 1
  Quit
  remove:
FunctionEnd

Section "Uninstall"
  Call un.WaitForApp
  SetOutPath "$TEMP"

  ; Only what the installer has put there: the folder can be any the user has chosen.
  ClearErrors
  Delete "$INSTDIR\${PROGRAM_FILE}"
  ${If} ${Errors}
    !insertmacro Fail "${NAME} could not be removed. Close it and try again."
  ${EndIf}
  Delete "$INSTDIR\CREDITS.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE"
  RMDir /r "$INSTDIR\licenses"
  Delete "$INSTDIR\${UNINSTALLER_FILE}"
  RMDir "$INSTDIR"

  ${If} $keepsShortcuts = 0
    Delete "$SMPROGRAMS\${NAME}.lnk"
    Delete "$DESKTOP\${NAME}.lnk"
  ${EndIf}
  ${If} $isUpdate = 0
    RMDir /r "${UPDATE_CACHE}"
  ${EndIf}
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${INSTALL_KEY}"
  ${RefreshShellIcons}
  SetErrorLevel 0
SectionEnd
