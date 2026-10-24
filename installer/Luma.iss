[Setup]
AppId={{2F0517F5-0C8E-47DD-AC12-FF1EA80C36A8}
AppName=Luma
AppVersion=1.6.4
AppVerName=Luma 1.6.4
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
WizardStyle=modern dark windows11 includetitlebar
WizardImageFile=..\assets\luma-setup-sidebar.png
WizardSmallImageFile=..\assets\luma-icon.png
WizardImageStretch=yes
DisableWelcomePage=no
WizardResizable=no
CloseApplications=yes
AppMutex=Luma.SingleInstance

[Messages]
WelcomeLabel1=Meet Luma.
WelcomeLabel2=A small companion at the top of your screen.%n%nControl your music, keep track of tasks, and stay focused without leaving your desktop.%n%nClipboard history, screen capture, and quiet reminders are always close by.%n%nLet's get you set up.
FinishedHeadingLabel=Luma is ready.
FinishedLabel=Your desktop companion is installed.%n%nMove your pointer to the notch at the top of the screen to open Luma. Use the gear in the notch or Luma Settings in Start to choose your features.
SelectDirLabel3=Choose where Luma will live.
SelectTasksLabel2=Make Luma part of your routine.
ReadyLabel1=Ready when you are.
ReadyLabel2a=Review your choices, then select Install to set up Luma.

[Tasks]
Name: "startup"; Description: "Start Luma when Windows starts"; Flags: unchecked
Name: "desktop"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "..\dist\Luma\Luma.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Luma"; Filename: "{app}\Luma.exe"
Name: "{autoprograms}\Luma Settings"; Filename: "{app}\Luma.exe"; Parameters: "--settings"; Comment: "Configure Luma"
Name: "{autodesktop}\Luma"; Filename: "{app}\Luma.exe"; Tasks: desktop

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Luma"; ValueData: """{app}\Luma.exe"""; Tasks: startup; Flags: uninsdeletevalue

[Run]
Filename: "{app}\Luma.exe"; Description: "Launch Luma"; Flags: nowait postinstall skipifsilent

[Code]
var RemoveData: Boolean;

procedure AddBrand(ParentPage: TWinControl; Image: TBitmapImage);
var Brand, Detail: TNewStaticText;
begin
  Brand := TNewStaticText.Create(WizardForm);
  Brand.Parent := ParentPage;
  Brand.Left := Image.Left + ScaleX(20);
  Brand.Top := Image.Top + ScaleY(24);
  Brand.Width := Image.Width - ScaleX(36);
  Brand.Height := ScaleY(42);
  Brand.Caption := 'Luma';
  Brand.Font.Name := 'Segoe UI';
  Brand.Font.Size := 28;
  Brand.Font.Style := [fsBold];
  Detail := TNewStaticText.Create(WizardForm);
  Detail.Parent := ParentPage;
  Detail.Left := Brand.Left + ScaleX(2);
  Detail.Top := Brand.Top + ScaleY(43);
  Detail.Width := Brand.Width;
  Detail.Height := ScaleY(36);
  Detail.Caption := 'Desktop companion';
  Detail.Font.Size := 10;
end;

procedure InitializeWizard();
begin
  AddBrand(WizardForm.WelcomePage, WizardForm.WizardBitmapImage);
  AddBrand(WizardForm.FinishedPage, WizardForm.WizardBitmapImage2);
  WizardForm.WelcomeLabel1.Font.Size := 23;
  WizardForm.WelcomeLabel1.Font.Style := [fsBold];
  WizardForm.FinishedHeadingLabel.Font.Size := 23;
  WizardForm.FinishedHeadingLabel.Font.Style := [fsBold];
end;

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
