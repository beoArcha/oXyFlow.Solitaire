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
Name: "installfont"; Description: "Install the oXySol Mono card font for the current user"

[Files]
Source: "{#StageDir}\oxysol.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\THIRD-PARTY-LICENSES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\fonts\OFL.txt"; DestDir: "{app}\fonts"; Flags: ignoreversion
Source: "{#StageDir}\fonts\NOTICE.md"; DestDir: "{app}\fonts"; Flags: ignoreversion
Source: "{#StageDir}\fonts\oXySolMono-Regular.ttf"; DestDir: "{autofonts}"; FontInstall: "oXySol Mono"; Tasks: installfont; Flags: onlyifdoesntexist uninsneveruninstall

[Icons]
Name: "{autoprograms}\oXySol"; Filename: "{app}\oxysol.exe"; WorkingDir: "{userdocs}"; IconFilename: "{app}\oxysol.exe"

[Code]
const
  EnvKey = 'Environment';
  PathValueName = 'Path';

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

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
    AddToUserPath(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    RemoveFromUserPath(ExpandConstant('{app}'));
    if not UninstallSilent then
      MsgBox(
        'oXySol has been removed.' + #13#10 + #13#10 +
        'Your saved games, statistics and settings remain in:' + #13#10 +
        ExpandConstant('{userappdata}\oXyFlow\oXySol\data') + #13#10 +
        'Delete that folder manually if you want to erase them.' + #13#10 + #13#10 +
        'If installed, the oXySol Mono card font remains for your user account. ' +
        'To remove it, open Settings > Personalization > Fonts.',
        mbInformation,
        MB_OK
      );
  end;
end;
