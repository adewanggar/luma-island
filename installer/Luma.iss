[Setup]
AppId={{2F0517F5-0C8E-47DD-AC12-FF1EA80C36A8}
AppName=Luma
AppVersion=1.3.4
AppVerName=Luma 1.3.4
AppPublisher=Luma Desktop
AppComments=Native desktop companion built with Rust
DefaultDirName={localappdata}\Programs\Luma
DefaultGroupName=Luma
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
OutputDir=..\dist
OutputBaseFilename=LumaSetup
SetupIconFile=..\assets\luma.ico
UninstallDisplayIcon={app}\Luma.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
AppMutex=Luma.SingleInstance

[Tasks]
Name: "startup"; Description: "Start Luma when Windows starts"; Flags: unchecked
Name: "desktop"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "..\dist\Luma\Luma.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Luma"; Filename: "{app}\Luma.exe"
Name: "{autodesktop}\Luma"; Filename: "{app}\Luma.exe"; Tasks: desktop

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Luma"; ValueData: """{app}\Luma.exe"""; Tasks: startup; Flags: uninsdeletevalue

[Run]
Filename: "{app}\Luma.exe"; Description: "Launch Luma"; Flags: nowait postinstall skipifsilent

[Code]
var RemoveData: Boolean;
function InitializeUninstall(): Boolean;
begin
  RemoveData := MsgBox('Also remove your Luma tasks, water log, shelf and settings?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES;
  Result := True;
end;
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'Luma');
  if (CurUninstallStep = usPostUninstall) and RemoveData then
    DelTree(ExpandConstant('{localappdata}\Luma'), True, True, True);
end;
