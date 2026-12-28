[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet('', 'install', 'remove')]
    [string]$Action = '',
    [switch]$Yes,
    [string]$DestDir = '',
    [string]$RegistryKey = '',
    [switch]$NoBroadcast,
    [switch]$Help
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$DefaultRegistryKey = 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\Fonts'
$ManifestColumns = 5
$WmFontChange = 0x001D
$HwndBroadcast = [IntPtr]0xFFFF
$SmtoAbortIfHung = 0x0002
$AssumeYes = $Yes.IsPresent
$NotifyWindows = -not $NoBroadcast.IsPresent

function Show-Usage {
    [Console]::Out.WriteLine('Usage: fonts.ps1 [install | remove] [-Yes] [-DestDir <dir>] [-RegistryKey <key>] [-NoBroadcast] [-Help]')
    [Console]::Out.WriteLine('If the execution policy blocks the script, run: powershell -ExecutionPolicy Bypass -File fonts.ps1')
    [Console]::Out.WriteLine('Installs, updates, or removes oXySol fonts for the current user (no administrator rights).')
    [Console]::Out.WriteLine('Asks before changing anything unless -Yes is given.')
}

function Resolve-FontLayout {
    $archiveManifest = Join-Path $PSScriptRoot 'fonts\fonts.tsv'
    if (Test-Path -LiteralPath $archiveManifest -PathType Leaf) {
        return [PSCustomObject]@{
            ManifestPath = $archiveManifest
            BaseDir = $PSScriptRoot
            PathColumn = 4
        }
    }
    $repoManifest = Join-Path $PSScriptRoot 'fonts.tsv'
    if (Test-Path -LiteralPath $repoManifest -PathType Leaf) {
        $packagingDir = Split-Path -Parent $PSScriptRoot
        $repoRoot = Split-Path -Parent $packagingDir
        return [PSCustomObject]@{
            ManifestPath = $repoManifest
            BaseDir = $repoRoot
            PathColumn = 3
        }
    }
    throw "Font list not found: $archiveManifest (or $repoManifest)"
}

