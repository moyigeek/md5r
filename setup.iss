#define MyAppName "MD5 Calculator"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "md5r"
#define MyAppURL "https://github.com/md5r"
#define MyAppExeName "md5r.exe"

[Setup]
AppId={{8E7F2E70-9A6B-4A6E-9E3A-23C4D8C3B5E6}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}/releases
AppCopyright=Copyright (C) 2025 {#MyAppPublisher}

DefaultDirName={autopf}\{#MyAppName}
DisableProgramGroupPage=yes
OutputDir=.
OutputBaseFilename=md5r-setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern

; 添加安装程序图标
SetupIconFile=setup.ico
; 添加卸载程序图标
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "contextmenu"; Description: "Add to right-click context menu"; GroupDescription: "Additional icons"
Name: "desktopicon"; Description: "Create a &desktop icon"; GroupDescription: "Additional icons"

[Files]
Source: "target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "install_context_menu.reg"; DestDir: "{app}"; Flags: ignoreversion
Source: "uninstall_context_menu.reg"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCR; Subkey: "*\shell\Calculate MD5"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCR; Subkey: "*\shell\Calculate MD5"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\{#MyAppExeName},0"; Flags: uninsdeletevalue; Tasks: contextmenu
Root: HKCR; Subkey: "*\shell\Calculate MD5\command"; ValueType: string; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Flags: uninsdeletevalue; Tasks: contextmenu

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\install_context_menu.reg"
Type: files; Name: "{app}\uninstall_context_menu.reg"