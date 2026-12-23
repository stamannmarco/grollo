; Grollo-Installer (NSIS 3, Unicode). Installiert App und Addon in einem Rutsch, ohne Downloads.
; Bauen: makensis /DVERSION=0.10.0 /DSRC=<Ordner mit grollo.exe, data, addon, Texten> /DOUT=<Ausgabeordner> grollo.nsi
; pack.ps1 und der Release-Workflow rufen das automatisch auf.

Unicode true
SetCompressor /SOLID lzma
ManifestDPIAware true

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!ifndef SRC
  !error "SRC fehlt: /DSRC=<Ordner mit dem fertigen Paket>"
!endif
!ifndef OUT
  !define OUT "."
!endif

!define APP "Grollo"
!define PUBLISHER "Grollo"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Grollo"
!define APP_KEY "Software\Grollo"

Name "${APP} ${VERSION}"
OutFile "${OUT}\Grollo-Setup-${VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\Grollo"
InstallDirRegKey HKCU "${APP_KEY}" "InstallDir"
; ohne Administratorrechte: Programm im Benutzerprofil, Addon im WoW-Ordner
RequestExecutionLevel user
BrandingText "${APP} ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=0 "ProductName" "${APP}"
VIAddVersionKey /LANG=0 "FileDescription" "${APP} Setup"
VIAddVersionKey /LANG=0 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=0 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=0 "LegalCopyright" "MIT License"

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "nsDialogs.nsh"
!include "FileFunc.nsh"
!include "TextFunc.nsh"
!include "WordFunc.nsh"

; Symbol und Seitenbild liegen im Repo (nicht im Paket)
!define ASSETS "${__FILEDIR__}"
!define MUI_ICON "${ASSETS}/../app/assets/grollo.ico"
!define MUI_UNICON "${ASSETS}/../app/assets/grollo.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEFINISHPAGE_BITMAP "${ASSETS}/installer-side.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "${ASSETS}/installer-side.bmp"

Var WowDir
Var WowEdit
Var WowState
Var DesktopBox
Var WantDesktop

; ---------------------------------------------------------------- Seiten
!define MUI_WELCOMEPAGE_TEXT "$(TxtWelcome)"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${SRC}\LICENSE.txt"
Page custom WowPage WowPageLeave
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\grollo.exe"
!define MUI_FINISHPAGE_RUN_TEXT "$(TxtRun)"
!define MUI_FINISHPAGE_TEXT "$(TxtFinish)"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "English"

