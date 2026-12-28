Unicode true
RequestExecutionLevel user
ManifestDPIAware true
!include "MUI2.nsh"
Name "PaperTrack"
OutFile "..\release\PaperTrack-1.1.0-x64-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\PaperTrack"
SetCompressor /SOLID lzma
!define MUI_ICON "..\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\src-tauri\icons\icon.ico"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\PaperTrack.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"
Section
 SetShellVarContext current
 SetOutPath "$INSTDIR"
 File "..\PaperTrack.exe"
 File "..\LICENSE"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateShortcut "$SMPROGRAMS\PaperTrack.lnk" "$INSTDIR\PaperTrack.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PaperTrack" "DisplayName" "PaperTrack"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PaperTrack" "DisplayVersion" "1.1.0"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PaperTrack" "DisplayIcon" "$INSTDIR\PaperTrack.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PaperTrack" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
 SetShellVarContext current
 Delete "$SMPROGRAMS\PaperTrack.lnk"
 Delete "$INSTDIR\PaperTrack.exe"
 Delete "$INSTDIR\LICENSE"
 Delete "$INSTDIR\Uninstall.exe"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PaperTrack"
 ; Leave all user libraries, preferences and backups in place.
 RMDir "$INSTDIR"
SectionEnd
