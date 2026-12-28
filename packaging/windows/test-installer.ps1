<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:25.156451
+ Revised: 	2026/12/28 19:51:14.171469
#>

# Tests the Windows setup silently: refuses to run while Siltir is installed on this account, then installs,
# reinstalls over itself, in each language and over a running copy, runs the update route the app uses (wait for the closing copy,
# renew the shortcut spelling, delete the note, reopen the app; and give up on a copy that doesn't close, or one open in
# another person's session), refuses to uninstall a running copy, and uninstalls, checking that nothing is left. That copy is this user's alone; only its
# first install says so, so the later runs also show that Setup keeps the mode. With administrator rights it then installs
# as a new user would, for all users, reinstalls over that, and uninstalls it.
#
#   powershell -File packaging\windows\test-installer.ps1 [-Installer <setup.exe>]
#
# -Installer defaults to dist\<the setup's asset name>. Everything happens in a scratch folder under target\, with
# the desktop shortcut on. Every copy the test starts keeps its worlds and settings in a scratch folder (SILTIR_DATA_DIR), never
# in your own, and opens in a window. A failure keeps Setup's logs in target\installer-test-logs. Exit code 0 means every step passed.
param(
    [string]$Installer
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\common.ps1"
Set-Location $Root

$AppId = '{7C0D5A52-3B0E-4E0B-9C5E-2C6F1B7A9D41}'
$DisplayName = 'Siltir'
$UninstallKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\${AppId}_is1"
$AllUsersKey = "HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\${AppId}_is1"
$buildRoot = Join-Path $Root 'target'
$scratch = Join-Path $buildRoot 'installer-test'
$installDir = Join-Path $scratch 'siltir'
$exePath = Join-Path $installDir 'siltir.exe'
$uninstaller = Join-Path $installDir 'unins000.exe'
$dataDir = Join-Path $scratch 'data'
$silent = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')

Add-Type -Namespace Win32 -Name Mutex -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
public static extern System.IntPtr OpenMutexW(uint access, bool inherit, string name);
[DllImport("kernel32.dll")]
public static extern bool CloseHandle(System.IntPtr handle);
'@

function Assert-That([bool]$condition, [string]$message) {
    if (-not $condition) { throw "installer test failed: $message" }
}

function Get-Shortcuts {
    @{
        StartMenu = Join-Path ([Environment]::GetFolderPath('Programs')) "$DisplayName.lnk"
        Desktop   = Join-Path ([Environment]::GetFolderPath('Desktop')) "$DisplayName.lnk"
    }
}

function Get-ShortcutTarget([string]$path) {
    (New-Object -ComObject WScript.Shell).CreateShortcut($path).TargetPath
}

function Remove-Scratch {
    $full = [IO.Path]::GetFullPath($scratch)
    $inside = [IO.Path]::GetFullPath($buildRoot).TrimEnd('\') + '\'
    if (-not $full.StartsWith($inside, [StringComparison]::OrdinalIgnoreCase)) {
        throw "refusing to delete ${full}: it is outside ${inside}"
    }
    # A copy just stopped can hold its program for a moment after it ends.
    foreach ($try in 1..10) {
        if (-not (Test-Path $full)) { return }
        try { Remove-Item -Recurse -Force -Confirm:$false $full -ErrorAction Stop; return }
        catch { if ($try -eq 10) { throw } else { Start-Sleep -Milliseconds 500 } }
    }
}

function Invoke-Setup([string[]]$arguments, [string]$setup) {
    $process = Start-Process -FilePath $setup -ArgumentList $arguments -Wait -PassThru
    Assert-That ($process.ExitCode -eq 0) "setup exited with $($process.ExitCode)"
}

function Invoke-Uninstall {
    (Start-Process -FilePath $uninstaller -ArgumentList $silent -Wait -PassThru).ExitCode
}

# The running mark of a copy in the scratch folder: the mutex the uninstaller and Setup check (folder_mutex_name in
# crates/platform/desktop/src/running_mark.rs). A copy running elsewhere has another name.
function Get-MarkName {
    # A-Z only, as Inno Setup's Lowercase and the app's to_ascii_lowercase do.
    $folder = [regex]::Replace($installDir, '[A-Z]', { param($m) $m.Value.ToLowerInvariant() }).Replace('\', '/').Replace(',', ';').TrimEnd('/')
    "siltir-running:$folder"
}

# Whether that mark exists in this session, or with -Name 'Global\...' in the whole computer.
function Test-RunningMark([string]$Name = (Get-MarkName)) {
    # SYNCHRONIZE access is enough to see that it exists.
    $handle = [Win32.Mutex]::OpenMutexW(0x00100000, $false, $Name)
    if ($handle -eq [IntPtr]::Zero) { return $false }
    [Win32.Mutex]::CloseHandle($handle) | Out-Null
    $true
}

function Get-ScratchCopies {
    @(Get-CimInstance Win32_Process -Filter "Name = 'siltir.exe'" | Where-Object { $_.ExecutablePath -ieq $exePath })
}

# Starts the installed program on the scratch settings and waits until it marks itself running and its window is open.
# Before that there is nothing yet that Setup could ask to close.
function Start-Installed {
    $process = Start-Process -FilePath $exePath -PassThru
    $deadline = (Get-Date).AddSeconds(20)
    while (-not (Test-RunningMark) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (Test-RunningMark) 'the installed program never marked itself running'
    Assert-That (Test-RunningMark "Global\$(Get-MarkName)") 'other sessions can''t see that the installed program is running'
    $deadline = (Get-Date).AddSeconds(60)
    while ($process.MainWindowTitle -ne $DisplayName -and -not $process.HasExited -and (Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 250
        $process.Refresh()
    }
    Assert-That ($process.MainWindowTitle -eq $DisplayName) 'the installed program never opened its window'
    $process
}

# Stops a copy the test started, and waits for it; a refused kill is retried by id. On a busy computer the graphics
# driver can take a while to let go of a copy that is still starting.
function Stop-Installed($process) {
    if ($process -and -not $process.HasExited) {
        try { $process.Kill() }
        catch {
            Write-Output "the test copy $($process.Id) refused the kill ($($_.Exception.Message)); stopping it by id"
            Stop-Process -Id $process.Id -Force
        }
        Assert-That ($process.WaitForExit(60000)) "the test copy $($process.Id) didn't stop"
    }
}

# Starts Setup the way the app's own update does (crates/model/update/src/install/setup.rs): silent, into the scratch
# folder, with the note the setup deletes when it finishes, and the wait for the closing copy.
function Start-Update([int]$wait, [string]$note = $updateNote) {
    $arguments = $silent + @("`"/DIR=$installDir`"", "`"/LOG=$updates\setup.log`"", "`"/PENDING=$note`"", "/WAITQUIT=$wait")
    Start-Process -FilePath $Installer -ArgumentList $arguments -PassThru
}

# The copy Setup reopened: running from the install folder, exactly one.
function Wait-Reopened {
    $deadline = (Get-Date).AddSeconds(20)
    while (-not (Test-RunningMark) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (Test-RunningMark) 'setup didn''t reopen the app'
    # @(): a single CIM object, unrolled from the function's output, has no Count in Windows PowerShell 5.1
    $copies = @(Get-ScratchCopies)
    Assert-That ($copies.Count -eq 1) "$($copies.Count) copies run from $installDir"
    Get-Process -Id $copies[0].ProcessId
}

# The language the installed game opens in: it takes over the installer's as it starts, and writes it in its settings.
function Assert-Language([string]$expected, [string]$when) {
    $copy = Start-Installed
    Stop-Installed $copy
    $settings = Get-Content (Join-Path $dataDir 'settings.json') -Raw | ConvertFrom-Json
    Assert-That ($settings.language -eq $expected) "${when}: the game is in '$($settings.language)', expected '$expected'"
}

# What the game does when a player picks a language in it.
function Set-GameLanguage([string]$code) {
    $path = Join-Path $dataDir 'settings.json'
    $settings = Get-Content $path -Raw | ConvertFrom-Json
    $settings.language = $code
    [IO.File]::WriteAllText($path, ($settings | ConvertTo-Json -Depth 5))
}

function Test-Installed {
    Assert-That (Test-Path $exePath) "$exePath is missing"
    $record = Get-ItemProperty $UninstallKey
    Assert-That ($record.DisplayName -eq $DisplayName) "the record is named '$($record.DisplayName)'"
    Assert-That ($record.DisplayVersion -eq $version) "the record says $($record.DisplayVersion), the manifest $version"
    foreach ($shortcut in $shortcuts.Values) {
        Assert-That (Test-Path $shortcut) "$shortcut is missing"
        $target = Get-ShortcutTarget $shortcut
        Assert-That ($target -ieq $exePath) "$shortcut points at $target"
    }
    $printed = (& $exePath --version | Out-String).Trim()
    Assert-That ($printed -eq "$DisplayName $version") "--version printed '$printed', expected '$DisplayName $version'"
    $details = (Get-Item $exePath).VersionInfo
    Assert-That ($details.ProductVersion -eq $version) "the program's details say $($details.ProductVersion), the manifest $version"
    Assert-That ($details.CompanyName -eq 'Breren') "the program's company is '$($details.CompanyName)'"
    Assert-That ($details.FileDescription -eq $DisplayName) "Task Manager would show '$($details.FileDescription)'"
}

# Uninstalling goes on in a copy of the uninstaller after it exits: waits until it is done.
function Wait-Gone([string]$folder) {
    $deadline = (Get-Date).AddSeconds(20)
    while ((Test-Path $folder) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (-not (Test-Path $folder)) "files were left in $folder"
}

function Assert-AllUsers([string]$folder, [string]$shortcut) {
    Assert-That (Test-Path (Join-Path $folder 'siltir.exe')) "$folder has no program"
    Assert-That ((Get-ItemProperty $AllUsersKey).DisplayVersion -eq $version) 'the all-users record has another version'
    Assert-That (-not (Test-Path $UninstallKey)) 'an all-users install wrote this user''s record'
    Assert-That (Test-Path $shortcut) "$shortcut is missing"
}

# A silent install that chooses nothing is for all users: Program Files, the machine's record and Start menu.
function Test-AllUsers {
    $folder = Join-Path $env:ProgramFiles $DisplayName
    $shortcut = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) "$DisplayName.lnk"
    $remover = Join-Path $folder 'unins000.exe'
    try {
        foreach ($time in 'install', 'reinstall') {
            Invoke-Setup $silent $Installer
            Assert-AllUsers $folder $shortcut
        }
    }
    finally {
        if (Test-Path $remover) { Start-Process -FilePath $remover -ArgumentList $silent -Wait }
    }
    Wait-Gone $folder
    foreach ($left in $AllUsersKey, $shortcut) { Assert-That (-not (Test-Path $left)) "$left was left" }
}

function Stop-ScratchCopies {
    foreach ($copy in Get-ScratchCopies) {
        try { Stop-Process -Id $copy.ProcessId -Force }
        catch { Write-Warning "a copy of the test ($($copy.ProcessId)) couldn't be stopped: $_" }
    }
}

# --- before anything is installed ---------------------------------------------------------------

$version = Get-AppVersion
if (-not $Installer) { $Installer = Join-Path $Root "dist\$(Get-AssetName -Form setup)" }
Assert-That (Test-Path -LiteralPath $Installer -PathType Leaf) "no setup at $Installer; build it first (build-installer.ps1)"
$Installer = (Resolve-Path $Installer).Path
$shortcuts = Get-Shortcuts

# A real installation (its record, the all-users record, a shortcut, or its program in a usual folder) is never
# touched: the test refuses to run beside it. A record a stopped test left behind counts too.
$real = @()
foreach ($key in $UninstallKey, $AllUsersKey) { if (Test-Path $key) { $real += $key } }
$usualFolders = @(
    (Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Programs\Siltir'),
    (Join-Path $env:ProgramFiles 'Siltir')
)
$possible = @($shortcuts.Values) + @(
    (Join-Path ([Environment]::GetFolderPath('CommonPrograms')) "$DisplayName.lnk"),
    (Join-Path ([Environment]::GetFolderPath('CommonDesktopDirectory')) "$DisplayName.lnk")
) + @($usualFolders | ForEach-Object { Join-Path $_ 'siltir.exe' })
foreach ($path in $possible) { if (Test-Path $path) { $real += $path } }
Assert-That ($real.Count -eq 0) "Siltir is installed on this account ($($real -join ', ')): uninstall it first; this test never runs beside a real installation"
Assert-That (-not (Test-RunningMark)) "a copy in $installDir is running; stop it first"

Remove-Scratch
New-Item -ItemType Directory -Force $scratch | Out-Null
$updates = Join-Path $scratch 'up dates'
New-Item -ItemType Directory -Force $updates | Out-Null
$note = Join-Path $updates 'siltir-setup-pending.txt'
# Setup run by an administrator deletes only in the program's folder, where such an update keeps its note.
$me = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
$admin = $me.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
$updateNote = if ($admin) { Join-Path $installDir 'siltir-setup.pid' } else { $note }
$common = $silent + @("/DIR=`"$installDir`"", '/TASKS=desktopicon')
$previousData = $env:SILTIR_DATA_DIR
$env:SILTIR_DATA_DIR = $dataDir
New-Item -ItemType Directory -Force $dataDir | Out-Null
[IO.File]::WriteAllText((Join-Path $dataDir 'settings.json'), '{"windowed":true,"updates":{"check_automatically":false}}')
$running = $null
$passed = $false
try {
    Invoke-Setup ($common + '/CURRENTUSER' + "/LOG=`"$scratch\install.log`"") $Installer
    Test-Installed
    Write-Output 'install: ok'

    Invoke-Setup ($common + "/LOG=`"$scratch\reinstall.log`"") $Installer
    Test-Installed
    Write-Output 'reinstall: ok'

    # Both languages, so that one of them is not this computer's own.
    foreach ($language in @('english', 'en'), @('galician', 'gl')) {
        Invoke-Setup ($common + "/LANG=$($language[0])") $Installer
        Assert-Language $language[1] "installed in $($language[0])"
    }
    Set-GameLanguage 'en'
    Assert-Language 'en' 'chosen in the game after a Galician install'
    Invoke-Setup $common $Installer
    Assert-Language 'en' 'chosen in the game, then a silent reinstall'
    Write-Output 'the game opens in the language picked last, in the installer or in the game: ok'

    # Setup closes a running copy with its window open (CloseApplications=force), and the copy quits cleanly.
    $running = Start-Installed
    Invoke-Setup ($common + "/LOG=`"$scratch\over-running.log`"") $Installer
    Assert-That ($running.WaitForExit(60000)) 'setup left the running copy running'
    Assert-That ($running.ExitCode -eq 0) "the running copy ended with $($running.ExitCode), not a clean quit"
    Test-Installed
    Write-Output 'reinstall over a running copy: ok'

    # The app's own update: shortcuts written in another case, as an earlier setup could leave them.
    foreach ($shortcut in $shortcuts.Values) {
        $odd = Join-Path (Split-Path $shortcut) "$DisplayName.lnk".ToLowerInvariant()
        [IO.File]::Move($shortcut, "$shortcut.tmp")
        [IO.File]::Move("$shortcut.tmp", $odd)
    }
    $running = Start-Installed
    Set-Content -Path $updateNote -Value 'pending'
    $setup = Start-Update 60
    Start-Sleep -Seconds 2
    Assert-That (-not $setup.HasExited) 'setup didn''t wait for the closing copy'
    Assert-That (-not $running.HasExited) 'setup closed the copy instead of waiting for it'
    Stop-Installed $running
    Assert-That ($setup.WaitForExit(120000)) 'the update''s setup didn''t finish'
    Assert-That ($setup.ExitCode -eq 0) "the update's setup exited with $($setup.ExitCode)"
    Assert-That (-not (Test-Path $updateNote)) 'setup left the update''s note'
    Test-Installed
    foreach ($shortcut in $shortcuts.Values) {
        # Listed, not asked for by path: only a listing gives the spelling on disk.
        $onDisk = (Get-ChildItem (Split-Path $shortcut) -Filter (Split-Path $shortcut -Leaf)).Name
        Assert-That ($onDisk -ceq (Split-Path $shortcut -Leaf)) "a shortcut kept its old spelling: $onDisk"
    }
    $running = Wait-Reopened
    Write-Output 'the app''s own update: waits for the copy, renews the shortcuts, deletes the note, reopens the app: ok'

    # A copy that doesn't close in time: Setup stops before changing anything, keeps the note, and the copy runs on.
    Set-Content -Path $note -Value 'pending'
    $setup = Start-Update 2 $note
    Assert-That ($setup.WaitForExit(60000)) 'the update''s setup didn''t give up'
    Assert-That ($setup.ExitCode -ne 0) 'setup went on although the copy was still running'
    Assert-That (Test-Path $note) 'setup deleted the note of an update it didn''t finish'
    Assert-That (-not $running.HasExited) 'setup closed the copy although it gave up'
    Stop-Installed $running
    $deadline = (Get-Date).AddSeconds(10)
    while ((Test-RunningMark) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Remove-Item $note
    Write-Output 'the app''s own update gives up on a copy that doesn''t close, keeps the note: ok'

    # A copy open in another person's session holds only the computer's mark here: nothing changes under it.
    $before = (Get-Item $exePath).LastWriteTimeUtc
    $elsewhere = New-Object Threading.Mutex($false, "Global\$(Get-MarkName)")
    try {
        Set-Content -Path $note -Value 'pending'
        $setup = Start-Update 2 $note
        Assert-That ($setup.WaitForExit(60000)) 'the update''s setup didn''t give up on another session''s copy'
        Assert-That ($setup.ExitCode -ne 0) 'setup went on although a copy is open in another session'
        Assert-That ((Get-Item $exePath).LastWriteTimeUtc -eq $before) 'setup changed a program open in another session'
        # The app comes back in this session, where it isn't open.
        Stop-Installed (Wait-Reopened)
        Assert-That ((Invoke-Uninstall) -ne 0) 'the uninstaller went ahead although a copy is open in another session'
        Assert-That (Test-Path $exePath) 'the refused uninstall removed the program'
    }
    finally { $elsewhere.Dispose() }
    Remove-Item $note
    Write-Output 'update and uninstall refused while open in another session: ok'

    if ($admin) {
        # The update folder is the user's: an older version's update names its note there, and an administrator leaves it.
        Set-Content -Path $note -Value 'pending'
        $setup = Start-Update 2 $note
        Assert-That ($setup.WaitForExit(120000)) 'the older version''s update didn''t finish'
        Assert-That ($setup.ExitCode -eq 0) "the older version's update exited with $($setup.ExitCode)"
        Assert-That (Test-Path $note) 'an administrator''s setup deleted a file outside the program''s folder'
        Stop-Installed (Wait-Reopened)
        Remove-Item $note
        Write-Output 'an administrator''s setup leaves the user''s folder alone: ok'
    }

    # Uninstall refuses while the program runs, and leaves everything in place.
    $running = Start-Installed
    Assert-That ((Invoke-Uninstall) -ne 0) 'the uninstaller went ahead while the program was running'
    Test-Installed
    Stop-Installed $running
    Write-Output 'uninstall refused while running: ok'

    # What an interrupted update leaves beside the program goes with the uninstall too.
    foreach ($suffix in '.old', '.new', '.probe') { Set-Content -Path "$exePath$suffix" -Value 'left by an update' }
    foreach ($name in 'siltir-update-setup-9.9.9.exe', 'siltir-update-setup.log', 'siltir-setup.pid', 'siltir-update.reason') {
        Set-Content -Path (Join-Path $installDir $name) -Value 'left by an update'
    }
    New-Item -ItemType Directory (Join-Path $installDir 'siltir-update-temp\is-LEFT.tmp') | Out-Null
    Set-Content -Path (Join-Path $installDir 'siltir-update-temp\is-LEFT.tmp\setup.tmp') -Value 'left by an update'
    $code = Invoke-Uninstall
    Assert-That ($code -eq 0) "the uninstaller exited with $code"
    Wait-Gone $installDir
    Assert-That (-not (Test-Path $UninstallKey)) 'the installed-app record was left'
    foreach ($shortcut in $shortcuts.Values) { Assert-That (-not (Test-Path $shortcut)) "$shortcut was left" }
    Write-Output 'uninstall leaves nothing: ok'

    if ($admin) {
        Test-AllUsers
        Write-Output 'install for all users by default, reinstall and uninstall: ok'
    }
    else { Write-Warning 'the all-users install was not tested: it needs administrator rights' }
    $passed = $true
}
finally {
    Stop-Installed $running
    Stop-ScratchCopies
    # A failure part-way leaves a real record and shortcuts: take them away again.
    if (Test-Path $uninstaller) {
        Invoke-Uninstall | Out-Null
        Start-Sleep -Seconds 2
    }
    # A setup that gave up half-way can take the uninstaller with it. What it leaves is ours only if it names
    # the scratch folder.
    foreach ($shortcut in $shortcuts.Values) {
        if ((Test-Path $shortcut) -and (Get-ShortcutTarget $shortcut) -ieq $exePath) { Remove-Item -LiteralPath $shortcut -Confirm:$false }
    }
    if ((Test-Path $UninstallKey) -and (Get-ItemProperty $UninstallKey).InstallLocation.TrimEnd('\') -ieq $installDir) {
        Remove-Item -LiteralPath $UninstallKey -Recurse -Confirm:$false
    }
    $env:SILTIR_DATA_DIR = $previousData
    # A failure keeps Setup's logs, which the scratch folder would take with it.
    if (-not $passed) {
        $kept = Join-Path $buildRoot 'installer-test-logs'
        New-Item -ItemType Directory -Force $kept | Out-Null
        try { Get-ChildItem $scratch -Filter '*.log' -Recurse -ErrorAction Stop | Copy-Item -Destination $kept -ErrorAction Stop }
        catch { Write-Warning "Setup's logs couldn't be kept: $_" }
        Write-Output "Setup's logs are kept in $kept"
    }
    # Said, not thrown: an error here would replace the failure that brought the test here.
    try { Remove-Scratch } catch { Write-Warning "the scratch folder couldn't be removed: $_" }
}
Write-Output "installer test passed: $Installer"
