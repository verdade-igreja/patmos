; Patmos installer (Inno Setup 6). Built by CI: ISCC /DAppVersion=1.2.3 installer\patmos.iss
; Paths are relative to this file's folder.
; Uninstall removes the program only. The library and media stay in the data folder.

#ifndef AppVersion
  #define AppVersion "0.0.0-dev"
#endif
#ifndef OutDir
  #define OutDir "..\dist"
#endif

[Setup]
AppId={{85A4064C-39C0-4A6F-84B4-1F3212647C6A}
AppName=Patmos
AppVersion={#AppVersion}
AppPublisher=Patmos contributors
AppPublisherURL=https://github.com/verdade-igreja/patmos
AppSupportURL=https://github.com/verdade-igreja/patmos
LicenseFile=..\LICENSE
; Per-user install, no admin. With lowest privileges {autopf} = %LOCALAPPDATA%\Programs.
PrivilegesRequired=lowest
DefaultDirName={autopf}\Patmos
DisableProgramGroupPage=yes
DisableDirPage=auto
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutDir}
OutputBaseFilename=patmos-setup-{#AppVersion}
SetupIconFile=..\crates\patmos\assets\icon\patmos.ico
; The app's mark in place of Inno Setup's own pictures; scripts/make-icon.sh draws them.
WizardImageFile=wizard-1.bmp,wizard-2.bmp
WizardSmallImageFile=wizard-small-1.bmp,wizard-small-2.bmp
UninstallDisplayIcon={app}\patmos.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; Inno 6.7 turns RedirectionGuard on by default. It refuses paths through junctions and volume
; mount points that a non-administrator could have made. A per-user install gains nothing from it,
; and on a PC whose Downloads folder is on a disk mounted as a folder (C:\Arquivos) setup sometimes
; failed at start ("Error creating log file ... mount point"), so the operator had to run it again.
RedirectionGuard=no
; Every run writes "Setup Log <date> #NNN.txt" in %TEMP%, so a failed install can be diagnosed.
SetupLogging=yes
; Pick the wizard language from Windows without asking. The language box could open behind other
; windows (ProPresenter, the output) and look like setup had not started.
ShowLanguageDialog=auto

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
brazilianportuguese.LaunchPatmos=Abrir o Patmos
english.LaunchPatmos=Open Patmos
brazilianportuguese.VulkanLoaderMissing=O Patmos precisa do driver da placa de vídeo (Intel, AMD ou NVIDIA) instalado. Este computador não tem o carregador Vulkan (vulkan-1.dll), então o Patmos pode não abrir. Instale o driver do fabricante e abra o Patmos de novo. Continuar a instalação?
english.VulkanLoaderMissing=Patmos needs the graphics card driver (Intel, AMD or NVIDIA) installed. This computer has no Vulkan loader (vulkan-1.dll), so Patmos may not open. Install the vendor's driver, then open Patmos again. Continue installing?

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "..\target\release\patmos.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\libmpv-2.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "licenses\mpv.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "licenses\README.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Patmos"; Filename: "{app}\patmos.exe"
Name: "{autodesktop}\Patmos"; Filename: "{app}\patmos.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\patmos.exe"; Description: "{cm:LaunchPatmos}"; Flags: nowait postinstall skipifsilent
; The in-app updater runs this installer silently with /RELAUNCH=1, so Patmos starts again.
Filename: "{app}\patmos.exe"; Flags: nowait runasoriginaluser; Check: RelaunchRequested

[Code]
// True for `/RELAUNCH=1`, which the in-app updater passes (see patmos-update).
function RelaunchRequested: Boolean;
begin
  Result := ExpandConstant('{param:RELAUNCH|0}') = '1';
end;

// Close a running Patmos so the exe is not locked. Patmos has no watchdog to restart it.
procedure StopPatmos;
var
  ResultCode: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM patmos.exe', '', SW_HIDE,
       ewWaitUntilTerminated, ResultCode);
  Sleep(1000);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopPatmos;
  Result := '';
end;

function InitializeUninstall(): Boolean;
begin
  StopPatmos;
  Result := True;
end;

// vulkan-1.dll comes with the GPU driver. Ask to continue if it is missing; silent installs skip this.
function InitializeSetup(): Boolean;
begin
  Result := True;
  if not WizardSilent then
  begin
    if not FileExists(ExpandConstant('{sys}\vulkan-1.dll')) then
      Result := MsgBox(CustomMessage('VulkanLoaderMissing'), mbConfirmation, MB_YESNO) = IDYES;
  end;
end;
