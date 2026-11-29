; SPDX-License-Identifier: GPL-3.0-or-later

#define AppUrl "https://github.com/woundedlands/qalculite"
#define ReleasesUrl AppUrl + "/releases"

[Setup]
AppId={{0EE8F047-B015-4970-8D5E-F34618B09DB0}
AppName=Qalculite
AppVersion={#AppVersion}
AppPublisher=woundedlands
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}/issues
AppUpdatesURL={#ReleasesUrl}
DefaultDirName={localappdata}\Programs\Qalculite
DefaultGroupName=Qalculite
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
DisableProgramGroupPage=yes
SetupIconFile=..\..\src\modules\calculator\assets\qalculite.ico
UninstallDisplayIcon={app}\Qalculite.exe
OutputBaseFilename=Qalculite-{#AppVersion}-windows-x64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
#ifdef VerifyPayload
Uninstallable=no
CreateUninstallRegKey=no
#endif

[Files]
Source: "{#AppDir}\qalculite.exe"; DestDir: "{app}"; DestName: "Qalculite.exe"; Flags: ignoreversion
Source: "{#AppDir}\engine\*"; DestDir: "{app}\engine"; Excludes: ".bundle-sha256,\user\*"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "third-party.txt"; DestDir: "{app}"; Flags: ignoreversion

#ifndef VerifyPayload
[Icons]
Name: "{group}\Qalculite"; Filename: "{app}\Qalculite.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\Qalculite.exe"; Description: "Launch Qalculite"; Flags: nowait postinstall skipifsilent
#endif

