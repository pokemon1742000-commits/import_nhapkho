; Inno Setup script for Phieu Nhap Kho
; Build from this directory with ISCC.exe PhieuNhapKho.iss

#define AppName "Phieu Nhap Kho"
#define AppVersion "1.0.0"

[Setup]
AppId={{9158E980-AAF5-499D-8D0D-EDCCEF8DB47A}}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=Phieu Nhap Kho
DefaultDirName={localappdata}\PhieuNhapKho
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
OutputDir=..\dist
OutputBaseFilename=Phieu_nhap_kho_setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=none
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
UninstallDisplayName={#AppName}
VersionInfoVersion=1.0.0.0
VersionInfoDescription=Installer for {#AppName}
VersionInfoCompany=Phieu Nhap Kho

[Tasks]
Name: "desktopicon"; Description: "Tạo shortcut trên Desktop"; GroupDescription: "Tùy chọn bổ sung:"

[Files]
Source: "..\dist\Phieu_nhap_kho_preview.exe"; DestDir: "{app}"; DestName: "Phieu_nhap_kho.exe"; Flags: ignoreversion
Source: "..\template\Thamkhao.xlsx"; DestDir: "{app}"; Flags: ignoreversion
Source: "HUONG_DAN.txt"; DestDir: "{app}"; DestName: "HUONG_DAN.txt"; Flags: ignoreversion

[Dirs]
Name: "{app}\previews"; Flags: uninsneveruninstall

[Icons]
Name: "{userdesktop}\{#AppName}"; Filename: "{app}\Phieu_nhap_kho.exe"; Tasks: desktopicon
Name: "{userprograms}\{#AppName}"; Filename: "{app}\Phieu_nhap_kho.exe"
Name: "{userprograms}\Gỡ cài đặt {#AppName}"; Filename: "{uninstallexe}"

[Run]
Filename: "{app}\Phieu_nhap_kho.exe"; Description: "Mở Phieu Nhap Kho"; Flags: nowait postinstall skipifsilent
