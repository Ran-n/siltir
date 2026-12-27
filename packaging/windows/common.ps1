<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:25.061616
+ Revised: 	2026/12/27 19:49:25.061616
#>

# Shared by the scripts in this folder. Dot-source it: . "$PSScriptRoot\common.ps1"
# Works in Windows PowerShell 5.1. The caller sets ErrorActionPreference.

$Target = 'windows-x86_64'
$Root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path

function Get-AppVersion {
    $metadata = & cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed' }
    $package = $metadata.packages | Where-Object { $_.name -eq 'siltir' } | Select-Object -First 1
    if (-not $package) { throw 'the workspace has no siltir package' }
    return [string]$package.version
}

function Get-AssetName {
    # Every file that is handed out carries its version, its target and its form.
    param([Parameter(Mandatory = $true)][ValidateSet('portable', 'setup')][string]$Form)
    return "siltir-$(Get-AppVersion)-$Target-$Form.exe"
}
