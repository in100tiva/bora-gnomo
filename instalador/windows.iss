; Instalador do Windows. ISCC /DVersao=1.0.0 /DPrograma=C:\...\bora-gnomo.exe /O<saída> instalador\windows.iss
; Instala só para quem está usando, por isso não pede senha de administrador.
#define Nome "Bora, Gnomo!"

[Setup]
AppId={{6F0B7C5E-3D0A-4B7B-9B0E-5C1D6C0E7A41}
AppName={#Nome}
AppVersion={#Versao}
AppVerName={#Nome} {#Versao}
AppPublisher=in100tiva
VersionInfoVersion={#Versao}
DefaultDirName={autopf}\Bora Gnomo
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\crates\jogo\icone.ico
UninstallDisplayIcon={app}\bora-gnomo.exe
OutputBaseFilename=bora-gnomo-{#Versao}-windows
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "atalho"; Description: "{cm:CreateDesktopIcon}"

[Files]
Source: "{#Programa}"; DestDir: "{app}"; DestName: "bora-gnomo.exe"; Flags: ignoreversion
Source: "LICENCAS.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#Nome}"; Filename: "{app}\bora-gnomo.exe"
Name: "{autodesktop}\{#Nome}"; Filename: "{app}\bora-gnomo.exe"; Tasks: atalho

[Run]
Filename: "{app}\bora-gnomo.exe"; Description: "{cm:LaunchProgram,{#StringChange(Nome, ',', '%2c')}}"; Flags: nowait postinstall skipifsilent

; Sai o que o jogo refaz sozinho. A vila do jogador fica, para o dia em que ele instalar de novo.
[UninstallDelete]
Type: filesandordirs; Name: "{app}\dados\acervo"
Type: files; Name: "{app}\dados\tex*.bin"
Type: files; Name: "{app}\dados\.aberto"
Type: dirifempty; Name: "{app}\dados"
Type: dirifempty; Name: "{app}"
