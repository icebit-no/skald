<#
.SYNOPSIS
Installs Skald's setup, installs it again over a running Skald, uninstalls it while Skald runs, and checks every
step.

.DESCRIPTION
For CI's Windows runner, and for a test machine where the setup has not installed Skald. It installs into the
user's own folder, %LOCALAPPDATA%\Programs\Skald, and removes what it put there again, so it refuses where that
folder or the setup's entry exists, or where a Skald runs. It refuses too where %LOCALAPPDATA%\Skald\models
exists, since the uninstaller deletes the speech models there.

1. A silent install puts every file of the zip into the folder, with the uninstaller. skald.exe there answers
   with the version. Settings > Apps has the entry, with the version, the folder, the publisher and the icon.
   The Start menu has the shortcut, and the desktop has none. The user's PATH has the folder once.
2. Skald started from the folder writes its version into the entry, where another version stands.
3. The setup run again while Skald runs ends Skald by Skald's own quit. It takes away what Skald staged for an
   update and a CPU module the version does not carry, and installs the same files, with the folder still once
   on the PATH.
4. The uninstaller run while Skald runs ends Skald too. It removes the folder, the entry, the shortcut, the
   start at login that names the installed exe, and the folder on the PATH, which is then as it was before step
   1. It deletes the speech models, without following a link out of their folder, and leaves the settings
   (config.toml), the history (state.toml) and the user's other files.

.PARAMETER Setup
Skald-<version>-setup.exe.

.PARAMETER Zip
The zip the setup was built from.

.PARAMETER Version
The version both carry.

