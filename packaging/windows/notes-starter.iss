; Inno Setup script for Notes Starter (Windows 10+).
; Compile with: iscc /DMyAppVersion=<version> packaging\windows\notes-starter.iss
; Paths below are relative to the repo root (SourceDir), where the release
; workflow builds `cargo build --release -p app-egui` into dist\windows\.

#define MyAppName "Notes Starter"
#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif
#define MyAppExeName "notes-starter.exe"

[Setup]
; AppId is stable for the life of the product: upgrades reuse the same
; entry, shortcuts and uninstaller. Never regenerate it per release.
AppId={{3824F3BC-03A4-471C-BCD6-04E1087A8522}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppName}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
UninstallDisplayIcon={app}\{#MyAppExeName}
; Per-user install (no UAC): lands in %LOCALAPPDATA%\Programs\Notes Starter.
; No admin rights are needed to install, upgrade, or uninstall.
PrivilegesRequired=lowest
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
AllowNoIcons=yes
DisableProgramGroupPage=yes
LicenseFile=LICENSE
SourceDir=..\..
OutputDir=dist
OutputBaseFilename=notes-starter-{#MyAppVersion}-windows-setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
; The app creates its own data under %LOCALAPPDATA%\notes-starter (via the
; dirs crate) and the uninstaller never deletes user data.

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
; Desktop shortcut is offered checked by default (this audience double-clicks).
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "dist\windows\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
; IconFilename points at the committed .ico (compiled into the installer),
; so shortcuts show our icon even before the EXE resource is cached.
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "crates\app-egui\assets\notes-starter.ico"
Name: "{group}\{cm:UninstallProgram,#MyAppName}"; Filename: "{uninstallexe}"; IconFilename: "crates\app-egui\assets\notes-starter.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon; IconFilename: "crates\app-egui\assets\notes-starter.ico"

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
