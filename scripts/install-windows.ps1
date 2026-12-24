$ErrorActionPreference = "Stop"

Write-Host "VIGIL Windows Build & Installer" -ForegroundColor Yellow

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "Error: Rust (cargo) is not installed." -ForegroundColor Red
    Write-Host "Install it from https://rustup.rs and make sure the MSVC build tools are selected."
    exit 1
}

$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot
try {
    Write-Host "Building release binary (cargo build --release)..." -ForegroundColor Cyan
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed with exit code $LASTEXITCODE"
    }

    $InstallDir = Join-Path $env:LOCALAPPDATA "Vigil"
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

    $SourceBin = Join-Path $RepoRoot "target\release\vigil.exe"
    $TargetBin = Join-Path $InstallDir "vigil.exe"
    Copy-Item -Force $SourceBin $TargetBin

    Write-Host "Installed to: $TargetBin" -ForegroundColor Green

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($null -eq $UserPath) { $UserPath = "" }
    $PathParts = $UserPath -split ";" | Where-Object { $_ -ne "" }
    if ($PathParts -notcontains $InstallDir) {
        Write-Host ""
        Write-Host "To run 'vigil' from any terminal, add it to your user PATH:" -ForegroundColor Yellow
        Write-Host "  [Environment]::SetEnvironmentVariable('Path', `"$UserPath;$InstallDir`", 'User')"
        Write-Host ""
        Write-Host "Or launch directly now:"
        Write-Host "  & '$TargetBin'"
    } else {
        Write-Host "Ready! Run 'vigil' (GUI) or 'vigil tui' (terminal) in any new shell." -ForegroundColor Green
    }
} finally {
    Pop-Location
}
