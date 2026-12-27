; HiTechCloud Mail's Windows installer (Inno Setup 6). CI builds it after the release build:
;
;   ISCC /DAppVersion=0.1.26 /DSourceDir=<folder with hitechcloud-mail.exe and the WebView2 setup> windows\installer.iss
;
; It installs for the signed-in user only, in %LOCALAPPDATA%\Programs\HiTechCloud Mail: no
; administrator password, and an update can run it again quietly (/VERYSILENT, and
; /RELAUNCH=1 to open HiTechCloud Mail after). Mail and settings live elsewhere (%APPDATA%\HiTechCloud Mail)
; and stay when HiTechCloud Mail is uninstalled.

#ifndef AppVersion
  #error Pass the version: /DAppVersion=x.y.z
#endif
#ifndef SourceDir
  #error Pass the folder with hitechcloud-mail.exe: /DSourceDir=...
#endif

[Setup]
; Never change: Windows knows the installed HiTechCloud Mail by it (updates, uninstall).
AppId={{5D7C1E0B-6A2F-4C38-9E41-2B8F0A6D93C7}
AppName=HiTechCloud Mail
AppVersion={#AppVersion}
AppVerName=HiTechCloud Mail {#AppVersion}
AppPublisher=HiTechCloud (Pho Tue Software Solutions JSC)
AppPublisherURL=https://hitechcloud.vn
AppSupportURL=https://hitechcloud.vn
VersionInfoVersion={#AppVersion}
VersionInfoProductName=HiTechCloud Mail
VersionInfoDescription=HiTechCloud Mail Setup
; This user only: no UAC prompt, installed under %LOCALAPPDATA%\Programs.
PrivilegesRequired=lowest
DefaultDirName={autopf}\HiTechCloud Mail
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
SetupIconFile=..\assets\windows\hitechcloud-mail.ico
UninstallDisplayIcon={app}\hitechcloud-mail.exe
UninstallDisplayName=HiTechCloud Mail
OutputDir=..\target\installer
OutputBaseFilename=HiTechCloudMail-Setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
; A running HiTechCloud Mail is asked to quit before its files are replaced (it quits on close).
CloseApplications=yes
RestartApplications=no
; Tells Windows the mail app registration below changed, so Default apps lists HiTechCloudMail.
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\hitechcloud-mail.exe"; DestDir: "{app}"; Flags: ignoreversion
; The assistants' helper (src/bin/hitechcloud-mail-mcp.rs), started by assistants from here.
Source: "{#SourceDir}\hitechcloud-mail-mcp.exe"; DestDir: "{app}"; Flags: ignoreversion
; Microsoft's WebView2 installer, run only on a PC without WebView2 (a few Windows 10s).
Source: "{#SourceDir}\MicrosoftEdgeWebview2Setup.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall; Check: NeedsWebView2

[Icons]
; The id Windows knows HiTechCloud Mail's toasts and taskbar button by (src/notify_windows.rs).
Name: "{autoprograms}\HiTechCloud Mail"; Filename: "{app}\hitechcloud-mail.exe"; AppUserModelID: "vn.hitechcloud.mail"
Name: "{autodesktop}\HiTechCloud Mail"; Filename: "{app}\hitechcloud-mail.exe"; AppUserModelID: "vn.hitechcloud.mail"; Tasks: desktopicon

[Registry]
; HiTechCloud Mail writes these itself at start (its toasts' name and icon, and the hitechcloud-mail: link a
; toast opens); listed here so uninstalling takes them away.
Root: HKCU; Subkey: "Software\Classes\hitechcloud-mail"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\vn.hitechcloud.mail"; Flags: uninsdeletekey
; The COM class Windows calls with a toast click (ACTIVATOR in src/notify_windows.rs).
Root: HKCU; Subkey: "Software\Classes\CLSID\{{8B3E6D14-2C9A-4F70-B5D2-7E1A9C04F68B}"; Flags: uninsdeletekey
; HiTechCloud Mail as a mail app for mailto: links (src/mail_app_windows.rs), for this user like the
; rest. Windows then offers it in Settings › Apps › Default apps; only the user can choose
; it there (Settings › General › Default mail app opens that page). It is never made the
; default here. The ProgID starts HiTechCloud Mail with the link, which hands it to a running HiTechCloud Mail
; (src/one_instance.rs).
Root: HKCU; Subkey: "Software\Classes\HiTechCloudMail.Url.mailto"; ValueType: string; ValueName: ""; ValueData: "URL:MailTo Protocol"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\HiTechCloudMail.Url.mailto"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\HiTechCloudMail.Url.mailto"; ValueType: string; ValueName: "FriendlyTypeName"; ValueData: "HiTechCloud Mail email link"
Root: HKCU; Subkey: "Software\Classes\HiTechCloudMail.Url.mailto\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\hitechcloud-mail.exe"",0"
Root: HKCU; Subkey: "Software\Classes\HiTechCloudMail.Url.mailto\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\hitechcloud-mail.exe"" ""%1"""
Root: HKCU; Subkey: "Software\Clients\Mail\HiTechCloud Mail"; ValueType: string; ValueName: ""; ValueData: "HiTechCloud Mail"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Clients\Mail\HiTechCloud Mail\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "HiTechCloud Mail"
Root: HKCU; Subkey: "Software\Clients\Mail\HiTechCloud Mail\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "A calm, fast email client."
Root: HKCU; Subkey: "Software\Clients\Mail\HiTechCloud Mail\Capabilities"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: """{app}\hitechcloud-mail.exe"",0"
Root: HKCU; Subkey: "Software\Clients\Mail\HiTechCloud Mail\Capabilities\URLAssociations"; ValueType: string; ValueName: "mailto"; ValueData: "HiTechCloudMail.Url.mailto"
Root: HKCU; Subkey: "Software\Clients\Mail\HiTechCloud Mail\Capabilities\FileAssociations"; ValueType: string; ValueName: ".eml"; ValueData: "HiTechCloudMail.eml"
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "HiTechCloud Mail"; ValueData: "Software\Clients\Mail\HiTechCloud Mail\Capabilities"; Flags: uninsdeletevalue
; HiTechCloud Mail in Open with for .eml files (src/eml_files.rs), which open in a window of their own.
; Never made their default here: the app they open with stays the user's choice.
Root: HKCU; Subkey: "Software\Classes\HiTechCloudMail.eml"; ValueType: string; ValueName: ""; ValueData: "Email message"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\HiTechCloudMail.eml\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\hitechcloud-mail.exe"",0"
Root: HKCU; Subkey: "Software\Classes\HiTechCloudMail.eml\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\hitechcloud-mail.exe"" ""%1"""
Root: HKCU; Subkey: "Software\Classes\.eml\OpenWithProgids"; ValueType: none; ValueName: "HiTechCloudMail.eml"; Flags: uninsdeletevalue

[Run]
Filename: "{tmp}\MicrosoftEdgeWebview2Setup.exe"; Parameters: "/silent /install"; StatusMsg: "Installing Microsoft Edge WebView2..."; Check: NeedsWebView2; Flags: waituntilterminated
Filename: "{app}\hitechcloud-mail.exe"; Description: "Open HiTechCloud Mail"; Flags: nowait postinstall skipifsilent
; An update HiTechCloud Mail runs quietly once it has quit (src/update_windows.rs): /RELAUNCH=1 when
; the person asked to restart into the new version.
Filename: "{app}\hitechcloud-mail.exe"; Flags: nowait; Check: RelaunchAsked

[Code]
// Emails and the message editor are drawn by WebView2. Windows 11 has it; it is looked
// up where its installer records it, for the machine and for this user.
const
  WebView2Key = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';

function HasWebView2(Root: Integer; Key: String): Boolean;
var
  Version: String;
begin
  Result := RegQueryStringValue(Root, Key, 'pv', Version) and (Version <> '') and (Version <> '0.0.0.0');
end;

function RelaunchAsked: Boolean;
begin
  Result := ExpandConstant('{param:RELAUNCH|0}') = '1';
end;

function NeedsWebView2: Boolean;
begin
  Result := not (HasWebView2(HKLM, 'SOFTWARE\WOW6432Node\' + WebView2Key)
    or HasWebView2(HKLM, 'SOFTWARE\' + WebView2Key)
    or HasWebView2(HKCU, 'Software\' + WebView2Key));
end;

// Open at login (Settings › General) is HiTechCloud Mail's own value in the user's Run key
// (src/system.rs): uninstalling takes it away, so Windows doesn't try to start a HiTechCloud Mail
// that is gone.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'HiTechCloud Mail');
end;
