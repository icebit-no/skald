<#
.SYNOPSIS
Builds Skald's setup for Windows, Skald-<version>-setup.exe, from the zip package.ps1 packed.

.DESCRIPTION
Unpacks the zip and compiles skald.iss with Inno Setup 6 around its files, so the setup installs exactly what
the zip holds. The setup's icon is made here from the PNG files in assets/icon, as the exe's is at build time.
Writes target\package\Skald-<version>-setup.exe.

Needs Inno Setup 6.6 or newer, which GitHub's windows-latest image carries. The script looks for ISCC.exe where
Inno Setup's installer puts it, for the machine or for the user, and on the PATH; it installs nothing.

.PARAMETER Iscc
ISCC.exe, Inno Setup's command-line compiler, where it is not in one of the usual places.

.EXAMPLE
pwsh packaging/windows/package.ps1; pwsh packaging/windows/setup.ps1
#>
param(
    [string]$Iscc
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$out = Join-Path $root 'target\package'

$metadata = cargo metadata --manifest-path (Join-Path $root 'Cargo.toml') --no-deps --format-version 1 |
    ConvertFrom-Json
$version = ($metadata.packages | Where-Object name -EQ 'skald').version
$zip = Join-Path $out "skald-$version-windows-x86_64.zip"
if (-not (Test-Path $zip)) { throw "No $zip; run package.ps1 first." }

if (-not $Iscc) {
    $places = @(
        (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'),
        (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe'),
        (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe')
    )
    $onPath = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($onPath) { $places += $onPath.Source }
    $Iscc = $places | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $Iscc) {
        throw "Inno Setup 6 is not installed: there is no ISCC.exe in $($places -join ', '). GitHub's " +
            'windows-latest image carries it; elsewhere install Inno Setup 6.6 or newer from ' +
            'https://jrsoftware.org/isdl.php, or name ISCC.exe with -Iscc.'
    }
}
if (-not (Test-Path $Iscc)) { throw "No $Iscc." }
$inno = Split-Path $Iscc
# Inno Setup 6.6 brought the wizard's dark mode and 6.5.2 PNG wizard images, which skald.iss uses. ISCC.exe
# itself carries 0.0.0 as its version, so the compiler's library and the setup's stub are asked too.
function Get-InnoVersion {
    foreach ($file in 'ISCC.exe', 'ISCmplr.dll', 'Setup.e32', 'Compil32.exe') {
        $path = Join-Path $inno $file
        if (-not (Test-Path $path)) { continue }
        $info = (Get-Item $path).VersionInfo
        Write-Host "$file`: product $($info.ProductVersion), file $($info.FileVersion)"
        foreach ($text in $info.ProductVersion, $info.FileVersion) {
            if ("$text" -match '^\s*(\d+\.\d+(\.\d+)?)' -and ([version]$Matches[1]).Major -gt 0) {
                return [version]$Matches[1]
            }
        }
    }
    return $null
}
$innoVersion = Get-InnoVersion
if (-not $innoVersion) {
    Write-Warning "No file of Inno Setup at $inno names its version; skald.iss needs 6.6 or newer."
} elseif ($innoVersion -lt [version]'6.6') {
    throw "$inno holds Inno Setup $innoVersion; skald.iss needs 6.6 or newer."
}
$messages = Join-Path $inno 'Languages\Norwegian.isl'
if (-not (Test-Path $messages)) { throw "Inno Setup at $inno has no Norwegian.isl, which skald.iss uses." }
Write-Output "Inno Setup $innoVersion at $inno, with $((Get-ChildItem (Join-Path $inno 'Languages') -Filter *.isl).BaseName -join ', ')"

$work = Join-Path $out 'setup'
if (Test-Path $work) { Remove-Item $work -Recurse -Force }
$files = Join-Path $work 'files'
New-Item -ItemType Directory -Path $files | Out-Null
Expand-Archive $zip -DestinationPath $files

# An .ico file holding the PNG images as they are, one per size, as the exe's icon resource holds them
# (crates/skald/build/windows_icon.rs). A side of 256 is written as 0, since the field holds a byte.
$icons = Join-Path $root 'assets\icon'
$sizes = 16, 32, 64, 128, 256
$images = foreach ($size in $sizes) { , [System.IO.File]::ReadAllBytes((Join-Path $icons "app-icon-$size.png")) }
$ico = Join-Path $work 'skald.ico'
$stream = [System.IO.MemoryStream]::new()
$writer = [System.IO.BinaryWriter]::new($stream)
$writer.Write([uint16]0)
$writer.Write([uint16]1)
$writer.Write([uint16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $side = if ($sizes[$i] -ge 256) { 0 } else { $sizes[$i] }
    $writer.Write([byte]$side)
    $writer.Write([byte]$side)
    $writer.Write([byte]0)
    $writer.Write([byte]0)
    $writer.Write([uint16]1)
    $writer.Write([uint16]32)
    $writer.Write([uint32]$images[$i].Length)
    $writer.Write([uint32]$offset)
    $offset += $images[$i].Length
}
foreach ($image in $images) { $writer.Write($image) }
$writer.Flush()
[System.IO.File]::WriteAllBytes($ico, $stream.ToArray())

# Windows' file version takes four numbers, so a pre-release's part after the dash is left out there.
$numeric = (($version -split '[-+]')[0]) + '.0'
& $Iscc /Qp "/DVersion=$version" "/DNumericVersion=$numeric" "/DSource=$files" "/DIcon=$ico" "/DImages=$icons" `
    "/O$out" (Join-Path $PSScriptRoot 'skald.iss')
if ($LASTEXITCODE -ne 0) { throw "ISCC failed with $LASTEXITCODE." }

$setup = Join-Path $out "Skald-$version-setup.exe"
if (-not (Test-Path $setup)) { throw "ISCC made no $setup." }
Write-Output "$setup"
Write-Output "SHA-256 $((Get-FileHash $setup -Algorithm SHA256).Hash.ToLowerInvariant())"