; ---------------------------------------------------------------- Texte
LangString TxtWelcome ${LANG_GERMAN} "Grollo ist eine Begleit-App für WoW Forever: dein Charakter in 3D, Hinweise, Talentplan, Upgrades, Quests mit Karte und mehr.$\r$\n$\r$\nDieses Setup installiert die App und das Grollo-Addon in einem Rutsch. Dafür brauchst du nur deinen WoW-Ordner.$\r$\n$\r$\nGrollo liest deine Spieldaten nur und verändert keine Spieldateien."
LangString TxtWelcome ${LANG_ENGLISH} "Grollo is a companion app for WoW Forever: your character in 3D, hints, a talent plan, upgrades, quests with a map and more.$\r$\n$\r$\nThis setup installs the app and the Grollo addon in one go. All it needs is your WoW folder.$\r$\n$\r$\nGrollo only reads your game data and never changes game files."
LangString TxtWowTitle ${LANG_GERMAN} "WoW-Ordner"
LangString TxtWowTitle ${LANG_ENGLISH} "WoW folder"
LangString TxtWowSub ${LANG_GERMAN} "Wo ist World of Warcraft installiert?"
LangString TxtWowSub ${LANG_ENGLISH} "Where is World of Warcraft installed?"
LangString TxtWowInfo ${LANG_GERMAN} "Wähle den Ordner, in dem der Unterordner _forever_ liegt (z. B. C:\Program Files (x86)\World of Warcraft). Das Addon kommt nach _forever_\Interface\AddOns\Grollo."
LangString TxtWowInfo ${LANG_ENGLISH} "Choose the folder that contains the _forever_ subfolder (e.g. C:\Program Files (x86)\World of Warcraft). The addon goes to _forever_\Interface\AddOns\Grollo."
LangString TxtBrowse ${LANG_GERMAN} "Durchsuchen …"
LangString TxtBrowse ${LANG_ENGLISH} "Browse …"
LangString TxtFound ${LANG_GERMAN} "✓ WoW Forever gefunden"
LangString TxtFound ${LANG_ENGLISH} "✓ WoW Forever found"
LangString TxtNotFound ${LANG_GERMAN} "In diesem Ordner fehlt der Unterordner _forever_."
LangString TxtNotFound ${LANG_ENGLISH} "This folder has no _forever_ subfolder."
LangString TxtAskSkip ${LANG_GERMAN} "Im gewählten Ordner fehlt _forever_. Ohne den richtigen WoW-Ordner wird das Addon nicht installiert (das geht später auch in der App).$\r$\n$\r$\nTrotzdem weiter?"
LangString TxtAskSkip ${LANG_ENGLISH} "The chosen folder has no _forever_. Without the right WoW folder the addon is not installed (you can do that later in the app).$\r$\n$\r$\nContinue anyway?"
LangString TxtDesktop ${LANG_GERMAN} "Verknüpfung auf dem Desktop"
LangString TxtDesktop ${LANG_ENGLISH} "Desktop shortcut"
LangString TxtAddonFail ${LANG_GERMAN} "Das Addon konnte nicht in den WoW-Ordner kopiert werden (keine Schreibrechte?). Du kannst es später in der App über „Installieren“ nachholen oder das Setup als Administrator starten."
LangString TxtAddonFail ${LANG_ENGLISH} "The addon could not be copied into the WoW folder (no write access?). You can do it later in the app via Install, or run the setup as administrator."
LangString TxtRun ${LANG_GERMAN} "Grollo jetzt starten"
LangString TxtRun ${LANG_ENGLISH} "Start Grollo now"
LangString TxtFinish ${LANG_GERMAN} "Fertig. Im Spiel einmal einloggen und auf den Grollo-Button an der Minimap klicken, dann hat die App deine Daten.$\r$\n$\r$\nLief WoW während der Installation, erkennt das Spiel ein neues Addon erst nach einem Neustart."
LangString TxtFinish ${LANG_ENGLISH} "Done. Log in once and click the Grollo minimap button, then the app has your data.$\r$\n$\r$\nIf WoW was running during setup, the game only picks up a new addon after a restart."
LangString TxtUnData ${LANG_GERMAN} "Auch deine Grollo-Daten löschen (Einstellungen, Verlauf, Talentpläne)?"
LangString TxtUnData ${LANG_ENGLISH} "Also delete your Grollo data (settings, history, talent plans)?"
LangString TxtUnAddon ${LANG_GERMAN} "Auch das Grollo-Addon aus WoW entfernen?"
LangString TxtUnAddon ${LANG_ENGLISH} "Also remove the Grollo addon from WoW?"
LangString TxtRunning ${LANG_GERMAN} "Grollo läuft noch. Bitte das Grollo-Fenster schließen und dann auf Wiederholen klicken."
LangString TxtRunning ${LANG_ENGLISH} "Grollo is still running. Please close the Grollo window, then click Retry."
LangString TxtSecMain ${LANG_GERMAN} "Grollo"
LangString TxtSecMain ${LANG_ENGLISH} "Grollo"

; ---------------------------------------------------------------- WoW-Ordner finden
; Prüft, ob $0 ein WoW-Ordner mit _forever_ ist; Ergebnis in $1 (1/0)
Function IsWow
  StrCpy $1 0
  ${If} $0 != ""
  ${AndIf} ${FileExists} "$0\_forever_\*.*"
    StrCpy $1 1
  ${EndIf}
FunctionEnd

; Registry-Pfad prüfen; zeigt er auf einen Unterordner (z. B. _retail_), eine Ebene höher
Function TryPath
  Call IsWow
  ${If} $1 == 0
  ${AndIf} $0 != ""
    ${GetParent} "$0" $0
    Call IsWow
  ${EndIf}
FunctionEnd

Function FindWow
  ; 1. frühere Installation
  ReadRegStr $0 HKCU "${APP_KEY}" "WowDir"
  Call IsWow
  ${If} $1 == 1
    StrCpy $WowDir $0
    Return
  ${EndIf}
  ; 2. Blizzard-Launcher
  SetRegView 32
  ReadRegStr $0 HKLM "SOFTWARE\Blizzard Entertainment\World of Warcraft" "InstallPath"
  SetRegView lastused
  Call TryPath
  ${If} $1 == 1
    StrCpy $WowDir $0
    Return
  ${EndIf}
  SetRegView 64
  ReadRegStr $0 HKLM "SOFTWARE\Blizzard Entertainment\World of Warcraft" "InstallPath"
  SetRegView lastused
  Call TryPath
  ${If} $1 == 1
    StrCpy $WowDir $0
    Return
  ${EndIf}
  ; 3. übliche Orte
  ${ForEach} $2 0 5 + 1
    ${Select} $2
      ${Case} 0
        StrCpy $0 "$PROGRAMFILES32\World of Warcraft"
      ${Case} 1
        StrCpy $0 "$PROGRAMFILES64\World of Warcraft"
      ${Case} 2
        StrCpy $0 "C:\World of Warcraft"
      ${Case} 3
        StrCpy $0 "D:\World of Warcraft"
      ${Case} 4
        StrCpy $0 "D:\Games\World of Warcraft"
      ${Case} 5
        StrCpy $0 "E:\World of Warcraft"
    ${EndSelect}
    Call IsWow
    ${If} $1 == 1
      StrCpy $WowDir $0
      Return
    ${EndIf}
  ${Next}
  StrCpy $WowDir "$PROGRAMFILES32\World of Warcraft"
