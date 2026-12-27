; Siltir installer: for all users, into Program Files with administrator rights. The dialog, or /CURRENTUSER,
; installs for this user alone instead, into %LOCALAPPDATA%\Programs\Siltir. A newer setup keeps the mode the copy has.
; Built by build-installer.ps1, which passes everything that is checked for here.

#ifndef AppVersion
  #error AppVersion must be passed: /DAppVersion=X.Y.Z
#endif
#ifndef SourceExe
  #error SourceExe must be passed: /DSourceExe=path\to\siltir.exe
#endif
#ifndef OutputDir
  #error OutputDir must be passed: /DOutputDir=folder
#endif
#ifndef OutputName
  #error OutputName must be passed: /DOutputName=<file name without .exe>
#endif
#ifndef Licences
  #error Licences must be passed: /DLicences=path\to\third-party.txt
#endif
#ifndef NumericVersion
  #define NumericVersion AppVersion
#endif

[Setup]
; Never change: a newer installer upgrades in place. Inno reads "{{" as one "{".
AppId={{7C0D5A52-3B0E-4E0B-9C5E-2C6F1B7A9D41}
AppName=Siltir
AppVersion={#AppVersion}
AppVerName=Siltir
AppPublisher=Breren
DefaultDirName={autopf}\Siltir
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
UsePreviousPrivileges=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
SetupIconFile=..\..\assets\brand\siltir.ico
UninstallDisplayIcon={app}\siltir.exe
UninstallDisplayName=Siltir
LicenseFile=..\..\LICENSE
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; A running game is asked to close, and saves its world before it does.
CloseApplications=yes
RestartApplications=no
VersionInfoVersion={#NumericVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "galician"; MessagesFile: "languages\Galician.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "siltir.exe"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "{#Licences}"; DestDir: "{app}"; DestName: "third-party.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Siltir"; Filename: "{app}\siltir.exe"
Name: "{autodesktop}\Siltir"; Filename: "{app}\siltir.exe"; Tasks: desktopicon

[Run]
; The game must not inherit the administrator rights of an all-users install.
Filename: "{app}\siltir.exe"; Description: "{cm:LaunchProgram,Siltir}"; Flags: nowait postinstall skipifsilent runasoriginaluser

; Uninstalling removes only what was installed. Worlds and settings stay in %APPDATA%\Siltir.
