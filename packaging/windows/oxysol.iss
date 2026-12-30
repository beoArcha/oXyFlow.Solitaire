#ifndef AppVersion
  #error AppVersion must be defined via /DAppVersion=...
#endif
#ifndef StageDir
  #error StageDir must be defined via /DStageDir=...
#endif
#ifndef OutputDir
  #error OutputDir must be defined via /DOutputDir=...
#endif
#ifndef OutputBaseFilename
  #error OutputBaseFilename must be defined via /DOutputBaseFilename=...
#endif
#ifndef ArchAllowed
  #error ArchAllowed must be defined via /DArchAllowed=...
#endif
#ifndef ArchMode
  #error ArchMode must be defined via /DArchMode=...
#endif
#ifndef RepoRoot
  #error RepoRoot must be defined via /DRepoRoot=...
#endif

[Setup]
; Fixed GUID so future releases upgrade in place without creating duplicate entries.
AppId={{B7E4E5A2-3C1D-4F8A-9E6B-2D4A7C8E1F05}
AppName=oXySol
AppVersion={#AppVersion}
AppVerName=oXySol {#AppVersion}
AppPublisher=oXyFlow
AppPublisherURL=https://github.com/beoArcha/oXyFlow.Solitaire
AppSupportURL=https://github.com/beoArcha/oXyFlow.Solitaire/issues
DefaultDirName={autopf}\oXySol
DefaultGroupName=oXySol
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed={#ArchAllowed}
ArchitecturesInstallIn64BitMode={#ArchMode}
ChangesEnvironment=yes
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBaseFilename}
SetupIconFile={#RepoRoot}\assets\icon\generated\oxysol.ico
UninstallDisplayIcon={app}\oxysol.exe
UninstallDisplayName=oXySol
LicenseFile={#StageDir}\LICENSE
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "addtopath"; Description: "Add oXySol to your user PATH (run oxysol from any terminal)"
Name: "installfont"; Description: "Install the oXySol card fonts for the current user"
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "{#StageDir}\oxysol.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\THIRD-PARTY-LICENSES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\fonts.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\fonts\*"; DestDir: "{app}\fonts"; Flags: ignoreversion

[InstallDelete]
; Remove a shortcut created by an earlier install when the task is unticked on upgrade.
Type: files; Name: "{autodesktop}\oXySol.lnk"; Tasks: not desktopicon; Check: ShouldRemovePreviousDesktopShortcut

[Icons]
Name: "{autoprograms}\oXySol"; Filename: "{app}\oxysol.exe"; WorkingDir: "{userdocs}"; IconFilename: "{app}\oxysol.exe"
Name: "{autodesktop}\oXySol"; Filename: "{app}\oxysol.exe"; WorkingDir: "{userdocs}"; IconFilename: "{app}\oxysol.exe"; Tasks: desktopicon

[Code]
const
  EnvKey = 'Environment';
  PathValueName = 'Path';
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{B7E4E5A2-3C1D-4F8A-9E6B-2D4A7C8E1F05}_is1';
  SelectedTasksValueName = 'Inno Setup: Selected Tasks';

function CommaListContains(const List, Target: string): Boolean;
var
  Remaining, Item, TargetNorm: string;
  SepPos: Integer;
begin
  Result := False;
  Remaining := List;
  TargetNorm := Lowercase(Trim(Target));
  while Remaining <> '' do
  begin
    SepPos := Pos(',', Remaining);
    if SepPos > 0 then
    begin
      Item := Copy(Remaining, 1, SepPos - 1);
      Remaining := Copy(Remaining, SepPos + 1, Length(Remaining) - SepPos);
    end
    else
    begin
      Item := Remaining;
      Remaining := '';
    end;
    if Lowercase(Trim(Item)) = TargetNorm then
    begin
      Result := True;
      Exit;
    end;
  end;
end;

function ShouldRemovePreviousDesktopShortcut: Boolean;
var
  SelectedTasks: string;
begin
  Result := False;
  if not RegQueryStringValue(HKEY_CURRENT_USER, UninstallKey, SelectedTasksValueName, SelectedTasks) then
    Exit;
  Result := CommaListContains(SelectedTasks, 'desktopicon');
end;

function NormalizePathPart(const Value: string): string;
begin
  Result := Lowercase(Trim(RemoveBackslashUnlessRoot(Value)));
end;

function SplitAndFilterPath(const CurrentPath, TargetDir: string; var Found: Boolean): string;
var
  Remaining, Segment, TargetNorm: string;
  SepPos: Integer;
begin
  Result := '';
  Found := False;
  Remaining := CurrentPath;
  TargetNorm := NormalizePathPart(TargetDir);
  while Remaining <> '' do
  begin
    SepPos := Pos(';', Remaining);
    if SepPos > 0 then
    begin
      Segment := Copy(Remaining, 1, SepPos - 1);
      Remaining := Copy(Remaining, SepPos + 1, Length(Remaining) - SepPos);
    end
    else
    begin
      Segment := Remaining;
      Remaining := '';
    end;
    if Segment <> '' then
    begin
      if NormalizePathPart(Segment) = TargetNorm then
        Found := True
      else if Result = '' then
        Result := Segment
      else
        Result := Result + ';' + Segment;
    end;
  end;
end;

procedure AddToUserPath(const Dir: string);
var
  CurrentPath: string;
  Ignored: string;
  Found: Boolean;
  Updated: string;
begin
  CurrentPath := '';
  RegQueryStringValue(HKEY_CURRENT_USER, EnvKey, PathValueName, CurrentPath);
  Ignored := SplitAndFilterPath(CurrentPath, Dir, Found);
  if Found then
    Exit;
  if CurrentPath = '' then
    Updated := Dir
  else if Copy(CurrentPath, Length(CurrentPath), 1) = ';' then
    Updated := CurrentPath + Dir
  else
    Updated := CurrentPath + ';' + Dir;
  RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvKey, PathValueName, Updated);
end;

procedure RemoveFromUserPath(const Dir: string);
var
  CurrentPath, Filtered: string;
  Found: Boolean;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, EnvKey, PathValueName, CurrentPath) then
    Exit;
  Filtered := SplitAndFilterPath(CurrentPath, Dir, Found);
  if Found then
    RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvKey, PathValueName, Filtered);
end;

var
  FontsRemovalRequested: Boolean;
  FontsRemovalFailed: Boolean;

function RunFontHelper(const Action: string; out ExitCode: Integer): Boolean;
var
  ScriptPath, ManifestPath, PsExe, Params: string;
begin
  ScriptPath := ExpandConstant('{app}\fonts.ps1');
  ManifestPath := ExpandConstant('{app}\fonts\fonts.tsv');
  if (not FileExists(ScriptPath)) or (not FileExists(ManifestPath)) then
  begin
    Log('Font helper or font list missing; skipping font action: ' + Action);
    ExitCode := -1;
    Result := False;
    Exit;
  end;
  PsExe := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
  if not FileExists(PsExe) then
    PsExe := 'powershell.exe';
  Params := '-NoProfile -ExecutionPolicy Bypass -File "' + ScriptPath + '" ' + Action + ' -Yes';
  if not Exec(PsExe, Params, '', SW_HIDE, ewWaitUntilTerminated, ExitCode) then
  begin
    Log('Could not launch PowerShell for font action ' + Action + ': ' + SysErrorMessage(ExitCode));
    Result := False;
    Exit;
  end;
  if ExitCode <> 0 then
  begin
    Log('fonts.ps1 ' + Action + ' exited with code ' + IntToStr(ExitCode));
    Result := False;
    Exit;
  end;
  Result := True;
end;

function ShouldRemoveFonts: Boolean;
var
  Mode: string;
begin
  Mode := Lowercase(Trim(ExpandConstant('{param:REMOVEFONTS|}')));
  if Mode = 'yes' then
  begin
    Result := True;
    Exit;
  end;
  if Mode = 'no' then
  begin
    Result := False;
    Exit;
  end;
  if UninstallSilent then
  begin
    Result := False;
    Exit;
  end;
  Result := SuppressibleMsgBox(
    'Do you also want to remove the oXySol card fonts for your user account?' + #13#10 + #13#10 +
    'Only the font files and registry entries owned by oXySol will be removed. ' +
    'Choose No to keep them.',
    mbConfirmation,
    MB_YESNO or MB_DEFBUTTON2,
    IDNO
  ) = IDYES;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  FontExitCode: Integer;
begin
  if CurStep = ssPostInstall then
  begin
    if WizardIsTaskSelected('addtopath') then
      AddToUserPath(ExpandConstant('{app}'));
    if WizardIsTaskSelected('installfont') then
    begin
      if (not RunFontHelper('install', FontExitCode)) and (not WizardSilent) then
        MsgBox(
          'oXySol has been installed, but one or more card fonts could not be installed or updated.' + #13#10 + #13#10 +
          'If a font is currently in use, close programs using it or sign out and back in, ' +
          'then run fonts.ps1 from:' + #13#10 +
          ExpandConstant('{app}'),
          mbInformation,
          MB_OK
        );
    end;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  FontExitCode: Integer;
  FontNote: string;
begin
  // Runs before Inno Setup deletes its files, so fonts.ps1 and the font list are still there.
  if CurUninstallStep = usUninstall then
  begin
    FontsRemovalRequested := False;
    FontsRemovalFailed := False;
    if ShouldRemoveFonts then
    begin
      FontsRemovalRequested := True;
      if not RunFontHelper('remove', FontExitCode) then
      begin
        FontsRemovalFailed := True;
        if not UninstallSilent then
          MsgBox(
            'One or more oXySol card fonts could not be removed (exit code ' + IntToStr(FontExitCode) + ').' + #13#10 + #13#10 +
            'If a font is currently in use, sign out and back in, or remove it in ' +
            'Settings > Personalization > Fonts. Uninstall will continue.',
            mbInformation,
            MB_OK
          );
      end;
    end;
  end
  else if CurUninstallStep = usPostUninstall then
  begin
    RemoveFromUserPath(ExpandConstant('{app}'));
    if not UninstallSilent then
    begin
      if FontsRemovalFailed then
        FontNote :=
          'One or more oXySol card fonts could not be removed (they may be in use). ' +
          'Sign out and back in, or remove them in Settings > Personalization > Fonts.'
      else if FontsRemovalRequested then
        FontNote := 'The oXySol card fonts owned by this package have been removed (if installed).'
      else
        FontNote :=
          'If installed, the oXySol card fonts remain for your user account. ' +
          'To remove them, open Settings > Personalization > Fonts.';
      MsgBox(
        'oXySol has been removed.' + #13#10 + #13#10 +
        'Your saved games, statistics and settings remain in:' + #13#10 +
        ExpandConstant('{userappdata}\oXyFlow\oXySol\data') + #13#10 +
        'Delete that folder manually if you want to erase them.' + #13#10 + #13#10 +
        FontNote,
        mbInformation,
        MB_OK
      );
    end;
  end;
end;