function Read-FontManifest {
    $layout = Resolve-FontLayout
    $manifestPath = $layout.ManifestPath
    $entries = @()
    $lineNo = 0
    foreach ($raw in [System.IO.File]::ReadAllLines($manifestPath)) {
        $lineNo++
        $line = $raw.TrimEnd("`r")
        if ([string]::IsNullOrWhiteSpace($line) -or $line.TrimStart().StartsWith('#')) { continue }
        $parts = $line -split "`t"
        $emptyCount = @($parts | Where-Object { [string]::IsNullOrWhiteSpace($_) }).Count
        if ($parts.Count -ne $ManifestColumns -or $emptyCount -gt 0) {
            throw "${manifestPath}:${lineNo}: expected $ManifestColumns non-empty tab-separated columns."
        }
        $fileName = $parts[0]
        if ($fileName.Contains('/') -or $fileName.Contains('\') -or $fileName.Contains('..') -or $fileName.Contains(':')) {
            throw "${manifestPath}:${lineNo}: invalid font file name '$fileName'."
        }
        $relPath = $parts[$layout.PathColumn]
        $entries += [PSCustomObject]@{
            FileName = $fileName
            Family = $parts[1]
            RegistryName = $parts[2]
            SourcePath = Join-Path $layout.BaseDir ($relPath -replace '/', '\')
        }
    }
    if ($entries.Count -eq 0) { throw "${manifestPath}: font list contains no entries." }
    return $entries
}

# Get-FileHash is missing when Windows PowerShell is started from PowerShell 7 and inherits its module path.
function Get-FileHashHex {
    param([string]$Path)
    $sha256 = [System.Security.Cryptography.SHA256]::Create()
    $stream = $null
    try {
        $stream = [System.IO.File]::OpenRead($Path)
        return [System.BitConverter]::ToString($sha256.ComputeHash($stream))
    } catch [System.IO.IOException], [System.UnauthorizedAccessException] {
        return $null
    } finally {
        if ($null -ne $stream) { $stream.Dispose() }
        $sha256.Dispose()
    }
}

function Get-RegistryValue {
    param([string]$KeyPath, [string]$Name)
    if (-not (Test-Path -LiteralPath $KeyPath)) { return $null }
    $props = Get-ItemProperty -LiteralPath $KeyPath -ErrorAction SilentlyContinue
    if ($null -eq $props -or $null -eq $props.PSObject.Properties[$Name]) { return $null }
    return [string]$props.PSObject.Properties[$Name].Value
}

function Initialize-FontNative {
    if ($null -ne ('OxysolFontNative' -as [type])) { return $true }
    $code = @'
using System;
using System.Runtime.InteropServices;
public static class OxysolFontNative {
    [DllImport("gdi32.dll", CharSet = CharSet.Unicode)]
    public static extern int AddFontResource(string lpFileName);
    [DllImport("gdi32.dll", CharSet = CharSet.Unicode)]
    public static extern bool RemoveFontResource(string lpFileName);
    [DllImport("user32.dll", CharSet = CharSet.Auto)]
    public static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam, uint flags, uint timeout, out IntPtr result);
}
'@
    try { Add-Type -TypeDefinition $code -ErrorAction Stop | Out-Null; return $true } catch { return $false }
}

function Invoke-FontNative {
    param([ValidateSet('Add', 'Remove', 'Broadcast')][string]$Op, [string]$FontPath = '')
    if (-not $NotifyWindows -or -not (Initialize-FontNative)) { return }
    try {
        if ($Op -eq 'Add') {
            [OxysolFontNative]::AddFontResource($FontPath) | Out-Null
        } elseif ($Op -eq 'Remove') {
            [OxysolFontNative]::RemoveFontResource($FontPath) | Out-Null
        } else {
            $result = [IntPtr]::Zero
            [OxysolFontNative]::SendMessageTimeout($HwndBroadcast, $WmFontChange, [IntPtr]::Zero, [IntPtr]::Zero, $SmtoAbortIfHung, 1000, [ref]$result) | Out-Null
        }
    } catch {
        [Console]::Out.WriteLine("Warning: could not notify Windows of font change ($Op).")
    }
}

function Confirm-Proceed {
    if ($AssumeYes) { return $true }
    try { $answer = Read-Host 'Proceed? [y/N]' } catch { return $false }
    if ($null -eq $answer) { return $false }
    return $answer.Trim().ToLowerInvariant() -in @('y', 'yes')
}

function Invoke-FontInstall {
    param([object[]]$Fonts, [string]$TargetDir, [string]$KeyPath)
    $plan = @()
    foreach ($font in $Fonts) {
        if (-not (Test-Path -LiteralPath $font.SourcePath -PathType Leaf)) {
            throw "Missing font file: $($font.SourcePath)"
        }
        $dstPath = Join-Path $TargetDir $font.FileName
        $regVal = Get-RegistryValue -KeyPath $KeyPath -Name $font.RegistryName
        if (-not (Test-Path -LiteralPath $dstPath -PathType Leaf)) {
            $plan += [PSCustomObject]@{ Font = $font; Dest = $dstPath; Op = 'install'; Text = "install ($($font.FileName))" }
            continue
        }
        $srcHash = Get-FileHashHex -Path $font.SourcePath
        $dstHash = Get-FileHashHex -Path $dstPath
        if ($null -eq $dstHash) {
            $plan += [PSCustomObject]@{ Font = $font; Dest = $dstPath; Op = 'locked'; Text = "in use or unreadable ($($font.FileName))" }
        } elseif ($srcHash -eq $dstHash -and $regVal -eq $dstPath) {
            $plan += [PSCustomObject]@{ Font = $font; Dest = $dstPath; Op = 'skip'; Text = 'already up to date' }
        } elseif ($srcHash -eq $dstHash) {
            $plan += [PSCustomObject]@{ Font = $font; Dest = $dstPath; Op = 'register'; Text = "register ($($font.FileName))" }
        } else {
            $plan += [PSCustomObject]@{ Font = $font; Dest = $dstPath; Op = 'update'; Text = "replace ($($font.FileName))" }
        }
    }

    [Console]::Out.WriteLine('This will install or update oXySol fonts for the current user (no administrator rights):')
    [Console]::Out.WriteLine("  Folder:       $TargetDir")
    [Console]::Out.WriteLine("  Registry key: $KeyPath")
    foreach ($item in $plan) { [Console]::Out.WriteLine("  - $($item.Font.Family): $($item.Text)") }

    $locked = @($plan | Where-Object { $_.Op -eq 'locked' }).Count
    $pending = @($plan | Where-Object { $_.Op -in @('install', 'update', 'register') })
    if ($pending.Count -eq 0) {
        if ($locked -gt 0) {
            [Console]::Out.WriteLine("$locked font(s) are in use. Close apps using them, or sign out and back in, then try again.")
            return 1
        }
        [Console]::Out.WriteLine('Nothing to change.')
        return 0
    }
    if (-not (Confirm-Proceed)) {
        [Console]::Out.WriteLine('Cancelled. No changes were made.')
        return 0
    }

    New-Item -ItemType Directory -Force -Path $TargetDir | Out-Null
    if (-not (Test-Path -LiteralPath $KeyPath)) { New-Item -Path $KeyPath -Force | Out-Null }

    $failed = $locked
    $changed = $false
    foreach ($item in $pending) {
        if ($item.Op -eq 'update') { Invoke-FontNative -Op Remove -FontPath $item.Dest }
        if ($item.Op -in @('install', 'update')) {
            try {
                Copy-Item -LiteralPath $item.Font.SourcePath -Destination $item.Dest -Force -ErrorAction Stop
                $changed = $true
            } catch {
                if ($item.Op -eq 'update') { Invoke-FontNative -Op Add -FontPath $item.Dest }
                [Console]::Out.WriteLine("Could not write $($item.Font.FileName): it appears to be in use ($($_.Exception.Message)). Close apps using it, or sign out and back in. No forced overwrite was attempted.")
                $failed++
                continue
            }
            Invoke-FontNative -Op Add -FontPath $item.Dest
        }
        Set-ItemProperty -LiteralPath $KeyPath -Name $item.Font.RegistryName -Value $item.Dest -Type String
        [Console]::Out.WriteLine("Installed $($item.Font.Family) -> $($item.Dest)")
    }
    if ($changed) { Invoke-FontNative -Op Broadcast }
    if ($failed -gt 0) { return 1 }
    [Console]::Out.WriteLine('Done. Restart your terminal if needed to see the fonts.')
    return 0
}

function Invoke-FontRemove {
    param([object[]]$Fonts, [string]$TargetDir, [string]$KeyPath)
    $targets = @()
    foreach ($font in $Fonts) {
        $dstPath = Join-Path $TargetDir $font.FileName
        $hasFile = Test-Path -LiteralPath $dstPath -PathType Leaf
        $hasReg = $null -ne (Get-RegistryValue -KeyPath $KeyPath -Name $font.RegistryName)
        if ($hasFile -or $hasReg) {
            $targets += [PSCustomObject]@{ Font = $font; Dest = $dstPath; HasFile = $hasFile; HasReg = $hasReg }
        }
    }
    [Console]::Out.WriteLine('This will remove only the listed oXySol fonts for the current user (no administrator rights):')
    [Console]::Out.WriteLine("  Folder:       $TargetDir")
    [Console]::Out.WriteLine("  Registry key: $KeyPath")
    if ($targets.Count -eq 0) {
        [Console]::Out.WriteLine('None of the oXySol fonts are installed. Nothing to change.')
        return 0
    }
    foreach ($item in $targets) {
        $parts = @()
        if ($item.HasFile) { $parts += 'file' }
        if ($item.HasReg) { $parts += 'registry entry' }
        [Console]::Out.WriteLine("  - $($item.Font.Family) ($($item.Font.FileName)): remove $($parts -join ' and ')")
    }
    if (-not (Confirm-Proceed)) {
        [Console]::Out.WriteLine('Cancelled. No changes were made.')
        return 0
    }

    $failed = 0
    $removed = $false
    foreach ($item in $targets) {
        $keep = $false
        if ($item.HasFile) {
            Invoke-FontNative -Op Remove -FontPath $item.Dest
            try {
                Remove-Item -LiteralPath $item.Dest -Force -ErrorAction Stop
                $removed = $true
            } catch {
                Invoke-FontNative -Op Add -FontPath $item.Dest
                [Console]::Out.WriteLine("Could not remove $($item.Font.FileName): it appears to be in use ($($_.Exception.Message)). Signing out and back in frees it. Its registry entry was kept.")
                $keep = $true
                $failed++
            }
        }
        if (-not $keep -and $item.HasReg) {
            Remove-ItemProperty -LiteralPath $KeyPath -Name $item.Font.RegistryName -ErrorAction Stop
        }
        if (-not $keep) { [Console]::Out.WriteLine("Removed $($item.Font.Family).") }
    }
    if ($removed) { Invoke-FontNative -Op Broadcast }
    if ($failed -gt 0) { return 1 }
    [Console]::Out.WriteLine('Done.')
    return 0
}

if ($Help) { Show-Usage; exit 0 }

$chosen = $Action
if ([string]::IsNullOrWhiteSpace($chosen)) {
    if (-not [Environment]::UserInteractive -or [Console]::IsInputRedirected) { Show-Usage; exit 0 }
    [Console]::Out.WriteLine('oXySol font helper (current user only, no administrator rights).')
    try { $reply = Read-Host 'Choose action: [I]nstall / [R]emove / [Q]uit' } catch { exit 0 }
    $chosen = switch (($reply + '').Trim().ToLowerInvariant()) {
        'i' { 'install' }
        'install' { 'install' }
        'r' { 'remove' }
        'remove' { 'remove' }
        default { '' }
    }
    if ([string]::IsNullOrWhiteSpace($chosen)) { exit 0 }
}

$fonts = @(Read-FontManifest)
$targetDir = if ([string]::IsNullOrWhiteSpace($DestDir)) {
    if ([string]::IsNullOrWhiteSpace($env:LOCALAPPDATA)) { throw 'LOCALAPPDATA is not set. Pass -DestDir explicitly.' }
    Join-Path $env:LOCALAPPDATA 'Microsoft\Windows\Fonts'
} else { $DestDir }
$keyPath = if ([string]::IsNullOrWhiteSpace($RegistryKey)) { $DefaultRegistryKey } else { $RegistryKey }

if ($chosen -eq 'install') {
    exit (Invoke-FontInstall -Fonts $fonts -TargetDir $targetDir -KeyPath $keyPath)
}
exit (Invoke-FontRemove -Fonts $fonts -TargetDir $targetDir -KeyPath $keyPath)
