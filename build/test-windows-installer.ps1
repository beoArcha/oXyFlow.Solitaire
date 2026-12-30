[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Installer,
    [Parameter(Mandatory = $true)]
    [string]$ExpectedVersion,
    [string]$PortableZip = '',
    [string]$FontsManifest = ''
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$ManifestColumns = 5
$FontReleaseSeconds = 15
$FontsRegistryKey = 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\Fonts'
$resolvedInstaller = (Resolve-Path -LiteralPath $Installer).Path
$resolvedPortableZip = $PortableZip
$bareVersion = $ExpectedVersion.TrimStart('v')
$repoRoot = Split-Path -Parent $PSScriptRoot
$resolvedFontsManifest = if ([string]::IsNullOrWhiteSpace($FontsManifest)) {
    Join-Path $repoRoot 'packaging\fonts\fonts.tsv'
} else {
    (Resolve-Path -LiteralPath $FontsManifest).Path
}
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\oXySol'
$exePath = Join-Path $installDir 'oxysol.exe'
$uninsExe = Join-Path $installDir 'unins000.exe'
$fontsDir = Join-Path $env:LOCALAPPDATA 'Microsoft\Windows\Fonts'
$dataDir = Join-Path $env:APPDATA 'oXyFlow\oXySol\data'
$sentinelPath = Join-Path $dataDir 'ci-sentinel.txt'
$sentinelText = 'oxysol-installer-data-survival-check-' + [Guid]::NewGuid().ToString('N')
$shortcutPath = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\oXySol.lnk'
$desktopDir = [Environment]::GetFolderPath([Environment+SpecialFolder]::DesktopDirectory)
$desktopShortcutPath = Join-Path $desktopDir 'oXySol.lnk'
$unrelatedShortcutPath = Join-Path $desktopDir ('oxysol-ci-unrelated-' + [Guid]::NewGuid().ToString('N') + '.lnk')
$unrelatedFontFile = 'oxysol-ci-unrelated-' + [Guid]::NewGuid().ToString('N') + '.ttf'
$unrelatedFontPath = Join-Path $fontsDir $unrelatedFontFile
$unrelatedRegName = 'oXySol CI Unrelated (TrueType)'
$installLog = Join-Path ([System.IO.Path]::GetTempPath()) ('oxysol-install-' + [Guid]::NewGuid().ToString('N') + '.log')
$uninstallLog = Join-Path ([System.IO.Path]::GetTempPath()) ('oxysol-uninstall-' + [Guid]::NewGuid().ToString('N') + '.log')

function Read-FontManifest {
    param([string]$Path)
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "Font manifest not found: $Path"
    }
    $entries = @()
    $lineNo = 0
    foreach ($raw in [System.IO.File]::ReadAllLines($Path)) {
        $lineNo++
        $line = $raw.TrimEnd("`r")
        if ([string]::IsNullOrWhiteSpace($line) -or $line.TrimStart().StartsWith('#')) { continue }
        $parts = $line -split "`t"
        $emptyCount = @($parts | Where-Object { [string]::IsNullOrWhiteSpace($_) }).Count
        if ($parts.Count -ne $ManifestColumns -or $emptyCount -gt 0) {
            throw "${Path}:${lineNo}: expected $ManifestColumns non-empty tab-separated columns."
        }
        $entries += [PSCustomObject]@{
            FileName = $parts[0]
            Family = $parts[1]
            RegistryName = $parts[2]
            SourcePath = Join-Path $repoRoot ($parts[3] -replace '/', '\')
            ArchivePath = $parts[4]
            DestPath = Join-Path $fontsDir $parts[0]
            StagedPath = Join-Path $installDir ($parts[4] -replace '/', '\')
        }
    }
    if ($entries.Count -eq 0) { throw "${Path}: font list contains no entries." }
    return $entries
}

function Get-Sha256Hex {
    param([string]$Path)
    $sha256 = [System.Security.Cryptography.SHA256]::Create()
    $stream = $null
    try {
        $stream = [System.IO.File]::OpenRead($Path)
        return [System.BitConverter]::ToString($sha256.ComputeHash($stream)).Replace('-', '').ToLowerInvariant()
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

function Get-UserPathSegment {
    $raw = Get-RegistryValue -KeyPath 'HKCU:\Environment' -Name 'Path'
    if ([string]::IsNullOrEmpty($raw)) { return @() }
    return @($raw -split ';' | Where-Object { -not [string]::IsNullOrWhiteSpace($_) } | ForEach-Object { $_.Trim().TrimEnd('\').ToLowerInvariant() })
}

function Get-OxysolUninstallEntry {
    Get-ChildItem -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue |
        ForEach-Object { Get-ItemProperty -Path $_.PSPath -ErrorAction SilentlyContinue } |
        Where-Object { ($_.PSObject.Properties['DisplayName']) -and ($_.DisplayName -eq 'oXySol') }
}

function Invoke-SilentInstaller {
    param([string]$LogFile, [string[]]$ExtraArgs = @())
    $argsList = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', "/LOG=$LogFile") + $ExtraArgs
    $proc = Start-Process -FilePath $resolvedInstaller -ArgumentList $argsList -Wait -PassThru
    if ($proc.ExitCode -ne 0) {
        if (Test-Path -LiteralPath $LogFile) {
            Get-Content -LiteralPath $LogFile | Select-Object -Last 60 | ForEach-Object { [Console]::Error.WriteLine($_) }
        }
        throw "Installer exited with code $($proc.ExitCode)"
    }
}

function Invoke-SilentUninstaller {
    param([string]$LogFile, [string[]]$ExtraArgs = @())
    if (-not (Test-Path -LiteralPath $uninsExe -PathType Leaf)) {
        throw "Missing uninstaller: $uninsExe"
    }
    $argsList = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=$LogFile") + $ExtraArgs
    $proc = Start-Process -FilePath $uninsExe -ArgumentList $argsList -Wait -PassThru
    if ($proc.ExitCode -ne 0) {
        if (Test-Path -LiteralPath $LogFile) {
            Get-Content -LiteralPath $LogFile | Select-Object -Last 60 | ForEach-Object { [Console]::Error.WriteLine($_) }
        }
        throw "Uninstaller exited with code $($proc.ExitCode)"
    }
    $normInstall = $installDir.TrimEnd('\').ToLowerInvariant()
    $deadline = (Get-Date).AddSeconds(20)
    while ((Get-Date) -lt $deadline) {
        $exeGone = -not (Test-Path -LiteralPath $exePath)
        $entryGone = (@(Get-OxysolUninstallEntry).Count -eq 0)
        $shortcutGone = -not (Test-Path -LiteralPath $shortcutPath)
        $desktopShortcutGone = -not (Test-Path -LiteralPath $desktopShortcutPath)
        $pathGone = (@(Get-UserPathSegment) -notcontains $normInstall)
        if ($exeGone -and $entryGone -and $shortcutGone -and $desktopShortcutGone -and $pathGone) { break }
        Start-Sleep -Milliseconds 300
    }
    if (Test-Path -LiteralPath $exePath) { throw "oxysol.exe still exists after uninstall: $exePath" }
    if (@(Get-OxysolUninstallEntry).Count -ne 0) { throw 'Installed apps entry still exists after uninstall' }
    if (Test-Path -LiteralPath $shortcutPath) { throw "Start menu shortcut still exists after uninstall: $shortcutPath" }
    if (Test-Path -LiteralPath $desktopShortcutPath) { throw "Desktop shortcut still exists after uninstall: $desktopShortcutPath" }
    if (@(Get-UserPathSegment) -contains $normInstall) { throw "Install directory still in HKCU:\Environment\Path after uninstall: $installDir" }
    if (-not (Test-Path -LiteralPath $sentinelPath -PathType Leaf)) {
        throw "Sentinel data was deleted by uninstall: $sentinelPath"
    }
    if ((Get-Content -Raw -LiteralPath $sentinelPath) -ne $sentinelText) {
        throw 'Sentinel data changed during uninstall'
    }
}

# Windows keeps an installed font open, so its file cannot be written until the font is unloaded.
function Write-OlderFont {
    param([string]$Path)
    if ($null -eq ('OxysolTestFont' -as [type])) {
        Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
public static class OxysolTestFont {
    [DllImport("gdi32.dll", CharSet = CharSet.Unicode)]
    public static extern bool RemoveFontResource(string lpFileName);
}
'@
    }
    $deadline = (Get-Date).AddSeconds($FontReleaseSeconds)
    while ($true) {
        [OxysolTestFont]::RemoveFontResource($Path) | Out-Null
        try {
            [System.IO.File]::WriteAllBytes($Path, [System.Text.Encoding]::ASCII.GetBytes('older-font-placeholder'))
            return
        } catch {
            if ((Get-Date) -ge $deadline) { throw }
            Start-Sleep -Milliseconds 300
        }
    }
}

function Assert-FontsStaged {
    param([object[]]$Fonts)
    foreach ($font in $Fonts) {
        if (-not (Test-Path -LiteralPath $font.StagedPath -PathType Leaf)) {
            throw "Missing staged font file: $($font.StagedPath)"
        }
        if ((Get-Sha256Hex -Path $font.StagedPath) -ne (Get-Sha256Hex -Path $font.SourcePath)) {
            throw "Staged font differs from its source: $($font.StagedPath)"
        }
    }
}

function Assert-FontsInstalled {
    param([object[]]$Fonts)
    foreach ($font in $Fonts) {
        if (-not (Test-Path -LiteralPath $font.DestPath -PathType Leaf)) {
            throw "Missing per-user font file: $($font.DestPath)"
        }
        $expectedHash = Get-Sha256Hex -Path $font.SourcePath
        $actualHash = Get-Sha256Hex -Path $font.DestPath
        if ($actualHash -ne $expectedHash) {
            throw "Installed font hash mismatch for $($font.FileName): expected $expectedHash, got $actualHash"
        }
        $regVal = Get-RegistryValue -KeyPath $FontsRegistryKey -Name $font.RegistryName
        if ($regVal -ne $font.DestPath) {
            throw "Font registry mismatch for '$($font.RegistryName)': expected '$($font.DestPath)', got '$regVal'"
        }
    }
}

function Assert-FontsRemoved {
    param([object[]]$Fonts)
    foreach ($font in $Fonts) {
        if (Test-Path -LiteralPath $font.DestPath) {
            throw "oXySol font file still exists after removal: $($font.DestPath)"
        }
        $regVal = Get-RegistryValue -KeyPath $FontsRegistryKey -Name $font.RegistryName
        if ($null -ne $regVal) {
            throw "oXySol font registry entry still exists after removal: $($font.RegistryName)"
        }
    }
}

function Assert-OxysolShortcut {
    param([string]$Path, [string]$Label)
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "Missing $Label shortcut: $Path"
    }
    $shell = New-Object -ComObject WScript.Shell
    $lnk = $shell.CreateShortcut($Path)
    if ($lnk.TargetPath.ToLowerInvariant() -ne $exePath.ToLowerInvariant()) {
        throw "$Label shortcut TargetPath mismatch: $($lnk.TargetPath)"
    }
    if ($lnk.WorkingDirectory.TrimEnd('\').ToLowerInvariant() -eq $installDir.TrimEnd('\').ToLowerInvariant()) {
        throw "$Label shortcut WorkingDirectory must not be the install folder: $($lnk.WorkingDirectory)"
    }
    $iconPath = ($lnk.IconLocation -split ',')[0].Trim()
    if ($iconPath.ToLowerInvariant() -ne $exePath.ToLowerInvariant()) {
        throw "$Label shortcut IconLocation mismatch: $($lnk.IconLocation)"
    }
}

$fonts = @(Read-FontManifest -Path $resolvedFontsManifest)
$sentinelCreated = $false
$unrelatedCreated = $false
$unrelatedShortcutCreated = $false
$foreignDesktopShortcutCreated = $false
$lockStream = $null
$dataDirExisted = Test-Path -LiteralPath $dataDir
try {
    if (Test-Path -LiteralPath $desktopShortcutPath) {
        throw "Refusing to touch existing desktop shortcut: $desktopShortcutPath"
    }
    [Console]::Out.WriteLine("==> Seeding sentinel in $sentinelPath")
    New-Item -ItemType Directory -Force -Path $dataDir | Out-Null
    Set-Content -LiteralPath $sentinelPath -Value $sentinelText -NoNewline
    $sentinelCreated = $true

    [Console]::Out.WriteLine("==> Silent install: $resolvedInstaller")
    Invoke-SilentInstaller -LogFile $installLog

    [Console]::Out.WriteLine('==> Checking installed files and absence of oxysol.portable')
    foreach ($rel in @('oxysol.exe', 'LICENSE', 'README.md', 'THIRD-PARTY-LICENSES.md', 'fonts.ps1', 'fonts\fonts.tsv', 'fonts\OFL.txt', 'fonts\NOTICE.md')) {
        $full = Join-Path $installDir $rel
        if (-not (Test-Path -LiteralPath $full -PathType Leaf)) {
            throw "Missing installed file: $full"
        }
    }
    $portableMarker = Join-Path $installDir 'oxysol.portable'
    if (Test-Path -LiteralPath $portableMarker) {
        throw "Installer must not ship oxysol.portable: $portableMarker"
    }

    [Console]::Out.WriteLine('==> Checking Installed apps entry')
    $entry = @(Get-OxysolUninstallEntry)
    if ($entry.Count -ne 1) {
        throw "Expected 1 Installed apps entry for oXySol, found $($entry.Count)"
    }
    if ($entry[0].DisplayVersion -ne $bareVersion) {
        throw "Expected DisplayVersion $bareVersion, got $($entry[0].DisplayVersion)"
    }

    [Console]::Out.WriteLine('==> Checking Start menu shortcut and default absence of desktop shortcut')
    Assert-OxysolShortcut -Path $shortcutPath -Label 'Start menu'
    if (Test-Path -LiteralPath $desktopShortcutPath) {
        throw "Default silent install must not create a desktop shortcut: $desktopShortcutPath"
    }

    [Console]::Out.WriteLine('==> Checking user PATH entry')
    $normInstall = $installDir.TrimEnd('\').ToLowerInvariant()
    $pathSegments = @(Get-UserPathSegment)
    if ($pathSegments -notcontains $normInstall) {
        throw "Install directory missing from HKCU:\Environment\Path: $installDir"
    }

    [Console]::Out.WriteLine('==> Checking per-user card fonts')
    Assert-FontsStaged -Fonts $fonts
    Assert-FontsInstalled -Fonts $fonts

    [Console]::Out.WriteLine('==> Running installed oxysol.exe --version')
    $verOut = (& $exePath --version) -join "`n"
    if ($LASTEXITCODE -ne 0) {
        throw "oxysol.exe --version exited with code $LASTEXITCODE"
    }
    [Console]::Out.WriteLine($verOut)
    if ($verOut -notlike "*$bareVersion*") {
        throw "oxysol.exe --version did not contain $bareVersion"
    }

    [Console]::Out.WriteLine('==> Verifying data survived install, foreign oXySol.lnk survives default upgrade, and update replaces older fonts')
    if ((Get-Content -Raw -LiteralPath $sentinelPath) -ne $sentinelText) {
        throw 'Sentinel data changed during install'
    }
    $shell = New-Object -ComObject WScript.Shell
    $foreignTarget = Join-Path $env:SystemRoot 'System32\cmd.exe'
    $foreignLnk = $shell.CreateShortcut($desktopShortcutPath)
    $foreignLnk.TargetPath = $foreignTarget
    $foreignLnk.Save()
    $foreignDesktopShortcutCreated = $true
    foreach ($font in $fonts) {
        $oldHash = Get-Sha256Hex -Path $font.DestPath
        Write-OlderFont -Path $font.DestPath
        if ((Get-Sha256Hex -Path $font.DestPath) -eq $oldHash) {
            throw "Failed to plant older font bytes at $($font.DestPath)"
        }
    }
    Invoke-SilentInstaller -LogFile $installLog
    if ((Get-Content -Raw -LiteralPath $sentinelPath) -ne $sentinelText) {
        throw 'Sentinel data changed during update install'
    }
    Assert-FontsInstalled -Fonts $fonts
    $matchCount = @(Get-UserPathSegment | Where-Object { $_ -eq $normInstall }).Count
    if ($matchCount -ne 1) {
        throw "Expected exactly 1 PATH entry after update install, found $matchCount"
    }
    if (-not (Test-Path -LiteralPath $desktopShortcutPath -PathType Leaf)) {
        throw "Upgrade deleted foreign oXySol.lnk even though prior install did not select desktopicon: $desktopShortcutPath"
    }
    $afterForeignLnk = $shell.CreateShortcut($desktopShortcutPath)
    if ($afterForeignLnk.TargetPath.ToLowerInvariant() -ne $foreignTarget.ToLowerInvariant()) {
        throw "Upgrade modified foreign oXySol.lnk TargetPath: $($afterForeignLnk.TargetPath)"
    }
    Remove-Item -Force -LiteralPath $desktopShortcutPath
    $foreignDesktopShortcutCreated = $false

    [Console]::Out.WriteLine('==> Testing desktop shortcut creation, upgrade retention, untick cleanup, and removal')
    $shell = New-Object -ComObject WScript.Shell
    $unrelatedLnk = $shell.CreateShortcut($unrelatedShortcutPath)
    $unrelatedLnk.TargetPath = Join-Path $env:SystemRoot 'System32\cmd.exe'
    $unrelatedLnk.Save()
    $unrelatedShortcutCreated = $true

    Invoke-SilentInstaller -LogFile $installLog -ExtraArgs @('/MERGETASKS=desktopicon')
    Assert-OxysolShortcut -Path $desktopShortcutPath -Label 'Desktop'
    Assert-OxysolShortcut -Path $shortcutPath -Label 'Start menu'
    if (@(Get-UserPathSegment) -notcontains $normInstall) {
        throw "Install directory missing from HKCU:\Environment\Path after /MERGETASKS=desktopicon: $installDir"
    }

    Invoke-SilentInstaller -LogFile $installLog
    Assert-OxysolShortcut -Path $desktopShortcutPath -Label 'Desktop'

    Invoke-SilentInstaller -LogFile $installLog -ExtraArgs @('/MERGETASKS=!desktopicon')
    if (Test-Path -LiteralPath $desktopShortcutPath) {
        throw "Desktop shortcut remained after unticking task on upgrade: $desktopShortcutPath"
    }
    Assert-OxysolShortcut -Path $shortcutPath -Label 'Start menu'

    Invoke-SilentInstaller -LogFile $installLog -ExtraArgs @('/MERGETASKS=desktopicon')
    Assert-OxysolShortcut -Path $desktopShortcutPath -Label 'Desktop'

    [Console]::Out.WriteLine('==> Uninstall with No keeps card fonts and removes desktop shortcut only')
    Invoke-SilentUninstaller -LogFile $uninstallLog -ExtraArgs @('/REMOVEFONTS=no')
    Assert-FontsInstalled -Fonts $fonts
    if (-not (Test-Path -LiteralPath $unrelatedShortcutPath -PathType Leaf)) {
        throw "Unrelated desktop shortcut was deleted by uninstall: $unrelatedShortcutPath"
    }

    [Console]::Out.WriteLine('==> Reinstall and silent uninstall (default) keeps card fonts')
    Invoke-SilentInstaller -LogFile $installLog
    if (Test-Path -LiteralPath $desktopShortcutPath) {
        throw "Fresh silent install after uninstall must not create a desktop shortcut: $desktopShortcutPath"
    }
    Assert-FontsInstalled -Fonts $fonts
    Invoke-SilentUninstaller -LogFile $uninstallLog
    Assert-FontsInstalled -Fonts $fonts

    [Console]::Out.WriteLine('==> Reinstall and uninstall with Yes reports locked font without failing')
    Invoke-SilentInstaller -LogFile $installLog
    $lockedFont = $fonts[0]
    $lockStream = [System.IO.File]::Open($lockedFont.DestPath, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::Read)
    Invoke-SilentUninstaller -LogFile $uninstallLog -ExtraArgs @('/REMOVEFONTS=yes')
    if (-not (Test-Path -LiteralPath $lockedFont.DestPath -PathType Leaf)) {
        throw "Locked font file should remain when removal fails: $($lockedFont.DestPath)"
    }
    if ((Get-RegistryValue -KeyPath $FontsRegistryKey -Name $lockedFont.RegistryName) -ne $lockedFont.DestPath) {
        throw "Locked font registry entry should remain when removal fails: $($lockedFont.RegistryName)"
    }
    foreach ($font in $fonts | Select-Object -Skip 1) {
        if (Test-Path -LiteralPath $font.DestPath) {
            throw "Unlocked font file should be removed even when another font is locked: $($font.DestPath)"
        }
        if ($null -ne (Get-RegistryValue -KeyPath $FontsRegistryKey -Name $font.RegistryName)) {
            throw "Unlocked font registry entry should be removed even when another font is locked: $($font.RegistryName)"
        }
    }
    $lockStream.Dispose()
    $lockStream = $null

    [Console]::Out.WriteLine('==> Reinstall and uninstall with Yes removes only oXySol fonts')
    New-Item -ItemType Directory -Force -Path $fontsDir | Out-Null
    [System.IO.File]::WriteAllBytes($unrelatedFontPath, [System.Text.Encoding]::ASCII.GetBytes('keep-unrelated-font'))
    if (-not (Test-Path -LiteralPath $FontsRegistryKey)) { New-Item -Path $FontsRegistryKey -Force | Out-Null }
    Set-ItemProperty -LiteralPath $FontsRegistryKey -Name $unrelatedRegName -Value $unrelatedFontPath -Type String
    $unrelatedCreated = $true
    Invoke-SilentInstaller -LogFile $installLog
    Assert-FontsInstalled -Fonts $fonts
    Invoke-SilentUninstaller -LogFile $uninstallLog -ExtraArgs @('/REMOVEFONTS=yes')
    Assert-FontsRemoved -Fonts $fonts
    if (-not (Test-Path -LiteralPath $unrelatedFontPath -PathType Leaf)) {
        throw "Unrelated font file was deleted by uninstall: $unrelatedFontPath"
    }
    if ((Get-RegistryValue -KeyPath $FontsRegistryKey -Name $unrelatedRegName) -ne $unrelatedFontPath) {
        throw "Unrelated font registry entry was deleted by uninstall: $unrelatedRegName"
    }

    if (-not [string]::IsNullOrWhiteSpace($resolvedPortableZip)) {
        [Console]::Out.WriteLine("==> Checking portable archive: $resolvedPortableZip")
        $pDir = Join-Path ([System.IO.Path]::GetTempPath()) ('oxysol-portable-check-' + [Guid]::NewGuid().ToString('N'))
        try {
            Expand-Archive -Path $resolvedPortableZip -DestinationPath $pDir -Force
            $markerFound = @(Get-ChildItem -Recurse -Filter 'oxysol.portable' -Path $pDir)
            if ($markerFound.Count -ne 1) {
                throw "Expected 1 oxysol.portable marker in portable zip, found $($markerFound.Count)"
            }
            $fontScriptFound = @(Get-ChildItem -Recurse -Filter 'fonts.ps1' -Path $pDir)
            if ($fontScriptFound.Count -ne 1) {
                throw "Expected 1 fonts.ps1 helper in portable zip, found $($fontScriptFound.Count)"
            }
            $fontManifestFound = @(Get-ChildItem -Recurse -Filter 'fonts.tsv' -Path $pDir)
            if ($fontManifestFound.Count -ne 1) {
                throw "Expected 1 fonts.tsv list in portable zip, found $($fontManifestFound.Count)"
            }
            $pExe = @(Get-ChildItem -Recurse -Filter 'oxysol.exe' -Path $pDir)[0].FullName
            $pRoot = Split-Path -Parent $pExe
            foreach ($rel in @('LICENSE', 'fonts\OFL.txt', 'fonts\NOTICE.md')) {
                $full = Join-Path $pRoot $rel
                if (-not (Test-Path -LiteralPath $full -PathType Leaf)) {
                    throw "Portable zip is missing required file: $rel"
                }
            }
            foreach ($font in $fonts) {
                $full = Join-Path $pRoot ($font.ArchivePath -replace '/', '\')
                if (-not (Test-Path -LiteralPath $full -PathType Leaf)) {
                    throw "Portable zip is missing font file: $($font.ArchivePath)"
                }
            }
            $pVer = (& $pExe --version) -join "`n"
            if ($LASTEXITCODE -ne 0 -or $pVer -notlike "*$bareVersion*") {
                throw "Portable oxysol.exe --version failed or missed ${bareVersion}: $pVer"
            }
        } finally {
            if (Test-Path -LiteralPath $pDir) { Remove-Item -Recurse -Force -LiteralPath $pDir -ErrorAction SilentlyContinue }
        }
    }

    [Console]::Out.WriteLine("PASS: Windows installer, font lifecycle, and data survival verified for $bareVersion")
} finally {
    if ($null -ne $lockStream) { $lockStream.Dispose() }
    if ($foreignDesktopShortcutCreated -and (Test-Path -LiteralPath $desktopShortcutPath)) {
        Remove-Item -Force -LiteralPath $desktopShortcutPath -ErrorAction SilentlyContinue
    }
    if ($unrelatedShortcutCreated -and (Test-Path -LiteralPath $unrelatedShortcutPath)) {
        Remove-Item -Force -LiteralPath $unrelatedShortcutPath -ErrorAction SilentlyContinue
    }
    if ($unrelatedCreated) {
        if (Test-Path -LiteralPath $unrelatedFontPath) {
            Remove-Item -Force -LiteralPath $unrelatedFontPath -ErrorAction SilentlyContinue
        }
        if ($null -ne (Get-RegistryValue -KeyPath $FontsRegistryKey -Name $unrelatedRegName)) {
            Remove-ItemProperty -LiteralPath $FontsRegistryKey -Name $unrelatedRegName -ErrorAction SilentlyContinue
        }
    }
    if ($sentinelCreated -and (Test-Path -LiteralPath $sentinelPath)) {
        Remove-Item -Force -LiteralPath $sentinelPath -ErrorAction SilentlyContinue
    }
    if (-not $dataDirExisted -and (Test-Path -LiteralPath $dataDir)) {
        $remaining = @(Get-ChildItem -LiteralPath $dataDir -ErrorAction SilentlyContinue)
        if ($remaining.Count -eq 0) {
            Remove-Item -Force -LiteralPath $dataDir -ErrorAction SilentlyContinue
        }
    }
    Remove-Item -Force -LiteralPath $installLog, $uninstallLog -ErrorAction SilentlyContinue
}
