param(
    [string]$Iscc = "",
    [string]$RedistDir = "",
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'

# Raíz del repositorio: este script vive en packaging\.
$RepoRoot = Split-Path $PSScriptRoot -Parent
Set-Location $RepoRoot

# Ejecuta un comando nativo sin que su salida por stderr (cargo, ISCC) aborte el
# script por ErrorActionPreference = 'Stop'. Deja el código en NativeExitCode.
function Invoke-Native {
    param([scriptblock]$Command)
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        & $Command
    } finally {
        $ErrorActionPreference = $previous
    }
    $script:NativeExitCode = $LASTEXITCODE
}

if (-not $SkipBuild) {
    Write-Host 'Compilando binario release: cargo build --release --locked'
    Invoke-Native { cargo build --release --locked }
    if ($script:NativeExitCode -ne 0) {
        Write-Error "cargo build falló con código $script:NativeExitCode." -ErrorAction Continue
        exit $script:NativeExitCode
    }
}

# Runtime VC++ lado a lado: marco.exe importa MSVCP140.dll, VCRUNTIME140.dll
# y VCRUNTIME140_1.dll porque el OCR embebido (Tesseract C++) se enlaza con
# /MD, además del runtime dinámico de Rust. Sin esas DLL en un Windows limpio
# el ejecutable no arranca ("MSVCP140.dll no se encuentra"). Se copian las
# tres DLL redistribuibles a packaging\redist\ para que el .iss las deje
# junto a marco.exe; instalar el VC++ Redistributable por máquina exigiría
# elevación y rompería el modelo por usuario sin UAC.
$redistTarget = Join-Path $PSScriptRoot 'redist'
New-Item -ItemType Directory -Force -Path $redistTarget | Out-Null
$redistNames = @('MSVCP140.dll', 'VCRUNTIME140.dll', 'VCRUNTIME140_1.dll')
$redistSearch = @()
if ($RedistDir) {
    $redistSearch += $RedistDir
}
if ($env:WINDIR) {
    $redistSearch += Join-Path $env:WINDIR 'System32'
}
foreach ($name in $redistNames) {
    $source = $null
    foreach ($dir in $redistSearch) {
        $candidate = Join-Path $dir $name
        if (Test-Path -LiteralPath $candidate -PathType Leaf) {
            $source = $candidate
            break
        }
    }
    if (-not $source) {
        Write-Error ("No se encontró {0} en {1}. Instala el VC++ Redistributable x64 o pasa -RedistDir <carpeta con las DLL>." -f $name, ($redistSearch -join '; ')) -ErrorAction Continue
        exit 1
    }
    Copy-Item -LiteralPath $source -Destination (Join-Path $redistTarget $name) -Force
    $version = (Get-Item -LiteralPath $source).VersionInfo.FileVersion
    Write-Host ("Runtime VC++: {0} ({1}) desde {2}" -f $name, $version, $source)
}

# Localiza ISCC.exe: parámetro, instalación por usuario, instalaciones
# compartidas y, por último, PATH.
$isccPath = $null
if ($Iscc) {
    if (Test-Path -LiteralPath $Iscc -PathType Leaf) {
        $isccPath = (Resolve-Path -LiteralPath $Iscc).Path
    } else {
        Write-Error "No existe el ISCC indicado: $Iscc" -ErrorAction Continue
        exit 1
    }
} else {
    $candidates = @()
    if ($env:LOCALAPPDATA) {
        $candidates += Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'
    }
    if (${env:ProgramFiles(x86)}) {
        $candidates += Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
    }
    if ($env:ProgramFiles) {
        $candidates += Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe'
    }
    foreach ($candidate in $candidates) {
        if (Test-Path -LiteralPath $candidate -PathType Leaf) {
            $isccPath = $candidate
            break
        }
    }
    if (-not $isccPath) {
        $command = Get-Command iscc -ErrorAction SilentlyContinue
        if ($command) {
            $isccPath = $command.Source
        }
    }
    if (-not $isccPath) {
        Write-Error 'No se encontró ISCC.exe. Instala Inno Setup 6 o pasa -Iscc <ruta>.' -ErrorAction Continue
        exit 1
    }
}

Write-Host "Compilando instalador con ISCC: $isccPath"
Invoke-Native { & $isccPath 'packaging\marco.iss' }
if ($script:NativeExitCode -ne 0) {
    Write-Error "ISCC falló con código $script:NativeExitCode." -ErrorAction Continue
    exit $script:NativeExitCode
}

# Artefacto más reciente generado en packaging\out\.
$outDir = Join-Path $RepoRoot 'packaging\out'
$artifact = $null
if (Test-Path -LiteralPath $outDir) {
    $artifact = Get-ChildItem -LiteralPath $outDir -Filter '*.exe' -File |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
}
if (-not $artifact) {
    Write-Error "ISCC terminó bien pero no hay ningún .exe en $outDir." -ErrorAction Continue
    exit 1
}

$hash = (Get-FileHash -LiteralPath $artifact.FullName -Algorithm SHA256).Hash
Write-Host ''
Write-Host 'Instalador generado:'
Write-Host ("  FullName: {0}" -f $artifact.FullName)
Write-Host ("  Length:   {0}" -f $artifact.Length)
Write-Host ("  SHA256:   {0}" -f $hash)
exit 0