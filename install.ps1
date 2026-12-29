<#
.SYNOPSIS
    Installs the SL mk2 Link bridge (Python Remote Script + native Rust engine sl-mk2-ableton.exe)
    into Ableton Live 12 User Library\Remote Scripts.

    Compatible with Studiologic SL73 mk2, SL88 mk2, and SL88 GT mk2.

    - If a prebuilt sl-mk2-ableton.exe is present next to this script (GitHub Release ZIP),
      it is installed directly without needing Rust or Visual Studio.
    - Otherwise, it compiles sl_mk2_bridge_rs in release mode and installs the resulting binary.

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\install.ps1
    powershell -ExecutionPolicy Bypass -File .\install.ps1 -Rebuild
#>
param(
    [string]$UserLibraryPath = (Join-Path $env:USERPROFILE "Documents\Ableton\User Library"),
    [switch]$SkipBuild,
    [switch]$Rebuild
)

$ErrorActionPreference = "Stop"

$scriptRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$rustDir = Join-Path $scriptRoot "sl_mk2_bridge_rs"
$sourceDir = Join-Path $scriptRoot "SL_mk2_Link"
$remoteScriptsDir = Join-Path $UserLibraryPath "Remote Scripts"
$destDir = Join-Path $remoteScriptsDir "SL_mk2_Link"

$prebuiltExe = Join-Path $scriptRoot "sl-mk2-ableton.exe"
$builtExe = Join-Path $rustDir "target\release\sl-mk2-ableton.exe"

function Import-MsvcEnvIfNeeded {
    if (Get-Command "link.exe" -ErrorAction SilentlyContinue) {
        return
    }
    $vcvars = Get-Item "C:\Program Files*\Microsoft Visual Studio\*\*\VC\Auxiliary\Build\vcvars64.bat" -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending |
        Select-Object -First 1
    if (-not $vcvars) {
        Write-Warning "vcvars64.bat not found; attempting cargo build with current environment."
        return
    }
    Write-Host "Loading MSVC build environment ($($vcvars.FullName))..." -ForegroundColor DarkGray
    $envLines = cmd /c "`"$($vcvars.FullName)`" >nul 2>&1 && set"
    foreach ($line in $envLines) {
        if ($line -match "^([^=]+)=(.*)$") {
            [System.Environment]::SetEnvironmentVariable($matches[1], $matches[2], "Process")
        }
    }
}

# 0. Stop any currently running engine instance so the binary can be replaced cleanly
$running = Get-Process -Name "sl-mk2-ableton" -ErrorAction SilentlyContinue
if ($running) {
    Write-Host "Stopping running sl-mk2-ableton instance..." -ForegroundColor Yellow
    $running | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 300
}

# 1. Locate prebuilt binary or compile Rust engine from source
$exePath = $null
if ((Test-Path $prebuiltExe) -and (-not $Rebuild)) {
    $exePath = $prebuiltExe
    Write-Host "Using prebuilt engine: $exePath" -ForegroundColor Cyan
} elseif (-not $SkipBuild) {
    if (-not (Test-Path (Join-Path $rustDir "Cargo.toml"))) {
        Write-Error "Neither prebuilt sl-mk2-ableton.exe nor Rust source ($rustDir) was found."
        exit 1
    }
    Import-MsvcEnvIfNeeded
    Write-Host "Building native Rust engine (release)..." -ForegroundColor Cyan
    Push-Location $rustDir
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) {
            throw "Rust build failed (exit code $LASTEXITCODE)."
        }
    } finally {
        Pop-Location
    }
    $exePath = $builtExe
} else {
    $exePath = $builtExe
}

if (-not (Test-Path $exePath)) {
    Write-Error "Binary not found: $exePath (re-run without -SkipBuild)"
    exit 1
}

# 2. Install Python bridge + sl-mk2-ableton.exe into Ableton Live 12 User Library
if (-not (Test-Path $sourceDir)) {
    Write-Error "Source directory not found: $sourceDir"
    exit 1
}

if (-not (Test-Path $remoteScriptsDir)) {
    New-Item -ItemType Directory -Path $remoteScriptsDir -Force | Out-Null
}

if (Test-Path $destDir) {
    Remove-Item -Path $destDir -Recurse -Force
}
New-Item -ItemType Directory -Path $destDir -Force | Out-Null

Get-ChildItem -Path $sourceDir -Filter "*.py" | ForEach-Object {
    Copy-Item -Path $_.FullName -Destination (Join-Path $destDir $_.Name) -Force
}
Copy-Item -Path $exePath -Destination (Join-Path $destDir "sl-mk2-ableton.exe") -Force

Write-Host ""
Write-Host "============================================================" -ForegroundColor Green
Write-Host "  Installation complete (100% automatic launch)!" -ForegroundColor Green
Write-Host "  Ableton folder : $destDir" -ForegroundColor Green
Write-Host "============================================================" -ForegroundColor Green
Write-Host ""
Write-Host "Everything starts and stops automatically with Ableton Live:" -ForegroundColor Cyan
Write-Host "  1. Restart Ableton Live 12 (nothing else to launch)."
Write-Host "  2. Open Settings (Ctrl+,) -> Link, Tempo & MIDI:"
Write-Host "       - Control Surface : SL_mk2_Link"
Write-Host "       - Input           : None"
Write-Host "       - Output          : None"
Write-Host "  3. Under MIDI Ports:"
Write-Host "       - Input  'SL'          : Track ON  (normal keyboard mode)"
Write-Host "       - Input  'SL (Port 3)' : Track ON  (required for playing notes in App Mode!), Sync & Remote OFF"
Write-Host "       - Output 'SL (Port 3)' : all checkboxes OFF"
Write-Host "  4. On your SL mk2, press APP -> select 'Ableton Live'!"
Write-Host ""
