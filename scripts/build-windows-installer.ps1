<#
.SYNOPSIS
Build the Windows Inno Setup installer for Notes Starter.

.DESCRIPTION
Run from any directory. Builds the release EXE unless -SkipBuild is given,
stages it in dist\windows, and compiles packaging\windows\notes-starter.iss
into dist\notes-starter-<version>-windows-setup.exe.

.PARAMETER Version
Version string shown in Setup and in the output filename.

.PARAMETER SkipBuild
Use the existing target\release\notes-starter.exe (CI already built it).
#>
param(
    [string]$Version = "0.4.0",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $root

if (-not $SkipBuild) {
    Write-Host "Building release EXE..."
    cargo build --release -p app-egui
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
}

$exe = Join-Path $root "target\release\notes-starter.exe"
if (-not (Test-Path $exe)) { throw "missing $exe (build first or drop -SkipBuild)" }

$stage = Join-Path $root "dist\windows"
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item $exe $stage -Force
Copy-Item (Join-Path $root "README.md"), (Join-Path $root "LICENSE") $stage -Force

$iscc = $null
$cmd = Get-Command iscc -ErrorAction SilentlyContinue
if ($cmd) { $iscc = $cmd.Source }
foreach ($candidate in @(
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
)) {
    if (-not $iscc -and $candidate -and (Test-Path $candidate)) { $iscc = $candidate }
}
if (-not $iscc) { throw "Inno Setup compiler not found; install with: choco install innosetup -y" }

$iss = Join-Path $root "packaging\windows\notes-starter.iss"
Write-Host "Compiling installer with $iscc (version $Version)..."
& $iscc "/DMyAppVersion=$Version" $iss
if ($LASTEXITCODE -ne 0) { throw "Inno Setup compilation failed" }

$setup = Get-ChildItem (Join-Path $root "dist\*-windows-setup.exe") | Select-Object -First 1
if (-not $setup) { throw "installer was not produced" }
Write-Host "Installer: $($setup.FullName)"