FunctionEnd

Function .onInit
  ; Sprache nach Windows: Deutsch für deutsche Systeme, sonst Englisch
  ${If} $LANGUAGE != ${LANG_GERMAN}
    StrCpy $LANGUAGE ${LANG_ENGLISH}
  ${EndIf}
  Call FindWow
  StrCpy $WantDesktop ${BST_CHECKED}
FunctionEnd

Function un.onInit
  ${If} $LANGUAGE != ${LANG_GERMAN}
    StrCpy $LANGUAGE ${LANG_ENGLISH}
  ${EndIf}
FunctionEnd

; ---------------------------------------------------------------- Seite: WoW-Ordner
Function WowPage
  !insertmacro MUI_HEADER_TEXT "$(TxtWowTitle)" "$(TxtWowSub)"
  nsDialogs::Create 1018
  Pop $0
  ${NSD_CreateLabel} 0 0 100% 36u "$(TxtWowInfo)"
  Pop $0
  ${NSD_CreateDirRequest} 0 44u 75% 13u "$WowDir"
  Pop $WowEdit
  ${NSD_OnChange} $WowEdit WowChanged
  ${NSD_CreateBrowseButton} 77% 43u 23% 15u "$(TxtBrowse)"
  Pop $0
  ${NSD_OnClick} $0 WowBrowse
  ${NSD_CreateLabel} 0 64u 100% 12u ""
  Pop $WowState
  ${NSD_CreateCheckbox} 0 92u 100% 12u "$(TxtDesktop)"
  Pop $DesktopBox
  ${NSD_SetState} $DesktopBox $WantDesktop
  Call WowChanged
  nsDialogs::Show
FunctionEnd

Function WowBrowse
  ${NSD_GetText} $WowEdit $0
  nsDialogs::SelectFolderDialog "$(TxtWowSub)" "$0"
  Pop $0
  ${If} $0 != "error"
    ${NSD_SetText} $WowEdit "$0"
    Call WowChanged
  ${EndIf}
FunctionEnd

Function WowChanged
  ${NSD_GetText} $WowEdit $0
  Call IsWow
  ${If} $1 == 1
    ${NSD_SetText} $WowState "$(TxtFound)"
  ${Else}
    ${NSD_SetText} $WowState "$(TxtNotFound)"
  ${EndIf}
FunctionEnd

Function WowPageLeave
  ${NSD_GetText} $WowEdit $WowDir
  ${NSD_GetState} $DesktopBox $WantDesktop
  StrCpy $0 $WowDir
  Call IsWow
  ${If} $1 == 0
    MessageBox MB_YESNO|MB_ICONQUESTION "$(TxtAskSkip)" IDYES +2
    Abort
  ${EndIf}
FunctionEnd

; ---------------------------------------------------------------- Läuft Grollo noch?
; Eine laufende exe lässt sich nicht überschreiben. Ohne diese Prüfung bliebe bei "Ignorieren" die alte App liegen.
!macro WaitClosed UN
Function ${UN}WaitClosed
  ${If} ${FileExists} "$INSTDIR\grollo.exe"
    ${Do}
      ClearErrors
      FileOpen $0 "$INSTDIR\grollo.exe" a
      ${IfNot} ${Errors}
        FileClose $0
        ${Break}
      ${EndIf}
      ${If} ${Cmd} `MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(TxtRunning)" /SD IDCANCEL IDCANCEL`
        Abort
      ${EndIf}
    ${Loop}
    ClearErrors
  ${EndIf}
FunctionEnd
!macroend
!insertmacro WaitClosed ""
!insertmacro WaitClosed "un."