.EXAMPLE
pwsh packaging/windows/check-setup.ps1 -Setup target/package/Skald-0.1.1-setup.exe -Zip target/package/skald-0.1.1-windows-x86_64.zip -Version 0.1.1
#>
param(
    [Parameter(Mandatory)][string]$Setup,
    [Parameter(Mandatory)][string]$Zip,
    [Parameter(Mandatory)][string]$Version
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$Setup = (Resolve-Path $Setup).Path
$Zip = (Resolve-Path $Zip).Path
# The setup's AppId, in packaging/windows/skald.iss.
$entry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{D25FBA40-26D9-4E42-A5FF-06EAE068CAA5}_is1'
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$app = Join-Path $env:LOCALAPPDATA 'Programs\Skald'
$exe = Join-Path $app 'skald.exe'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Skald.lnk'
$desktop = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Skald.lnk'
# Where Skald keeps its files on Windows (crates/skald-core/src/paths.rs).
$config = Join-Path $env:APPDATA 'Skald\config.toml'
$state = Join-Path $env:LOCALAPPDATA 'Skald\state.toml'
$models = Join-Path $env:LOCALAPPDATA 'Skald\models'
$logs = Join-Path ([System.IO.Path]::GetTempPath()) "skald-setup-check-$PID"
New-Item -ItemType Directory -Path $logs -Force | Out-Null

if (Test-Path $entry) { throw "The setup has installed Skald here already; this check would replace and remove it." }
if (Test-Path $app) { throw "$app exists; this check installs there and removes it again." }
if (Get-Process skald -ErrorAction SilentlyContinue) { throw 'A Skald runs; quit it before this check.' }
if (Test-Path $models) { throw "$models exists; the uninstaller this check runs would delete the speech models in it." }

# The user's PATH as the registry holds it, with %VARIABLES% unexpanded, or '' where it has none.
function Get-UserPath {
    $path = (Get-Item 'HKCU:\Environment').GetValue('Path', $null, 'DoNotExpandEnvironmentNames')
    if ($null -eq $path) { return '' }
    return $path
}

function Get-PathCount {
    @((Get-UserPath) -split ';' | Where-Object { $_.Trim().TrimEnd('\') -eq $app }).Count
}

$pathBefore = Get-UserPath

Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive = [System.IO.Compression.ZipFile]::OpenRead($Zip)
$expected = @($archive.Entries | ForEach-Object FullName)
$archive.Dispose()

function Show-Log([string]$log) {
    if (Test-Path $log) { Get-Content $log | Write-Host }
}

function Invoke-Silently([string]$program, [string]$log) {
    $process = Start-Process $program -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$log`"" `
        -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        Show-Log $log
        throw "$program exited with $($process.ExitCode)."
    }
}

function Assert-Installed {
    foreach ($name in $expected + 'unins000.exe', 'unins000.dat') {
        if (-not (Test-Path (Join-Path $app $name))) { throw "$name is not in $app." }
    }
    # skald.exe is a windowed program; piping its output makes PowerShell wait for it.
    $said = (& $exe --version | Out-String).Trim()
    if ($said -ne "skald $Version") { throw "The installed skald.exe answered «$said», not «skald $Version»." }
    $through = & (Join-Path $app 'skald.com') --version
    if ($through -ne "skald $Version" -or $LASTEXITCODE -ne 0) { throw "The installed skald.com answered «$through» with $LASTEXITCODE." }
    $values = Get-ItemProperty $entry
    $wanted = @{
        DisplayName = 'Skald'
        DisplayVersion = $Version
        Publisher = 'icebit'
        DisplayIcon = $exe
    }
    foreach ($name in $wanted.Keys) {
        if ($values.$name -ne $wanted[$name]) { throw "The entry's $name is «$($values.$name)», not «$($wanted[$name])»." }
    }
    if ($values.InstallLocation.TrimEnd('\') -ne $app) { throw "The entry's InstallLocation is $($values.InstallLocation)." }
    if (-not (Test-Path $shortcut)) { throw "There is no $shortcut." }
    $target = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut).TargetPath
    if ($target -ne $exe) { throw "The Start menu's shortcut opens $target." }
    if (Test-Path $desktop) { throw "The setup put a shortcut on the desktop, which the user did not ask for." }
    $count = Get-PathCount
    if ($count -ne 1) { throw "The user's PATH has $app $count times, not once: «$(Get-UserPath)»." }
}

# Skald from the installed folder, or $null where it does not keep running on this machine.
function Start-Skald {
    $skald = Start-Process $exe -PassThru
    # Taken now, so the exit code can be read once the process has ended.
    $null = $skald.Handle
    Start-Sleep -Seconds 10
    if ($skald.HasExited) {
        Write-Host "::warning title=Setup check::Skald ended by itself with $($skald.ExitCode) on this machine, so the setup's closing of a running Skald is not tried here."
        return $null
    }
    return $skald
}

function Assert-Quit($skald, [string]$by) {
    if ($null -eq $skald) { return }
    if (-not $skald.WaitForExit(5000)) { throw "Skald still runs after $by." }
    if ($skald.ExitCode -ne 0) { throw "Skald ended with $($skald.ExitCode) on $by, so it was ended by force rather than quitting." }
    Write-Host "Skald quit on $by."
}

Write-Output '1. Install'
Invoke-Silently $Setup (Join-Path $logs 'install.log')
Assert-Installed
Write-Output "Installed in $app, with its entry, the Start menu's shortcut and the folder on the PATH."

Write-Output '2. The entry follows the version that runs'
Set-ItemProperty $entry -Name DisplayVersion -Value '0.0.1'
$skald = Start-Skald
$shown = (Get-ItemProperty $entry).DisplayVersion
if ($shown -ne $Version) { throw "Skald $Version started from $app and left the entry's version at «$shown»." }
Write-Output "The entry's version is $Version again."

Write-Output '3. Install again over a running Skald'
New-Item -ItemType Directory -Path (Join-Path $app '.skald-update\new') -Force | Out-Null
Set-Content (Join-Path $app '.skald-update\version') '9.9.9'
Set-Content (Join-Path $app 'ggml-cpu-gone.dll') 'a module the version does not carry'
Invoke-Silently $Setup (Join-Path $logs 'upgrade.log')
Assert-Quit $skald 'the setup'
foreach ($gone in '.skald-update', 'ggml-cpu-gone.dll') {
    if (Test-Path (Join-Path $app $gone)) { throw "The setup left $gone in $app." }
}
Assert-Installed
Write-Output 'Installed again in place.'

Write-Output '4. Uninstall while Skald runs'
$kept = @(
    (Join-Path $env:APPDATA 'Skald\setup-check.txt'),
    (Join-Path $env:LOCALAPPDATA 'Skald\setup-check.txt')
)
foreach ($file in $kept) {
    New-Item -ItemType Directory -Path (Split-Path $file) -Force | Out-Null
    Set-Content $file 'the user''s own'
}
# A Windows where nothing has ever started at login has no Run key yet.
if (-not (Test-Path $run)) { New-Item $run -Force | Out-Null }
# As Skald writes it (crates/skald/src/windows/login.rs, D-106).
Set-ItemProperty $run -Name Skald -Value "`"$exe`" --login"
# Files an update of Skald's own adds, which the uninstaller's log does not name.
foreach ($file in 'ggml-cpu-added.dll', 'added-by-an-update.txt') { Set-Content (Join-Path $app $file) 'an update''s' }
# The settings and the history, which stay; made here only where Skald has not written them, and then empty.
$made = @(foreach ($file in $config, $state) {
    if (-not (Test-Path $file)) {
        New-Item -ItemType Directory -Path (Split-Path $file) -Force | Out-Null
        Set-Content $file '# Made by check-setup.ps1.'
        $file
    }
})
$skald = Start-Skald
# Speech models, a folder within their folder, and a link from it to a folder elsewhere, whose file must stay.
New-Item -ItemType Directory -Path (Join-Path $models 'within') -Force | Out-Null
Set-Content (Join-Path $models 'ggml-check.bin') 'a model'
Set-Content (Join-Path $models 'within\check.bin') 'a model'
$outside = Join-Path $logs 'outside'
New-Item -ItemType Directory -Path $outside -Force | Out-Null
Set-Content (Join-Path $outside 'kept.txt') 'not a model'
New-Item -ItemType Junction -Path (Join-Path $models 'elsewhere') -Target $outside | Out-Null
Invoke-Silently (Join-Path $app 'unins000.exe') (Join-Path $logs 'uninstall.log')
# The uninstaller runs on from a copy of itself in the temporary folder, so its work may end after it does.
$deadline = (Get-Date).AddSeconds(60)
while (((Test-Path $app) -or (Test-Path $entry) -or (Test-Path $models) -or ((Get-UserPath) -cne $pathBefore)) -and
    (Get-Date) -lt $deadline) { Start-Sleep -Seconds 1 }
Assert-Quit $skald 'the uninstaller'
if (Test-Path $app) {
    Show-Log (Join-Path $logs 'uninstall.log')
    throw "The uninstaller left $app`: $(Get-ChildItem $app -Recurse -Force | ForEach-Object Name)"
}
if (Test-Path $entry) { throw 'The uninstaller left the entry in Settings > Apps.' }
if (Test-Path $shortcut) { throw "The uninstaller left $shortcut." }
if ((Get-Item $run).GetValueNames() -contains 'Skald') { throw 'The uninstaller left start at login.' }
if ((Get-UserPath) -cne $pathBefore) {
    throw "The uninstaller left the user's PATH as «$(Get-UserPath)», not as it was: «$pathBefore»."
}
if (Test-Path $models) {
    Show-Log (Join-Path $logs 'uninstall.log')
    throw "The uninstaller left $models`: $(Get-ChildItem $models -Recurse -Force | ForEach-Object Name)"
}
if (-not (Test-Path (Join-Path $outside 'kept.txt'))) { throw "The uninstaller followed the link out of $models." }
foreach ($file in $kept + $config, $state) {
    if (-not (Test-Path $file)) { throw "The uninstaller took $file, which is the user's." }
}
foreach ($file in $kept + $made) { Remove-Item $file }
Write-Output 'Uninstalled; the speech models are gone, and the settings and the history are left.'
