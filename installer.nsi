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
OutFile "Wanned-Christmas-1.1-Setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\Wanned Christmas"
SetCompressor /SOLID lzma
VIProductVersion "1.1.0.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "ProductVersion" "1.1.0"
VIAddVersionKey "FileVersion" "1.1.0"
VIAddVersionKey "LegalCopyright" "Wanned"
VIAddVersionKey "FileDescription" "Wanned Christmas 1.1 • Установка для Windows x64"
!define MUI_ICON "assets\star.ico"
!define MUI_UNICON "assets\star.ico"
!define MUI_WELCOMEPAGE_TITLE "Wanned Christmas 1.1"
!define MUI_WELCOMEPAGE_TEXT "Новогоднее оформление для Windows.$\r$\n$\r$\nПрограмма установится для текущего пользователя в папку$\r$\n$INSTDIR$\r$\n$\r$\nАвтозапуск можно включить в разделе «Система». Настройки сохранятся при обновлении и удалении программы."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Запустить Wanned Christmas"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Russian"

!macro CheckRunning
  retry:
  FindWindow $0 "WannedChristmas.Overlay.1"
  StrCmp $0 0 done
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Закройте Wanned Christmas через значок W в трее → «Выход» и нажмите «Повторить»." /SD IDCANCEL IDRETRY retry
  SetErrorLevel 2
  Abort
  done:
!macroend
Function .onInit
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastBuild} 15063
    MessageBox MB_ICONSTOP|MB_OK "Нужна 64-разрядная Windows 10 версии 1703 или новее." /SD IDOK
    SetErrorLevel 3
    Abort
  ${EndIf}
  SetShellVarContext current
  SetRegView 64
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Wanned Christmas"
  !insertmacro CheckRunning
FunctionEnd
Function un.onInit
  SetShellVarContext current
  SetRegView 64
  !insertmacro CheckRunning
FunctionEnd

Section "Wanned Christmas" core
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "/oname=${EXE}" "${BIN}"
  File "README-RU.txt"
  File "ThirdParty.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Wanned Christmas.lnk" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${ARP}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${ARP}" "Publisher" "Wanned"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "1.1.0"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${ARP}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
  SectionGetSize ${core} $0
  WriteRegDWORD HKCU "${ARP}" "EstimatedSize" $0
SectionEnd
Section /o "Ярлык на рабочем столе" desktop
  CreateShortcut "$DESKTOP\Wanned Christmas.lnk" "$INSTDIR\${EXE}"
  WriteRegDWORD HKCU "${ARP}" "DesktopShortcut" 1
SectionEnd
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${core} "Программа, справка и ярлык в меню «Пуск»."
  !insertmacro MUI_DESCRIPTION_TEXT ${desktop} "Добавить ярлык для текущего пользователя."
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
  Delete "$INSTDIR\ThirdParty.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${ARP}"
SectionEnd