; ---------------------------------------------------------------- Installieren
Section "$(TxtSecMain)" SecMain
  SectionIn RO
  Call WaitClosed
  SetOutPath "$INSTDIR"
  File "${SRC}\grollo.exe"
  File "${SRC}\LIESMICH.txt"
  File "${SRC}\LICENSE.txt"
  File "${SRC}\OFL-*.txt"
  ; mitgelieferte Daten (Tabellendefinitionen, Tipp-Regeln, Gewichte, Dungeon-Daten)
  SetOutPath "$INSTDIR\data\dbd"
  File "${SRC}\data\dbd\*.dbd"
  SetOutPath "$INSTDIR\data\tips"
  File "${SRC}\data\tips\*.json"
  SetOutPath "$INSTDIR\data"
  File "${SRC}\data\statweights.json"
  File "${SRC}\data\dungeons.json"
  ; Addon-Quelle neben der App (für spätere Updates aus der App heraus)
  SetOutPath "$INSTDIR\addon\Grollo"
  File /r "${SRC}\addon\Grollo\*.*"

  ; WoW-Ordner für die App merken
  ${If} ${FileExists} "$WowDir\_forever_\*.*"
    ClearErrors
    FileOpen $0 "$INSTDIR\data\config.txt" a
    FileClose $0
    ${ConfigWrite} "$INSTDIR\data\config.txt" "wow=" "$WowDir" $0
    WriteRegStr HKCU "${APP_KEY}" "WowDir" "$WowDir"

    ; Addon ins Spiel: alten Stand ersetzen, Vorgänger-Addon entfernen
    StrCpy $2 "$WowDir\_forever_\Interface\AddOns"
    ClearErrors
    CreateDirectory "$2"
    RMDir /r "$2\Grollo"
    SetOutPath "$2\Grollo"
    File /r "${SRC}\addon\Grollo\*.*"
    ${If} ${Errors}
      MessageBox MB_OK|MB_ICONEXCLAMATION "$(TxtAddonFail)"
    ${EndIf}
    ${If} ${FileExists} "$2\ClaudeSnapshot\*.*"
      RMDir /r "$2\ClaudeSnapshot"
    ${EndIf}
  ${EndIf}

  ; Verknüpfungen
  SetOutPath "$INSTDIR"
  CreateDirectory "$SMPROGRAMS\Grollo"
  CreateShortCut "$SMPROGRAMS\Grollo\Grollo.lnk" "$INSTDIR\grollo.exe" "" "$INSTDIR\grollo.exe" 0
  CreateShortCut "$SMPROGRAMS\Grollo\Grollo deinstallieren.lnk" "$INSTDIR\uninstall.exe"
  ${If} $WantDesktop == ${BST_CHECKED}
    CreateShortCut "$DESKTOP\Grollo.lnk" "$INSTDIR\grollo.exe" "" "$INSTDIR\grollo.exe" 0
  ${EndIf}

  ; Eintrag unter "Apps & Features"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "${APP_KEY}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\grollo.exe"
  WriteRegStr HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINST_KEY}" "EstimatedSize" "$0"
SectionEnd

; ---------------------------------------------------------------- Deinstallieren
Section "Uninstall"
  Call un.WaitClosed
  Delete "$INSTDIR\grollo.exe"
  Delete "$INSTDIR\LIESMICH.txt"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\OFL-*.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir /r "$INSTDIR\addon"
  RMDir /r "$INSTDIR\data\dbd"
  RMDir /r "$INSTDIR\data\tips"
  Delete "$INSTDIR\data\statweights.json"
  Delete "$INSTDIR\data\dungeons.json"
  RMDir /r "$INSTDIR\data\casc-cache"
  MessageBox MB_YESNO|MB_ICONQUESTION "$(TxtUnData)" IDNO +2
  RMDir /r "$INSTDIR\data"
  ReadRegStr $0 HKCU "${APP_KEY}" "WowDir"
  ${If} $0 != ""
  ${AndIf} ${FileExists} "$0\_forever_\Interface\AddOns\Grollo\*.*"
    MessageBox MB_YESNO|MB_ICONQUESTION "$(TxtUnAddon)" IDNO +2
    RMDir /r "$0\_forever_\Interface\AddOns\Grollo"
  ${EndIf}
  Delete "$SMPROGRAMS\Grollo\Grollo.lnk"
  Delete "$SMPROGRAMS\Grollo\Grollo deinstallieren.lnk"
  RMDir "$SMPROGRAMS\Grollo"
  Delete "$DESKTOP\Grollo.lnk"
  DeleteRegKey HKCU "${UNINST_KEY}"
  DeleteRegKey HKCU "${APP_KEY}"
  RMDir "$INSTDIR"
SectionEnd
