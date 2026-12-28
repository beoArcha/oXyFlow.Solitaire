[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Installer,
    [Parameter(Mandatory = $true)]
    [string]$ExpectedVersion,
    [string]$PortableZip = ''
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$resolvedInstaller = (Resolve-Path -LiteralPath $Installer).Path
$bareVersion = $ExpectedVersion.TrimStart('v')
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\oXySol'
$dataDir = Join-Path $env:APPDATA 'oXyFlow\oXySol\data'
$sentinelPath = Join-Path $dataDir 'ci-sentinel.txt'
$sentinelText = 'oxysol-installer-data-survival-check-' + [Guid]::NewGuid().ToString('N')
$shortcutPath = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\oXySol.lnk'
$fontPath = Join-Path $env:LOCALAPPDATA 'Microsoft\Windows\Fonts\oXySolMono-Regular.ttf'
$installLog = Join-Path ([System.IO.Path]::GetTempPath()) ('oxysol-install-' + [Guid]::NewGuid().ToString('N') + '.log')
$uninstallLog = Join-Path ([System.IO.Path]::GetTempPath()) ('oxysol-uninstall-' + [Guid]::NewGuid().ToString('N') + '.log')

function Get-UserPathSegments {
    $raw = (Get-ItemProperty -Path 'HKCU:\Environment' -Name 'Path' -ErrorAction SilentlyContinue).Path
    if ([string]::IsNullOrEmpty($raw)) { return @() }
    return @($raw -split ';' | Where-Object { -not [string]::IsNullOrWhiteSpace($_) } | ForEach-Object { $_.Trim().TrimEnd('\').ToLowerInvariant() })
}

function Get-OxysolUninstallEntry {
    Get-ChildItem -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue |
        ForEach-Object { Get-ItemProperty -Path $_.PSPath -ErrorAction SilentlyContinue } |
        Where-Object { ($_.PSObject.Properties['DisplayName']) -and ($_.DisplayName -eq 'oXySol') }
}

function Invoke-SilentInstaller {
    param([string]$LogFile)
    $argsList = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', "/LOG=$LogFile")
    $proc = Start-Process -FilePath $resolvedInstaller -ArgumentList $argsList -Wait -PassThru
    if ($proc.ExitCode -ne 0) {
        if (Test-Path -LiteralPath $LogFile) {
            Get-Content -LiteralPath $LogFile | Select-Object -Last 60 | Write-Error
        }
        throw "Installer exited with code $($proc.ExitCode)"
    }
}

$sentinelCreated = $false
$dataDirExisted = Test-Path -LiteralPath $dataDir
try {
    Write-Output "==> Seeding sentinel in $sentinelPath"
    New-Item -ItemType Directory -Force -Path $dataDir | Out-Null
    Set-Content -LiteralPath $sentinelPath -Value $sentinelText -NoNewline
    $sentinelCreated = $true

    Write-Output "==> Silent install: $resolvedInstaller"
    Invoke-SilentInstaller -LogFile $installLog

    Write-Output '==> Checking installed files and absence of oxysol.portable'
    foreach ($rel in @('oxysol.exe', 'LICENSE', 'README.md', 'THIRD-PARTY-LICENSES.md', 'fonts\OFL.txt', 'fonts\NOTICE.md')) {
        $full = Join-Path $installDir $rel
        if (-not (Test-Path -LiteralPath $full -PathType Leaf)) {
            throw "Missing installed file: $full"
        }
    }
    $portableMarker = Join-Path $installDir 'oxysol.portable'
    if (Test-Path -LiteralPath $portableMarker) {
        throw "Installer must not ship oxysol.portable: $portableMarker"
    }

    Write-Output '==> Checking Installed apps entry'
    $entry = @(Get-OxysolUninstallEntry)
    if ($entry.Count -ne 1) {
        throw "Expected 1 Installed apps entry for oXySol, found $($entry.Count)"
    }
    if ($entry[0].DisplayVersion -ne $bareVersion) {
        throw "Expected DisplayVersion $bareVersion, got $($entry[0].DisplayVersion)"
    }

    Write-Output '==> Checking Start menu shortcut'
    if (-not (Test-Path -LiteralPath $shortcutPath -PathType Leaf)) {
        throw "Missing Start menu shortcut: $shortcutPath"
    }
    $shell = New-Object -ComObject WScript.Shell
    $lnk = $shell.CreateShortcut($shortcutPath)
    if ($lnk.TargetPath.ToLowerInvariant() -ne (Join-Path $installDir 'oxysol.exe').ToLowerInvariant()) {
        throw "Shortcut TargetPath mismatch: $($lnk.TargetPath)"
    }
    if ($lnk.WorkingDirectory.TrimEnd('\').ToLowerInvariant() -eq $installDir.TrimEnd('\').ToLowerInvariant()) {
        throw "Shortcut WorkingDirectory must not be the install folder: $($lnk.WorkingDirectory)"
    }

    Write-Output '==> Checking user PATH entry'
    $normInstall = $installDir.TrimEnd('\').ToLowerInvariant()
    $pathSegments = @(Get-UserPathSegments)
    if ($pathSegments -notcontains $normInstall) {
        throw "Install directory missing from HKCU:\Environment\Path: $installDir"
    }

    Write-Output '==> Checking per-user card font'
    if (-not (Test-Path -LiteralPath $fontPath -PathType Leaf)) {
        throw "Missing per-user font file: $fontPath"
    }
    $fontProps = Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\Fonts' -ErrorAction Stop
    $fontRegistered = @($fontProps.PSObject.Properties | Where-Object { $_.Name -like '*oXySol Mono*' })
    if ($fontRegistered.Count -lt 1) {
        throw 'oXySol Mono font is not registered in HKCU Fonts key'
    }

    Write-Output '==> Running installed oxysol.exe --version'
    $exePath = Join-Path $installDir 'oxysol.exe'
    $verOut = (& $exePath --version) -join "`n"
    if ($LASTEXITCODE -ne 0) {
        throw "oxysol.exe --version exited with code $LASTEXITCODE"
    }
    Write-Output $verOut
    if ($verOut -notlike "*$bareVersion*") {
        throw "oxysol.exe --version did not contain $bareVersion"
    }

    Write-Output '==> Verifying data survived install and re-running installer as update'
    if ((Get-Content -Raw -LiteralPath $sentinelPath) -ne $sentinelText) {
        throw 'Sentinel data changed during install'
    }
    Invoke-SilentInstaller -LogFile $installLog
    if ((Get-Content -Raw -LiteralPath $sentinelPath) -ne $sentinelText) {
        throw 'Sentinel data changed during update install'
    }
    $matchCount = @(Get-UserPathSegments | Where-Object { $_ -eq $normInstall }).Count
    if ($matchCount -ne 1) {
        throw "Expected exactly 1 PATH entry after update install, found $matchCount"
    }

    Write-Output '==> Silent uninstall'
    $uninsExe = Join-Path $installDir 'unins000.exe'
    $uninsProc = Start-Process -FilePath $uninsExe -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=$uninstallLog" -Wait -PassThru
    if ($uninsProc.ExitCode -ne 0) {
        throw "Uninstaller exited with code $($uninsProc.ExitCode)"
    }
    $deadline = (Get-Date).AddSeconds(20)
    while ((Get-Date) -lt $deadline) {
        $exeGone = -not (Test-Path -LiteralPath $exePath)
        $entryGone = (@(Get-OxysolUninstallEntry).Count -eq 0)
        $shortcutGone = -not (Test-Path -LiteralPath $shortcutPath)
        $pathGone = (@(Get-UserPathSegments) -notcontains $normInstall)
        if ($exeGone -and $entryGone -and $shortcutGone -and $pathGone) { break }
        Start-Sleep -Milliseconds 300
    }
    if (Test-Path -LiteralPath $exePath) { throw "oxysol.exe still exists after uninstall: $exePath" }
    if (@(Get-OxysolUninstallEntry).Count -ne 0) { throw 'Installed apps entry still exists after uninstall' }
    if (Test-Path -LiteralPath $shortcutPath) { throw "Start menu shortcut still exists after uninstall: $shortcutPath" }
    if (@(Get-UserPathSegments) -contains $normInstall) { throw "Install directory still in HKCU:\Environment\Path after uninstall: $installDir" }

    Write-Output '==> Verifying data survived uninstall'
    if (-not (Test-Path -LiteralPath $sentinelPath -PathType Leaf)) {
        throw "Sentinel data was deleted by uninstall: $sentinelPath"
    }
    if ((Get-Content -Raw -LiteralPath $sentinelPath) -ne $sentinelText) {
        throw 'Sentinel data changed during uninstall'
    }

    if (-not [string]::IsNullOrWhiteSpace($PortableZip)) {
        Write-Output "==> Checking portable archive: $PortableZip"
        $pDir = Join-Path ([System.IO.Path]::GetTempPath()) ('oxysol-portable-check-' + [Guid]::NewGuid().ToString('N'))
        try {
            Expand-Archive -Path $PortableZip -DestinationPath $pDir -Force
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
            $pVer = (& $pExe --version) -join "`n"
            if ($LASTEXITCODE -ne 0 -or $pVer -notlike "*$bareVersion*") {
                throw "Portable oxysol.exe --version failed or missed ${bareVersion}: $pVer"
            }
        } finally {
            if (Test-Path -LiteralPath $pDir) { Remove-Item -Recurse -Force -LiteralPath $pDir -ErrorAction SilentlyContinue }
        }
    }

    Write-Output "PASS: Windows installer and data survival verified for $bareVersion"
} finally {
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
