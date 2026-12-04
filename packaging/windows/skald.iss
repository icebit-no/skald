; Skald's setup for Windows: the files of the release zip installed for the user alone, with a Start menu
; shortcut, an entry in Settings > Apps and an uninstaller. setup.ps1 compiles it with Inno Setup 6 from the
; unpacked zip, so the setup and the zip hold the same files. Why it is built this way is D-103 in
; docs/decisions.md.

; 6.6 brought the wizard's dark mode and 6.5.2 PNG wizard images, which this script uses. The preprocessor's
; version is Inno Setup's.
#if Ver < EncodeVer(6, 6, 0)
  #error Inno Setup 6.6 or newer is needed.
#endif
#ifndef Version
  #error Version is not defined: setup.ps1 passes /DVersion=X.Y.Z.
#endif
#ifndef NumericVersion
  #error NumericVersion is not defined: setup.ps1 passes /DNumericVersion=X.Y.Z.0.
#endif
#ifndef Source
  #error Source is not defined: setup.ps1 passes /DSource= the folder the zip was unpacked into.
#endif
#ifndef Icon
  #error Icon is not defined: setup.ps1 passes /DIcon= the .ico file it made.
#endif
#ifndef Images
  #error Images is not defined: setup.ps1 passes /DImages= the folder of Skald's icon as PNG files.
#endif

