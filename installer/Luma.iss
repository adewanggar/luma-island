#ifndef LumaVersion
  #define LumaVersion "1.21.0"
#endif
#ifndef LumaGuid
  #define LumaGuid "2F0517F5-0C8E-47DD-AC12-FF1EA80C36A8"
#endif

[Setup]
AppId={{{#LumaGuid}}
AppName=Luma
AppVersion={#LumaVersion}
AppVerName=Luma {#LumaVersion}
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
UsePreviousAppDir=yes
UsePreviousTasks=yes
DisableDirPage=auto

[Messages]
WelcomeLabel1=Room for your day.
WelcomeLabel2=Your next song, a passing thought, a file for later.%n%nLuma gives the top of your screen a purpose. Move your pointer there when you need something; carry on when you don't.%n%nChoose your shortcuts now. Pick the features you want inside the notch later.
FinishedHeadingLabel=Your notch, your way.
FinishedLabel=Luma is installed.%n%nMove your pointer to the top of your screen to open the notch. Music, tasks and everyday tools are right there.%n%nOpen the gear to choose your features. You can also find Luma Settings in Start.
SelectDirLabel3=Where should we put Luma?
SelectTasksLabel2=A couple of finishing touches.
ReadyLabel1=Everything is in place.
ReadyLabel2a=Select Install to add Luma to this desktop.

[Tasks]
Name: "startup"; Description: "Start Luma when Windows starts"; Flags: unchecked
Name: "desktop"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "..\dist\Luma\Luma.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\PANDUAN.md"; DestDir: "{app}"; DestName: "README.md"; Flags: ignoreversion
Source: "..\WIDGETS.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\widget-examples\*.luma-widget.json"; DestDir: "{app}\widget-examples"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Luma"; Filename: "{app}\Luma.exe"
Name: "{autoprograms}\Luma Settings"; Filename: "{app}\Luma.exe"; Parameters: "--settings"; Comment: "Configure Luma"
Name: "{autodesktop}\Luma"; Filename: "{app}\Luma.exe"; Tasks: desktop

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Luma"; ValueData: """{app}\Luma.exe"""; Tasks: startup; Flags: uninsdeletevalue

[Run]
Filename: "{app}\Luma.exe"; Description: "Launch Luma"; Flags: nowait postinstall skipifsilent

[Code]
var
  RemoveData, ExistingInstall: Boolean;
  InstalledVersion, InstallAction: String;

function InitializeSetup(): Boolean;
var Key: String; OldVersion, NewVersion: Int64;
begin
  Key := 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{' + '{#LumaGuid}' + '}_is1';
  ExistingInstall := RegQueryStringValue(HKCU64, Key, 'DisplayVersion', InstalledVersion);
  if not ExistingInstall then
    ExistingInstall := RegQueryStringValue(HKCU32, Key, 'DisplayVersion', InstalledVersion);
  InstallAction := 'Update';
  if ExistingInstall then begin
    if StrToVersion(InstalledVersion, OldVersion) and StrToVersion('{#LumaVersion}', NewVersion) then begin
      if ComparePackedVersion(OldVersion, NewVersion) = 0 then InstallAction := 'Reinstall';
      if ComparePackedVersion(OldVersion, NewVersion) > 0 then InstallAction := 'Install older version';
    end;
    Log('Existing Luma ' + InstalledVersion + ' detected; ' + InstallAction + ' to {#LumaVersion}');
  end else
    Log('First Luma installation');
  Result := True;
end;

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
  Detail.Caption := 'A place for the little things.';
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
  if ExistingInstall then begin
    WizardForm.Caption := InstallAction + ' Luma';
    WizardForm.WelcomeLabel1.Caption := InstallAction + ' Luma.';
    WizardForm.WelcomeLabel2.Caption := 'Already part of your desktop.' + #13#10#13#10 +
      'Installed: ' + InstalledVersion + #13#10 + 'This installer: {#LumaVersion}' + #13#10#13#10 +
      'We will replace the application in its existing folder. Your tasks, water log, shelf and preferences stay with you.' + #13#10#13#10 +
      'If Luma is running, close it before continuing.';
    WizardForm.ReadyLabel.Caption := 'Select ' + InstallAction + ' to install Luma {#LumaVersion}. Your saved data and preferences will be kept.';
    if InstallAction = 'Update' then
      WizardForm.FinishedHeadingLabel.Caption := 'Luma, brought up to date.'
    else
      WizardForm.FinishedHeadingLabel.Caption := 'Luma is ready again.';
    WizardForm.FinishedLabel.Caption := 'Luma {#LumaVersion} is ready. Your saved data and preferences are still here.' + #13#10#13#10 +
      'Move your pointer to the top of the screen to pick up where you left off.';
  end;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if ExistingInstall and (CurPageID = wpReady) then
    WizardForm.NextButton.Caption := '&' + InstallAction;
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
