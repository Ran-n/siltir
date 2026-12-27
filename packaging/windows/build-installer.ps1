<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:24.968912
+ Revised: 	2026/12/27 19:49:24.968912
#>

# Builds the portable copy and the setup from a finished release build, into dist\:
#   cargo build --release --locked -p siltir
#   packaging\windows\build-installer.ps1
# Needs Inno Setup 6 (winget install JRSoftware.InnoSetup) and cargo-about (cargo install cargo-about).

param(
    [string]$Binary = 'target\release\siltir.exe',
    [string]$OutputDir = 'dist'
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\common.ps1"
Set-Location $Root

function Find-InnoCompiler {
    $command = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    foreach ($base in "$env:LOCALAPPDATA\Programs", ${env:ProgramFiles(x86)}, $env:ProgramFiles) {
        $candidate = Join-Path $base 'Inno Setup 6\ISCC.exe'
        if (Test-Path -LiteralPath $candidate -PathType Leaf) { return $candidate }
    }
    throw 'Inno Setup 6 was not found. Install it with: winget install JRSoftware.InnoSetup'
}

$exe = [System.IO.Path]::GetFullPath((Join-Path $Root $Binary))
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "no program at $exe; build it first" }
$out = [System.IO.Path]::GetFullPath((Join-Path $Root $OutputDir))
New-Item -ItemType Directory -Force -Path $out | Out-Null

$version = Get-AppVersion
$portable = Join-Path $out (Get-AssetName -Form portable)
Copy-Item -LiteralPath $exe -Destination $portable -Force

# The licences of every library in the program, which have to come with it.
$licences = Join-Path $Root 'target\third-party.txt'
& cargo about generate -c packaging/licences/about.toml packaging/licences/third-party.hbs -o $licences
if ($LASTEXITCODE -ne 0) { throw "cargo about failed with exit code $LASTEXITCODE" }

$setup = Join-Path $out (Get-AssetName -Form setup)
$defines = @(
    "/DAppVersion=$version",
    "/DNumericVersion=$(($version -split '[-+]')[0])",
    "/DOutputName=$([System.IO.Path]::GetFileNameWithoutExtension($setup))",
    "/DOutputDir=$out",
    "/DSourceExe=$exe",
    "/DLicences=$licences"
)
& (Find-InnoCompiler) /Q @defines (Join-Path $PSScriptRoot 'siltir.iss') | Out-Host
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed with exit code $LASTEXITCODE" }
if (-not (Test-Path -LiteralPath $setup -PathType Leaf)) { throw "Inno Setup finished, but $setup is not there" }
Write-Output $portable
Write-Output $setup
