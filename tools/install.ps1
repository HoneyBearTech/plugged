# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Plugged installer for Windows (for your account, no administrator prompt):
#
#   irm https://plugged.t21.dev/install.ps1 | iex
#
# With options:
#
#   & ([scriptblock]::Create((irm https://plugged.t21.dev/install.ps1))) -Version 0.5.0
#   & ([scriptblock]::Create((irm https://plugged.t21.dev/install.ps1))) -Uninstall
#
#   -Version X.Y.Z   a release other than the latest
#   -Dir PATH        where to install (default %LOCALAPPDATA%\Programs\Plugged-portable)
#   -Uninstall       remove what this script installed
#
# It installs the portable build: downloads the .zip from GitHub releases,
# checks it against the release's SHA-256 checksums, unpacks it, adds a Start
# menu shortcut and puts the `plugged` command on your PATH. For automatic
# updates, prefer Scoop or the Microsoft Store. Settings are kept in
# %APPDATA%\Plugged, or in a `data` folder in -Dir when you choose one
# outside %LOCALAPPDATA%\Programs; updating keeps them either way.
param(
    [string]$Version = "",
    [string]$Dir = "$env:LOCALAPPDATA\Programs\Plugged-portable",
    [switch]$Uninstall
)

# -Dir as a full path, by PowerShell's own rules (a relative path starts from
# the current PowerShell folder), without a trailing \ unless it's a root.
function Resolve-PluggedDir([string]$path) {
    if ([string]::IsNullOrWhiteSpace($path)) { throw "-Dir is empty. Nothing was changed." }
    $provider = $null
    $drive = $null
    $full = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($path, [ref]$provider, [ref]$drive)
    if ($provider.Name -ne 'FileSystem') { throw "-Dir $path isn't a folder on a disk. Nothing was changed." }
    # Removes any . and .. left in the path.
    $full = [IO.Path]::GetFullPath($full)
    if ($full.Length -gt [IO.Path]::GetPathRoot($full).Length) { $full = $full.TrimEnd('\', '/') }
    return $full
}

# True for a symbolic link, junction or other reparse point.
function Test-PluggedLink($item) {
    return [bool]($item.Attributes -band [IO.FileAttributes]::ReparsePoint)
}

# Why $path (from Resolve-PluggedDir) must not be replaced or removed, or
# nothing if it may be: it doesn't exist, is empty, or holds only a portable
# copy of Plugged. $current is the current PowerShell folder. Changes nothing.
function Test-PluggedDir([string]$path, [string]$current) {
    if ($path.TrimEnd('\', '/') -eq ([string][IO.Path]::GetPathRoot($path)).TrimEnd('\', '/')) {
        return "it is the top folder of a drive"
    }
    $sep = [IO.Path]::DirectorySeparatorChar
    if (($current.TrimEnd('\', '/') + $sep).StartsWith($path + $sep, [StringComparison]::OrdinalIgnoreCase)) {
        return "PowerShell is currently in it (change to another folder first)"
    }
    if (-not (Test-Path -LiteralPath $path)) { return }
    $dir = Get-Item -LiteralPath $path -Force
    if (Test-PluggedLink $dir) { return "it is a link or junction" }
    if (-not $dir.PSIsContainer) { return "it is a file, not a folder" }
    $items = @(Get-ChildItem -LiteralPath $path -Force -ErrorAction Stop)
    if ($items.Count -eq 0) { return }

    $files = @('plugged.exe', 'README.md', 'CHANGELOG.md', 'LICENSE.txt', 'NOTICE.txt')
    $folders = @('bin', 'data')
    foreach ($item in $items) {
        $known = if ($item.PSIsContainer) { $folders } else { $files }
        if ($item.Name -notin $known) { return "it holds something that isn't part of Plugged: $($item.Name)" }
        if (Test-PluggedLink $item) { return "$($item.Name) in it is a link or junction" }
    }
    $notPlugged = "it isn't empty and isn't a portable copy of Plugged"
    $names = @($items | ForEach-Object { $_.Name })
    if ('plugged.exe' -notin $names -or 'bin' -notin $names) { return $notPlugged }
    $binItems = @(Get-ChildItem -LiteralPath (Join-Path $path 'bin') -Force -ErrorAction Stop)
    foreach ($item in $binItems) {
        if ($item.PSIsContainer -or $item.Name -ne 'plugged.exe') {
            return "its bin folder holds something that isn't part of Plugged: $($item.Name)"
        }
        if (Test-PluggedLink $item) { return "bin\plugged.exe in it is a link" }
    }
    if ($binItems.Count -eq 0) { return $notPlugged }
}

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$repo = 'TriptoAfsin/plugged'
$lnk = Join-Path ([Environment]::GetFolderPath('Programs')) 'Plugged (portable).lnk'
$Dir = Resolve-PluggedDir $Dir
$bin = Join-Path $Dir 'bin'

function Set-UserPath([string]$add, [bool]$remove) {
    $cur = [Environment]::GetEnvironmentVariable('Path', 'User')
    $parts = @($cur -split ';' | Where-Object { $_ -and $_ -ne $add })
    if (-not $remove) { $parts += $add }
    [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User')
}

if ($Uninstall) {
    $why = Test-PluggedDir $Dir $PWD.ProviderPath
    if ($why) { throw "Can't uninstall from $Dir`: $why. Nothing was changed." }
    $hadData = Test-Path -LiteralPath (Join-Path $Dir 'data')
    Get-Process plugged -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and $_.Path.StartsWith($Dir + '\', [StringComparison]::OrdinalIgnoreCase) } |
        Stop-Process -Force
    if (Test-Path -LiteralPath $Dir) {
        # A failure shows below: the folder is still there.
        try { Remove-Item -LiteralPath $Dir -Recurse -Force } catch { Write-Warning $_.Exception.Message }
    }
    Remove-Item -LiteralPath $lnk -Force -ErrorAction SilentlyContinue
    Set-UserPath $bin $true
    if (Test-Path -LiteralPath $Dir) {
        throw "Couldn't remove all of $Dir (a file may be in use). The Start menu shortcut and PATH entry are gone; close whatever is using the folder, then delete it yourself."
    }
    $also = ""
    if ($hadData) { $also = " The data folder beside it, with its settings, was removed too." }
    Write-Host "Plugged (portable) removed from $Dir.$also Settings in $env:APPDATA\Plugged, if any, stay."
    return
}

if ($env:PROCESSOR_ARCHITECTURE -notin @('AMD64', 'ARM64')) {
    throw "Plugged needs 64-bit Windows."
}

$why = Test-PluggedDir $Dir $PWD.ProviderPath
if ($why) {
    throw "Can't install into $Dir`: $why. Nothing was changed. Choose an empty or new folder with -Dir, or move the other files out first."
}

if (-not $Version) {
    # Plugged's website first; then where GitHub's latest-release page points
    # (GitHub's API limits requests per address).
    try {
        $Version = (Invoke-RestMethod 'https://plugged.t21.dev/latest.json').version
    } catch {
        $r = [Net.WebRequest]::Create("https://github.com/$repo/releases/latest")
        $r.AllowAutoRedirect = $false
        $resp = $r.GetResponse()
        $Version = ($resp.Headers['Location'] -split '/')[-1]
        $resp.Close()
    }
    if ($Version -notmatch '^v?\d') { throw "Couldn't find the latest release" }
}
$Version = $Version.TrimStart('v')
$base = "https://github.com/$repo/releases/download/v$Version"
$zip = "Plugged_${Version}_x64_portable.zip"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("plugged-" + [guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null
# Set while $tmp may hold the only whole copy of the settings.
$keepTmp = $false
try {
    Write-Host "Downloading Plugged $Version..."
    Invoke-WebRequest "$base/$zip" -OutFile "$tmp\$zip" -UseBasicParsing
    Invoke-WebRequest "$base/SHA256SUMS.txt" -OutFile "$tmp\SHA256SUMS.txt" -UseBasicParsing
    $want = (Get-Content "$tmp\SHA256SUMS.txt" | Where-Object { $_ -match "\s\*?$([regex]::Escape($zip))$" } |
        ForEach-Object { ($_ -split '\s+')[0] }) | Select-Object -First 1
    if (-not $want) { throw "$zip isn't in the release's checksums" }
    $got = (Get-FileHash "$tmp\$zip" -Algorithm SHA256).Hash
    if ($got -ne $want.ToUpper()) { throw "$zip doesn't match its checksum; nothing was installed" }

    Get-Process plugged -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and $_.Path.StartsWith($Dir + '\', [StringComparison]::OrdinalIgnoreCase) } |
        Stop-Process -Force
    Expand-Archive "$tmp\$zip" -DestinationPath "$tmp\x" -Force
    # A copy with its settings beside it: they go into the new one.
    $data = Join-Path $Dir 'data'
    $hasData = Test-Path -LiteralPath $data
    if ($hasData) { Copy-Item -LiteralPath $data -Destination "$tmp\x\Plugged\data" -Recurse }
    $keepTmp = $hasData
    $saved = ""
    if ($hasData) { $saved = " A copy of your settings is in $tmp\x\Plugged\data." }
    if (Test-Path -LiteralPath $Dir) {
        $problem = "a file may be in use"
        try { Remove-Item -LiteralPath $Dir -Recurse -Force } catch { $problem = $_.Exception.Message }
        if (Test-Path -LiteralPath $Dir) {
            throw "Couldn't remove the old copy in $Dir ($problem), so the new one wasn't installed. Some files there may already be gone.$saved"
        }
    }
    try {
        [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($Dir)) | Out-Null
        Move-Item -LiteralPath "$tmp\x\Plugged" -Destination $Dir
    } catch {
        throw "Couldn't put the new copy in $Dir ($($_.Exception.Message)).$saved"
    }
    $keepTmp = $false

    $sh = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
    $sh.TargetPath = Join-Path $Dir 'plugged.exe'
    $sh.WorkingDirectory = $Dir
    $sh.Save()
    Set-UserPath $bin $false
    Write-Host "Plugged $Version is installed in $Dir, with a Start menu shortcut."
    Write-Host "Open a new terminal to use the plugged command."
} finally {
    if (-not $keepTmp) { Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue }
}
