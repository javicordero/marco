; Instalador por usuario de Marco (Inno Setup 6).
;
; Requiere Inno Setup 6.3 o superior por ArchitecturesAllowed=x64compatible.
;
; Compilar desde la raíz del repositorio, después de `cargo build --release --locked`:
;   .\packaging\build-installer.ps1
; O directamente con ISCC (build-installer.ps1 además copia antes las DLL
; del runtime VC++ a packaging\redist\):
;   & "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" packaging\marco.iss
; Si Inno se instaló para todos los usuarios, usar
; "$env:ProgramFiles(x86)\Inno Setup 6\ISCC.exe".
;
; El resultado queda en packaging\out\.
;
; Instalación por usuario, sin administrador ni UAC, en la ruta fija
; %LOCALAPPDATA%\Programs\marco. El nombre de carpeta en minúscula es
; intencionado: debe coincidir exactamente con la ruta que espera el
; actualizador integrado (rune_updater::entry("marco", ...) busca
; Programs\marco). Sin servicios, tareas programadas, cambios de PATH ni
; asociaciones de archivos.
;
; Runtime VC++: el OCR embebido enlaza C++ con /MD, así que marco.exe
; importa MSVCP140.dll, VCRUNTIME140.dll y VCRUNTIME140_1.dll (comprobado
; sobre el artefacto de CI). Para que arranque en un Windows limpio sin el
; VC++ Redistributable, el instalador deja esas tres DLL junto al
; ejecutable (copia lado a lado redistribuible de Microsoft;
; build-installer.ps1 las prepara en packaging\redist\).
;
; Sin firma Authenticode: Windows puede mostrar el aviso de SmartScreen.
; La firma Ed25519 del manifiesto del actualizador no es firma de Windows.
;
; Al desinstalar solo se limpia el contenido conocido del actualizador
; (.marco-updates); los datos de la aplicación (%LOCALAPPDATA%\marco: la
; caché de datos OCR y las preferencias) no se borran.

#define AppName "Marco"
#define AppVersion "0.2.0-beta.3"
#define AppVersionNumeric "0.2.0.2"
#define AppPublisher "Javier Cordero"
#define AppExeName "marco.exe"

[Setup]
; AppId estable: no cambiar entre versiones (identifica la instalación y la
; entrada de desinstalación).
AppId={{ACC034DB-CED4-40AA-A17F-B8EA110553BE}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion} (beta)
AppPublisher={#AppPublisher}
DefaultDirName={localappdata}\Programs\marco
DisableDirPage=yes
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
AllowNoIcons=yes
; Instalación por usuario, sin UAC. Se impide el cambio a "todos los usuarios".
PrivilegesRequired=lowest
; Vacío: no se permite elevar ni cambiar a una instalación compartida.
PrivilegesRequiredOverridesAllowed=
; x64 nativo y ARM64 con emulación x64. Bloquea Windows de 32 bits.
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
; No usar Restart Manager para cerrar Marco a la fuerza.
CloseApplications=no
RestartApplications=no
; No recordar la selección de tareas de instalaciones anteriores.
UsePreviousTasks=no
UsePreviousAppDir=yes
ChangesAssociations=no
ChangesEnvironment=no
OutputDir=out
OutputBaseFilename=Marco-{#AppVersion}-x64-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Selector de idioma antes que cualquier otra página. English va primero en
; [Languages] y LanguageDetectionMethod=none impide que Inno preseleccione el
; idioma de Windows (en un Windows en español, uilanguage elegiría Spanish).
; UsePreviousLanguage=no evita que una ejecución anterior cambie la preselección.
ShowLanguageDialog=yes
LanguageDetectionMethod=none
UsePreviousLanguage=no
UninstallDisplayName={#AppName} {#AppVersion} (x64)
; Icono de marca del instalador y del desinstalador. La ruta es relativa a
; SourceDir (la carpeta de este .iss); el .ico lo genera
; packaging\icons\build-icons.py desde el PNG oficial. Los accesos usan el
; icono embebido en el ejecutable (build.rs + marco.rc).
SetupIconFile=windows\marco.ico
UninstallDisplayIcon={app}\{#AppExeName}
VersionInfoVersion={#AppVersionNumeric}
VersionInfoProductVersion={#AppVersionNumeric}
VersionInfoCompany={#AppPublisher}
VersionInfoDescription={#AppName} Setup
VersionInfoProductName={#AppName}
; Firma Authenticode opcional, pendiente de certificado y de configurar un
; SignTool llamado "signtool". No activar hasta probarlo:
;SignTool=signtool
;SignedUninstaller=yes

[Languages]
; English primero: con LanguageDetectionMethod=none, Inno preselecciona el
; primer idioma de la lista (ver [Setup]), aunque Windows esté en español.
; Spanish sigue disponible en el selector. /LANG=english|spanish fuerza el
; idioma en instalaciones silenciosas.
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "windows\marco.ico"; DestDir: "{app}"; Flags: ignoreversion
; Runtime VC++ lado a lado (ver la cabecera). Los prepara
; build-installer.ps1 en packaging\redist\ desde System32.
Source: "redist\MSVCP140.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "redist\VCRUNTIME140.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "redist\VCRUNTIME140_1.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "TERCEROS.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion recursesubdirs createallsubdirs

[UninstallDelete]
Type: files; Name: "{app}\.marco-updates\apply.exe"
Type: files; Name: "{app}\.marco-updates\booted"
Type: files; Name: "{app}\.marco-updates\download"
Type: files; Name: "{app}\.marco-updates\error"
Type: files; Name: "{app}\.marco-updates\host.tmp"
Type: files; Name: "{app}\.marco-updates\instances"
Type: files; Name: "{app}\.marco-updates\manifest"
Type: files; Name: "{app}\.marco-updates\manifest.tmp"
Type: files; Name: "{app}\.marco-updates\manual"
Type: files; Name: "{app}\.marco-updates\next"
Type: files; Name: "{app}\.marco-updates\on-quit"
Type: files; Name: "{app}\.marco-updates\payload"
Type: files; Name: "{app}\.marco-updates\previous"
Type: files; Name: "{app}\.marco-updates\worker"
Type: dirifempty; Name: "{app}\.marco-updates"

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Comment: "{#AppName}"
Name: "{group}\{cm:UninstallProgram,{#AppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
; Opcional y desmarcado.
Filename: "{app}\{#AppExeName}"; WorkingDir: "{app}"; Description: "{cm:RunOpenApp}"; Flags: postinstall nowait skipifsilent unchecked

[CustomMessages]
; Textos propios del instalador en ambos idiomas. English es el idioma por
; defecto; Spanish se elige en el selector.
english.RunOpenApp=Open Marco
spanish.RunOpenApp=Abrir Marco