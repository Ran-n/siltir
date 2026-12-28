<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:25.061616
+ Revised: 	2026/12/28 02:18:32.673164
#>

# Shared by the scripts in this folder and in scripts\. Dot-source it: . "$PSScriptRoot\common.ps1"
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
    # The name the updater looks for, printed by siltir-asset-name, the one place it is made.
    param([Parameter(Mandatory = $true)][ValidateSet('portable', 'setup')][string]$Form)
    $output = & cargo run --quiet --release --locked -p siltir-asset-name -- $Target $Form
    if ($LASTEXITCODE -ne 0) { throw "siltir-asset-name failed for $Form" }
    return ([string](@($output) | Select-Object -Last 1)).Trim()
}

function Resolve-FullPath {
    # A path as given; a relative one is taken from $Root.
    param(
        [Parameter(Mandatory = $true)][string]$Root,
        [Parameter(Mandatory = $true)][string]$Path
    )
    if ([System.IO.Path]::IsPathRooted($Path)) { return [System.IO.Path]::GetFullPath($Path) }
    return [System.IO.Path]::GetFullPath((Join-Path $Root $Path))
}

function Assert-InsideDirectory {
    # Throws unless $Path is strictly inside $Directory, so no script deletes anything outside it.
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string]$Directory
    )
    $fullPath = [System.IO.Path]::GetFullPath($Path).TrimEnd('\')
    $fullDirectory = [System.IO.Path]::GetFullPath($Directory).TrimEnd('\') + '\'
    if (-not $fullPath.StartsWith($fullDirectory, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "refusing to touch ${fullPath}: it is not inside $Directory"
    }
}
