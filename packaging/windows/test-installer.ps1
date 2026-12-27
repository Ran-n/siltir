<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:25.156451
+ Revised: 	2026/12/27 19:49:25.156451
#>

# Installs the setup in dist\ silently for this user, checks it, installs it again, and removes it.
# It refuses to run where Siltir is already installed.

param([string]$OutputDir = 'dist')

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\common.ps1"
Set-Location $Root

$record = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{7C0D5A52-3B0E-4E0B-9C5E-2C6F1B7A9D41}_is1'
$shortcuts = @(
    (Join-Path ([Environment]::GetFolderPath('Programs')) 'Siltir.lnk'),
    (Join-Path ([Environment]::GetFolderPath('Desktop')) 'Siltir.lnk')
)
foreach ($taken in @("HKCU:\$record", "HKLM:\$record") + $shortcuts) {
    if (Test-Path $taken) { throw "Siltir is already installed here: $taken" }
}

$setup = Join-Path $Root "$OutputDir\$(Get-AssetName -Form setup)"
$folder = Join-Path $Root 'target\installer-test'
if (Test-Path $folder) { throw "$folder is left from an earlier run" }

function Invoke-Quietly([string]$Program, [string[]]$Arguments) {
    $run = Start-Process -FilePath $Program -ArgumentList $Arguments -Wait -PassThru
    if ($run.ExitCode -ne 0) { throw "$Program ended with $($run.ExitCode)" }
}

$silent = '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART'
try {
    foreach ($round in 1, 2) {
        # The second time it has to find the mode and the folder by itself.
        $where = if ($round -eq 1) { '/CURRENTUSER', "/DIR=`"$folder`"", '/TASKS=desktopicon' } else { @() }
        Invoke-Quietly $setup ($silent + $where)
        $entry = Get-ItemProperty "HKCU:\$record"
        if ($entry.DisplayName -ne 'Siltir') { throw "it is listed as $($entry.DisplayName)" }
        if ($entry.DisplayVersion -ne (Get-AppVersion)) { throw "it is listed with version $($entry.DisplayVersion)" }
        $said = (& "$folder\siltir.exe" --version | Out-String).Trim()
        if ($said -ne "Siltir $($entry.DisplayVersion)") { throw "--version says '$said'" }
        foreach ($shortcut in $shortcuts) {
            $aim = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut).TargetPath
            if ($aim -ne "$folder\siltir.exe") { throw "$shortcut points at '$aim'" }
        }
    }
} finally {
    if (Test-Path "$folder\unins000.exe") { Invoke-Quietly "$folder\unins000.exe" $silent }
}
# The uninstaller deletes itself a moment after it ends.
for ($wait = 0; (Test-Path $folder) -and $wait -lt 50; $wait++) { Start-Sleep -Milliseconds 100 }
foreach ($left in @($folder, "HKCU:\$record") + $shortcuts) {
    if (Test-Path $left) { throw "uninstalling left $left" }
}
Write-Output 'The setup installs, installs again and uninstalls cleanly.'