[Setup]
; Fixed for good: a newer setup finds the install by it and upgrades it in place, and Skald finds its entry
; in Settings > Apps by it (crates/skald/src/windows/apps_entry.rs).
AppId={{D25FBA40-26D9-4E42-A5FF-06EAE068CAA5}
AppName=Skald
AppVersion={#Version}
AppVerName=Skald {#Version}
; Without a version, so the entry's name stays true after Skald has updated itself (D-99).
UninstallDisplayName=Skald
UninstallDisplayIcon={app}\skald.exe
AppPublisher=icebit
AppPublisherURL=https://skald.icebit.app
AppSupportURL=https://github.com/icebit-no/skald/issues
AppUpdatesURL=https://github.com/icebit-no/skald/releases
AppCopyright=Copyright (c) 2026 Thomas Seljen Tvedt
VersionInfoVersion={#NumericVersion}
VersionInfoProductTextVersion={#Version}
VersionInfoDescription=Installasjon av Skald {#Version}

; For the user alone, with no administrator prompt, in a folder the user can write, so Skald can replace
; its own files there when it updates itself (D-99).
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\Skald
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0

; A running Skald is closed before its files are replaced: by its own quit first (CloseSkald below), then by
; Restart Manager for anything still holding a file, which closes it by force if it does not quit.
CloseApplications=force
CloseApplicationsFilter=*.exe,*.dll
RestartApplications=no

OutputBaseFilename=Skald-{#Version}-setup
SetupIconFile={#Icon}
WizardStyle=modern dynamic
WizardImageFile={#Images}\app-icon-128.png
WizardSmallImageFile={#Images}\app-icon-64.png
WizardImageStretch=no
Compression=lzma2/max
SolidCompression=yes
SetupLogging=yes
ShowLanguageDialog=no

[Languages]
; Inno Setup's own Norwegian, which is bokmål; the installer's words stay bokmål as the command line's do.
Name: "nb"; MessagesFile: "compiler:Languages\Norwegian.isl"

[Messages]
nb.ConfirmUninstall=Vil du fjerne Skald fra maskinen?%n%nTalemodellene Skald har lastet ned, slettes også. Innstillingene og historikken blir liggende, så de er der om du installerer Skald igjen.
nb.UninstalledAll=Skald og talemodellene er fjernet fra maskinen.%n%nInnstillingene og historikken ligger igjen i mappene Skald under AppData\Roaming og AppData\Local i brukermappen din. Slett dem om du vil fjerne dem også.

[CustomMessages]
nb.StartSkald=Start Skald
nb.CommandLine=Kommandolinjen:
nb.AddToPath=Legg skald til i PATH

[Tasks]
; The installed folder on the user's PATH, so a terminal and an AI agent find the command skald (AddToPath below).
Name: "addtopath"; Description: "{cm:AddToPath}"; GroupDescription: "{cm:CommandLine}"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[InstallDelete]
; What Skald staged to update itself, and the DLLs of the version before, since ggml loads every CPU module
; it finds beside the exe and the new version may carry fewer.
Type: filesandordirs; Name: "{app}\.skald-update"
Type: files; Name: "{app}\ggml*.dll"
Type: files; Name: "{app}\transcribe*.dll"

[Files]
Source: "{#Source}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Skald"; Filename: "{app}\skald.exe"
Name: "{autodesktop}\Skald"; Filename: "{app}\skald.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\skald.exe"; Description: "{cm:StartSkald}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; The whole folder, which is Skald's alone: a Skald that updated itself (D-99) has replaced files and may have
; added some, which the uninstaller's log does not name.
Type: filesandordirs; Name: "{app}"

[Code]
const
  WM_QUERYENDSESSION = $0011;
  WM_ENDSESSION = $0016;
  ENDSESSION_CLOSEAPP = 1;
  SMTO_ABORTIFHUNG = 2;
  PROCESS_TERMINATE = $0001;
  PROCESS_QUERY_LIMITED_INFORMATION = $1000;
  SYNCHRONIZE = $00100000;
  WAIT_OBJECT_0 = 0;
  // How long a Skald gets to answer each message, and then to end, before it is ended by force.
  ANSWER_MS = 5000;
  QUIT_MS = 15000;
  RUN_KEY = 'Software\Microsoft\Windows\CurrentVersion\Run';
  ENVIRONMENT_KEY = 'Environment';
  WM_SETTINGCHANGE = $001A;

function EnumWindows(Callback: LongWord; Param: Longint): Longint;
  external 'EnumWindows@user32.dll stdcall';
function GetWindowThreadProcessId(Wnd: HWND; var ProcessId: LongWord): LongWord;
  external 'GetWindowThreadProcessId@user32.dll stdcall';
function SendMessageTimeout(Wnd: HWND; Msg: LongWord; WParam: LongWord; LParam: Longint; Flags: LongWord;
  Timeout: LongWord; var Answer: LongWord): Longint;
  external 'SendMessageTimeoutW@user32.dll stdcall';
function BroadcastSetting(Wnd: HWND; Msg: LongWord; WParam: LongWord; Area: String; Flags: LongWord;
  Timeout: LongWord; var Answer: LongWord): Longint;
  external 'SendMessageTimeoutW@user32.dll stdcall';
function OpenProcess(Access: LongWord; Inherit: Longint; ProcessId: LongWord): LongWord;
  external 'OpenProcess@kernel32.dll stdcall';
function QueryFullProcessImageName(Process: LongWord; Flags: LongWord; Name: String; var Size: LongWord): Longint;
  external 'QueryFullProcessImageNameW@kernel32.dll stdcall';
function WaitForSingleObject(Handle: LongWord; Milliseconds: LongWord): LongWord;
  external 'WaitForSingleObject@kernel32.dll stdcall';
function TerminateProcess(Process: LongWord; ExitCode: LongWord): Longint;
  external 'TerminateProcess@kernel32.dll stdcall';
function CloseHandle(Handle: LongWord): Longint;
  external 'CloseHandle@kernel32.dll stdcall';

var
  // The installed skald.exe, and the top-level windows of every process running it with their process ids.
  SkaldExe: String;
  SkaldWindows: array of HWND;
  SkaldIds: array of LongWord;

function ImageOf(ProcessId: LongWord): String;
var
  Process: LongWord;
  Size: LongWord;
begin
  Result := '';
  Process := OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, ProcessId);
  if Process = 0 then
    exit;
  Size := 1024;
  SetLength(Result, Size);
  if QueryFullProcessImageName(Process, 0, Result, Size) <> 0 then
    SetLength(Result, Size)
  else
    Result := '';
  CloseHandle(Process);
end;

function Known(ProcessId: LongWord): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 0 to GetArrayLength(SkaldIds) - 1 do
    if SkaldIds[I] = ProcessId then
      Result := True;
end;

function TakeSkaldWindow(Wnd: HWND; Param: Longint): Longint;
var
  ProcessId: LongWord;
  Count: Integer;
begin
  Result := 1;
  GetWindowThreadProcessId(Wnd, ProcessId);
  if not Known(ProcessId) and (CompareText(ImageOf(ProcessId), SkaldExe) <> 0) then
    exit;
  Count := GetArrayLength(SkaldWindows);
  SetArrayLength(SkaldWindows, Count + 1);
  SkaldWindows[Count] := Wnd;
  if not Known(ProcessId) then
  begin
    Count := GetArrayLength(SkaldIds);
    SetArrayLength(SkaldIds, Count + 1);
    SkaldIds[Count] := ProcessId;
  end;
end;

// Ends every Skald that runs from the installed folder, as Windows ends an app it closes to update it: each
// of its windows is asked whether it may end and then told to, which runs Skald's own quit. One that is still
// running after that is ended by force. A Skald from anywhere else is left alone.
procedure CloseSkald();
var
  Processes: array of LongWord;
  I: Integer;
  Answer: LongWord;
begin
  SkaldExe := ExpandConstant('{app}\skald.exe');
  SetArrayLength(SkaldWindows, 0);
  SetArrayLength(SkaldIds, 0);
  EnumWindows(CreateCallback(@TakeSkaldWindow), 0);
  if GetArrayLength(SkaldIds) = 0 then
    exit;
  Log(Format('Closing %d Skald process(es) running %s.', [GetArrayLength(SkaldIds), SkaldExe]));
  // Opened before the messages, so each handle still names its process once that has ended.
  SetArrayLength(Processes, GetArrayLength(SkaldIds));
  for I := 0 to GetArrayLength(SkaldIds) - 1 do
    Processes[I] := OpenProcess(SYNCHRONIZE or PROCESS_TERMINATE, 0, SkaldIds[I]);
  for I := 0 to GetArrayLength(SkaldWindows) - 1 do
    SendMessageTimeout(SkaldWindows[I], WM_QUERYENDSESSION, 0, ENDSESSION_CLOSEAPP, SMTO_ABORTIFHUNG,
      ANSWER_MS, Answer);
  for I := 0 to GetArrayLength(SkaldWindows) - 1 do
    SendMessageTimeout(SkaldWindows[I], WM_ENDSESSION, 1, ENDSESSION_CLOSEAPP, SMTO_ABORTIFHUNG, ANSWER_MS,
      Answer);
  for I := 0 to GetArrayLength(Processes) - 1 do
  begin
    if Processes[I] = 0 then
      continue;
    if WaitForSingleObject(Processes[I], QUIT_MS) = WAIT_OBJECT_0 then
      Log(Format('Skald %d quit.', [SkaldIds[I]]))
    else
    begin
      Log(Format('Skald %d did not quit; ending it.', [SkaldIds[I]]));
      TerminateProcess(Processes[I], 1);
      WaitForSingleObject(Processes[I], ANSWER_MS);
    end;
    CloseHandle(Processes[I]);
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  CloseSkald();
  Result := '';
end;

// Start at login is a value under the user's Run key naming the exe that wrote it, followed by --login, or
// alone, as older Skalds wrote it (crates/skald/src/windows/login.rs, D-106); the one naming the installed
// exe goes with it.
procedure ForgetLoginItem();
var
  Command, Exe: String;
begin
  Exe := '"' + ExpandConstant('{app}\skald.exe') + '"';
  if RegQueryStringValue(HKCU, RUN_KEY, 'Skald', Command) and
    ((CompareText(Command, Exe) = 0) or (CompareText(Command, Exe + ' --login') = 0)) then
    RegDeleteValue(HKCU, RUN_KEY, 'Skald');
end;

// The user's PATH without each entry that is Folder, in any case and with or without a closing backslash.
// Every other entry is kept as it stands, empty ones and the PATH's closing semicolon included, so taking out
// what AddToPath put in gives back the PATH it found. Found says whether there was such an entry.
function PathWithout(const Path, Folder: String; var Found: Boolean): String;
var
  Rest, Entry: String;
  Separator: Integer;
  First: Boolean;
begin
  Result := '';
  Found := False;
  First := True;
  Rest := Path;
  repeat
    Separator := Pos(';', Rest);
    if Separator = 0 then
    begin
      Entry := Rest;
      Rest := '';
    end
    else
    begin
      Entry := Copy(Rest, 1, Separator - 1);
      Delete(Rest, 1, Separator);
    end;
    if (Trim(Entry) <> '') and
      (CompareText(RemoveBackslashUnlessRoot(Trim(Entry)), RemoveBackslashUnlessRoot(Folder)) = 0) then
      Found := True
    else
    begin
      if not First then
        Result := Result + ';';
      Result := Result + Entry;
      First := False;
    end;
  until Separator = 0;
end;

// Tells running programs, Explorer among them, to read the environment again, so a terminal opened from it
// sees the PATH as it now is.
procedure AnnounceEnvironment();
var
  Answer: LongWord;
begin
  BroadcastSetting(HWND_BROADCAST, WM_SETTINGCHANGE, 0, ENVIRONMENT_KEY, SMTO_ABORTIFHUNG, ANSWER_MS, Answer);
end;

// The installed folder at the end of the user's PATH, unless it is there already. The PATH's own form is
// kept: one that ends in a semicolon gets the folder and then a semicolon, so PathWithout gives it back whole.
procedure AddToPath();
var
  Path, Folder: String;
  Found: Boolean;
begin
  Folder := ExpandConstant('{app}');
  if not RegQueryStringValue(HKCU, ENVIRONMENT_KEY, 'Path', Path) then
    Path := '';
  PathWithout(Path, Folder, Found);
  if Found then
  begin
    Log(Format('%s is on the user''s PATH already.', [Folder]));
    exit;
  end;
  if Path = '' then
    Path := Folder
  else if Path[Length(Path)] = ';' then
    Path := Path + Folder + ';'
  else
    Path := Path + ';' + Folder;
  if RegWriteExpandStringValue(HKCU, ENVIRONMENT_KEY, 'Path', Path) then
  begin
    Log(Format('Added %s to the user''s PATH.', [Folder]));
    AnnounceEnvironment();
  end
  else
    Log(Format('Could not add %s to the user''s PATH.', [Folder]));
end;

procedure RemoveFromPath();
var
  Path, Rest, Folder: String;
  Found, Written: Boolean;
begin
  Folder := ExpandConstant('{app}');
  if not RegQueryStringValue(HKCU, ENVIRONMENT_KEY, 'Path', Path) then
    exit;
  Rest := PathWithout(Path, Folder, Found);
  if not Found then
    exit;
  if Rest = '' then
    Written := RegDeleteValue(HKCU, ENVIRONMENT_KEY, 'Path')
  else
    Written := RegWriteExpandStringValue(HKCU, ENVIRONMENT_KEY, 'Path', Rest);
  if Written then
  begin
    Log(Format('Took %s out of the user''s PATH.', [Folder]));
    AnnounceEnvironment();
  end
  else
    Log(Format('Could not take %s out of the user''s PATH.', [Folder]));
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    if WizardIsTaskSelected('addtopath') then
      AddToPath()
    else
      RemoveFromPath();
end;

// Deletes a file, or a folder with everything in it. A link, to a file or to a folder, is removed as a link:
// what it leads to is never entered, so nothing outside the folder being removed is touched.
procedure RemoveEntry(const Path: String; Attributes: LongWord);
var
  Found: TFindRec;
begin
  if Attributes and FILE_ATTRIBUTE_DIRECTORY = 0 then
  begin
    if not DeleteFile(Path) then
      Log('Could not delete ' + Path);
    exit;
  end;
  // Nested rather than joined with and, so a link's folder is never listed whatever the script's evaluation.
  if Attributes and FILE_ATTRIBUTE_REPARSE_POINT = 0 then
  begin
    if FindFirst(AddBackslash(Path) + '*', Found) then
    begin
      try
        repeat
          if (Found.Name <> '.') and (Found.Name <> '..') then
            RemoveEntry(AddBackslash(Path) + Found.Name, Found.Attributes);
        until not FindNext(Found);
      finally
        FindClose(Found);
      end;
    end;
  end;
  if not RemoveDir(Path) then
    Log('Could not remove ' + Path);
end;

// The speech models Skald downloaded, which take gigabytes: the folder models in Skald's own folder under
// AppData\Local (crates/skald-core/src/paths.rs), and nothing beside it, so the history and the state stay.
procedure RemoveModels();
var
  Models: String;
  Found: TFindRec;
begin
  Models := ExpandConstant('{localappdata}\Skald\models');
  if not FindFirst(Models, Found) then
    exit;
  FindClose(Found);
  Log('Removing the speech models in ' + Models + '.');
  RemoveEntry(Models, Found.Attributes);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  case CurUninstallStep of
    usUninstall: CloseSkald();
    usPostUninstall:
      begin
        ForgetLoginItem();
        RemoveFromPath();
        RemoveModels();
      end;
  end;
end;
