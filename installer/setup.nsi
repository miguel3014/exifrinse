; Per-user installer, no administrator rights. Built by installer/build.ps1.
Unicode true
SetCompressor /SOLID lzma
ManifestDPIAware true
RequestExecutionLevel user

!include "MUI2.nsh"

!define APP "ExifRinse"
!define EXE "exifrinse.exe"
!define AUTHOR "Miguel Milán Isaac (apayuscs)"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP}"

Name "${APP}"
OutFile "..\dist\${APP}-Setup-${VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\${APP}"
InstallDirRegKey HKCU "${KEY}" "InstallLocation"
BrandingText "${APP} ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "${APP} Setup"
VIAddVersionKey "CompanyName" "${AUTHOR}"
VIAddVersionKey "LegalCopyright" "© 2026 ${AUTHOR}"
VIAddVersionKey "FileVersion" "${VERSION}"

!define MUI_ICON "..\assets\icon.ico"
!define MUI_UNICON "..\assets\icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "side.bmp"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; NSIS picks the language of the system; the first one is the fallback.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "Portuguese"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "Italian"

LangString CloseApp ${LANG_ENGLISH} "Close ${APP} to continue."
LangString CloseApp ${LANG_SPANISH} "Cierra ${APP} para continuar."
LangString CloseApp ${LANG_PORTUGUESEBR} "Feche o ${APP} para continuar."
LangString CloseApp ${LANG_PORTUGUESE} "Feche o ${APP} para continuar."
LangString CloseApp ${LANG_FRENCH} "Fermez ${APP} pour continuer."
LangString CloseApp ${LANG_GERMAN} "Schließe ${APP}, um fortzufahren."
LangString CloseApp ${LANG_ITALIAN} "Chiudi ${APP} per continuare."

; Windows locks a running program, so a failed delete means that it is open.
!macro RemoveProgram
  retry:
  ClearErrors
  Delete "$INSTDIR\${EXE}"
  IfErrors 0 removed
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(CloseApp)" /SD IDCANCEL IDRETRY retry
  SetErrorLevel 2
  Abort
  removed:
!macroend

Section
  !insertmacro RemoveProgram
  SetOutPath "$INSTDIR"
  File "..\target\release\${EXE}"
  File "..\LICENSE"
  File "..\NOTICE"
  File "..\THIRD-PARTY-LICENSES.html"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${EXE}"
  CreateShortcut "$DESKTOP\${APP}.lnk" "$INSTDIR\${EXE}"

  WriteRegStr HKCU "${KEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${KEY}" "Publisher" "${AUTHOR}"
  WriteRegStr HKCU "${KEY}" "URLInfoAbout" "https://github.com/miguel3014/exifrinse"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
  SectionGetSize 0 $0
  WriteRegDWORD HKCU "${KEY}" "EstimatedSize" $0
SectionEnd

; Only deletes what was installed: the folder may hold files of the user.
Section "Uninstall"
  !insertmacro RemoveProgram
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE"
  Delete "$INSTDIR\THIRD-PARTY-LICENSES.html"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}.lnk"
  Delete "$DESKTOP\${APP}.lnk"
  DeleteRegKey HKCU "${KEY}"
SectionEnd
