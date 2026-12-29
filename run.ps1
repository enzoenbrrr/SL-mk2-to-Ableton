<#
.SYNOPSIS
    Launches the native Rust SL mk2 <-> Ableton Live 12 engine manually (for debugging/CLI flags).

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\run.ps1
    powershell -ExecutionPolicy Bypass -File .\run.ps1 --pace-ms 1
    powershell -ExecutionPolicy Bypass -File .\run.ps1 --list
    powershell -ExecutionPolicy Bypass -File .\run.ps1 --verbose
#>
$ErrorActionPreference = "Stop"

$scriptRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$rustDir = Join-Path $scriptRoot "sl_mk2_bridge_rs"
$exePath = Join-Path $rustDir "target\release\sl-mk2-ableton.exe"
$prebuiltExe = Join-Path $scriptRoot "sl-mk2-ableton.exe"

if ((-not (Test-Path $exePath)) -and (Test-Path $prebuiltExe)) {
    $exePath = $prebuiltExe
}

if (-not (Test-Path $exePath)) {
    Write-Host "Binary not found, building Rust engine..." -ForegroundColor Yellow
    $vcvars = Get-Item "C:\Program Files*\Microsoft Visual Studio\*\*\VC\Auxiliary\Build\vcvars64.bat" -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending |
        Select-Object -First 1
    if ($vcvars -and -not (Get-Command "link.exe" -ErrorAction SilentlyContinue)) {
        $envLines = cmd /c "`"$($vcvars.FullName)`" >nul 2>&1 && set"
        foreach ($line in $envLines) {
            if ($line -match "^([^=]+)=(.*)$") {
                [System.Environment]::SetEnvironmentVariable($matches[1], $matches[2], "Process")
            }
        }
    }
    Push-Location $rustDir
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } finally {
        Pop-Location
    }
}

& $exePath @args
