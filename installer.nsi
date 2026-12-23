Unicode true
RequestExecutionLevel user
ManifestSupportedOS all
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!define APP "Wanned Christmas"
!define EXE "WannedChristmas.exe"
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\WannedChristmas"
!ifndef BIN
  !define BIN "target\release\WannedChristmas.exe"
!endif
Name "${APP}"
OutFile "Wanned-Christmas-1.3-Setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\Wanned Christmas"
SetCompressor /SOLID lzma
VIProductVersion "1.3.0.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "ProductVersion" "1.3.0"
VIAddVersionKey "FileVersion" "1.3.0"
VIAddVersionKey "LegalCopyright" "Wanned"
VIAddVersionKey "FileDescription" "Wanned Christmas 1.3 • Windows x64 Setup"
!define MUI_ICON "assets\star.ico"
!define MUI_UNICON "assets\star.ico"
!define MUI_WELCOMEPAGE_TITLE "Wanned Christmas 1.3"
!define MUI_WELCOMEPAGE_TEXT "$(WelcomeText)"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "$(LaunchText)"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"
LangString WelcomeText ${LANG_ENGLISH} "Holiday decorations for Windows.$\r$\n$\r$\nThe app will be installed for your account in$\r$\n$INSTDIR$\r$\n$\r$\nYou can enable startup in System. Your settings are kept when you update or uninstall."
LangString WelcomeText ${LANG_RUSSIAN} "Новогоднее оформление для Windows.$\r$\n$\r$\nПрограмма установится для текущего пользователя в папку$\r$\n$INSTDIR$\r$\n$\r$\nАвтозапуск можно включить в разделе «Система». Настройки сохранятся при обновлении и удалении программы."
LangString LaunchText ${LANG_ENGLISH} "Launch Wanned Christmas"
LangString LaunchText ${LANG_RUSSIAN} "Запустить Wanned Christmas"
LangString CloseText ${LANG_ENGLISH} "Right-click W in the notification area, choose Exit, then select Retry."
LangString CloseText ${LANG_RUSSIAN} "Закройте Wanned Christmas через значок W в трее → «Выход» и нажмите «Повторить»."
LangString VersionText ${LANG_ENGLISH} "Requires Windows 10 version 1703 or later, x64."
LangString VersionText ${LANG_RUSSIAN} "Нужна 64-разрядная Windows 10 версии 1703 или новее."
LangString Shortcut ${LANG_ENGLISH} "Desktop shortcut"
LangString Shortcut ${LANG_RUSSIAN} "Ярлык на рабочем столе"
LangString CoreText ${LANG_ENGLISH} "Application, help files and Start menu shortcut."
LangString CoreText ${LANG_RUSSIAN} "Программа, справка и ярлык в меню «Пуск»."
LangString DesktopText ${LANG_ENGLISH} "Create a desktop shortcut for the current user."
LangString DesktopText ${LANG_RUSSIAN} "Добавить ярлык для текущего пользователя."

!macro SelectLanguage
  System::Call 'kernel32::GetUserDefaultUILanguage() i.r0'
  IntOp $0 $0 & 0x3ff
  StrCpy $LANGUAGE ${LANG_ENGLISH}
  ${If} $0 = 25
  ${OrIf} $0 = 35
    StrCpy $LANGUAGE ${LANG_RUSSIAN}
  ${EndIf}
!macroend

!macro CheckRunning
  retry:
  FindWindow $0 "WannedChristmas.Overlay.1"
  StrCmp $0 0 done
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(CloseText)" /SD IDCANCEL IDRETRY retry
  SetErrorLevel 2
  Abort
  done:
!macroend
Function .onInit
  !insertmacro SelectLanguage
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastBuild} 15063
    MessageBox MB_ICONSTOP|MB_OK "$(VersionText)" /SD IDOK
    SetErrorLevel 3
    Abort
  ${EndIf}
  SetShellVarContext current
  SetRegView 64
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Wanned Christmas"
  !insertmacro CheckRunning
FunctionEnd
Function un.onInit
  !insertmacro SelectLanguage
  SetShellVarContext current
  SetRegView 64
  !insertmacro CheckRunning
FunctionEnd

Section "Wanned Christmas" core
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "/oname=${EXE}" "${BIN}"
  File "README-RU.txt"
  File "README-EN.txt"
  File "ThirdParty.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Wanned Christmas.lnk" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${ARP}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${ARP}" "Publisher" "Wanned"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "1.3.0"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${ARP}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
  SectionGetSize ${core} $0
  WriteRegDWORD HKCU "${ARP}" "EstimatedSize" $0
SectionEnd
Section /o "$(Shortcut)" desktop
  CreateShortcut "$DESKTOP\Wanned Christmas.lnk" "$INSTDIR\${EXE}"
  WriteRegDWORD HKCU "${ARP}" "DesktopShortcut" 1
SectionEnd
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${core} "$(CoreText)"
  !insertmacro MUI_DESCRIPTION_TEXT ${desktop} "$(DesktopText)"
!insertmacro MUI_FUNCTION_DESCRIPTION_END
Section "Uninstall"
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "WannedChristmas"
  StrCmp $0 '"$INSTDIR\${EXE}" --tray' 0 +2
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "WannedChristmas"
  ReadRegDWORD $0 HKCU "${ARP}" "DesktopShortcut"
  StrCmp $0 1 0 +2
  Delete "$DESKTOP\Wanned Christmas.lnk"
  Delete "$SMPROGRAMS\Wanned Christmas.lnk"
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\README-RU.txt"
  Delete "$INSTDIR\README-EN.txt"
  Delete "$INSTDIR\ThirdParty.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${ARP}"
SectionEnd
