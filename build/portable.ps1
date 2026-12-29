[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Target,
    [string]$Tag = '',
    [switch]$NoDefaultFeatures,
    [switch]$WithNormal,
    [switch]$WithSbom,
    [string]$OutDir = 'dist',
    [switch]$SkipBuild
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$missing = @()

function Test-RequiredTool {
    param(
        [Parameter(Mandatory = $true)][string]$Name,
        [Parameter(Mandatory = $true)][string]$InstallHint
    )
    if ($null -eq (Get-Command $Name -ErrorAction SilentlyContinue)) {
        [Console]::Error.WriteLine("Missing required tool: $Name")
        [Console]::Error.WriteLine("  Install: $InstallHint")
        return $false
    }
    return $true
}

if (-not $SkipBuild) {
    if ($Target -like '*-apple-darwin') {
        [Console]::Error.WriteLine("Target $Target requires macOS.")
        [Console]::Error.WriteLine("  Run on macOS: sh build/portable.sh --target $Target")
        exit 1
    }
    if ($Target -like '*-unknown-freebsd') {
        [Console]::Error.WriteLine("Target $Target requires FreeBSD.")
        [Console]::Error.WriteLine("  Run on FreeBSD: sh build/portable.sh --target $Target --no-default-features")
        exit 1
    }
    if ($Target -like '*-unknown-linux-*') {
        [Console]::Error.WriteLine("Target $Target requires Linux.")
        [Console]::Error.WriteLine("  Run on Linux: sh build/portable.sh --target $Target")
        exit 1
    }
    if ($Target -notlike '*-pc-windows-*') {
        [Console]::Error.WriteLine("Unsupported target for portable.ps1 on Windows: $Target")
        exit 1
    }
}

if (-not (Test-RequiredTool -Name 'cargo' -InstallHint 'Run build/install.ps1 --list (or winget install Rustlang.Rustup)')) { $missing += 'cargo' }
if (-not (Test-RequiredTool -Name 'cargo-about' -InstallHint 'cargo install cargo-about --version 0.9.3 --locked --features cli')) { $missing += 'cargo-about' }
if ($WithSbom -and -not (Test-RequiredTool -Name 'cargo-cyclonedx' -InstallHint 'cargo install cargo-cyclonedx --version 0.5.10 --locked')) { $missing += 'cargo-cyclonedx' }

if (-not $SkipBuild -and ($null -ne (Get-Command 'rustup' -ErrorAction SilentlyContinue))) {
    $installedTargets = @(& rustup target list --installed 2>$null | ForEach-Object { $_.Trim() })
    if ($installedTargets -notcontains $Target) {
        [Console]::Error.WriteLine("Missing Rust target: $Target")
        [Console]::Error.WriteLine("  Install: rustup target add $Target")
        $missing += $Target
    }
}

$zipTool = $null
if ($Target -like '*-windows-*') {
    if ($null -ne (Get-Command 'zip' -ErrorAction SilentlyContinue)) {
        $zipTool = 'zip'
    } elseif ($null -ne (Get-Command 'tar.exe' -ErrorAction SilentlyContinue)) {
        $zipTool = 'bsdtar'
    } else {
        [Console]::Error.WriteLine('Missing required tool: tar.exe or zip')
        [Console]::Error.WriteLine('  Install: winget install GnuWin32.Zip (or use Windows 10/11 built-in tar.exe)')
        $missing += 'zip'
    }
} else {
    if (-not (Test-RequiredTool -Name 'tar' -InstallHint 'Use Windows 10/11 built-in tar.exe or install GNU tar')) { $missing += 'tar' }
}

if ($missing.Count -gt 0) { exit 1 }

function Invoke-Xtask {
    param([string[]]$Arguments)
    $output = & cargo run --quiet -p xtask -- @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "cargo xtask failed ($($Arguments -join ' ')) with exit code $LASTEXITCODE"
    }
    return $output
}

$workDir = Join-Path ([System.IO.Path]::GetTempPath()) ('oxysol-portable-' + [Guid]::NewGuid().ToString('N'))
Push-Location -LiteralPath $repoRoot
try {
    New-Item -ItemType Directory -Force -Path $workDir | Out-Null
    New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
    $resolvedOutDir = (Resolve-Path -LiteralPath $OutDir).Path

    if ([string]::IsNullOrWhiteSpace($Tag)) {
        $Tag = (Invoke-Xtask -Arguments @('version', '--tag') | Select-Object -Last 1).Trim()
    }

    if (-not $SkipBuild) {
        $buildArgs = @('build', '--release', '--locked')
        if ($NoDefaultFeatures) { $buildArgs += '--no-default-features' }
        $buildArgs += @('--target', $Target, '-p', 'oxysol')
        & cargo @buildArgs
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build failed with exit code $LASTEXITCODE"
        }
    }

    $licensesFile = Join-Path $workDir 'THIRD-PARTY-LICENSES.md'
    $licenseArgs = @('release', 'licenses', '--target', $Target)
    if ($NoDefaultFeatures) { $licenseArgs += '--no-default-features' }
    $licenseArgs += @('--out', $licensesFile)
    Invoke-Xtask -Arguments $licenseArgs | Out-Null

    $fileEntries = @(Invoke-Xtask -Arguments @('release', 'files', '--target', $Target))

    function Write-ReleaseArchive {
        param([bool]$Portable)
        $nameArgs = @('release', 'name', '--target', $Target, '--version', $Tag)
        if ($Portable) { $nameArgs += '--portable' }
        $stem = (Invoke-Xtask -Arguments ($nameArgs + '--stem') | Select-Object -Last 1).Trim()
        $archive = (Invoke-Xtask -Arguments $nameArgs | Select-Object -Last 1).Trim()

        $stage = Join-Path $workDir $stem
        if (Test-Path -LiteralPath $stage) { Remove-Item -Recurse -Force -LiteralPath $stage }
        New-Item -ItemType Directory -Force -Path $stage | Out-Null

        foreach ($line in $fileEntries) {
            if ([string]::IsNullOrWhiteSpace($line)) { continue }
            $parts = $line -split "`t", 2
            $src = $parts[0]
            $dst = $parts[1]
            if ($src -eq 'THIRD-PARTY-LICENSES.md') { $src = $licensesFile }
            if (-not (Test-Path -LiteralPath $src -PathType Leaf)) {
                throw "Missing required archive file: $src"
            }
            $dstPath = Join-Path $stage $dst
            $dstParent = Split-Path -Parent $dstPath
            New-Item -ItemType Directory -Force -Path $dstParent | Out-Null
            Copy-Item -LiteralPath $src -Destination $dstPath
        }

        if ($Portable) {
            $markerPath = Join-Path $stage 'oxysol.portable'
            Invoke-Xtask -Arguments @('release', 'portable-marker', '--target', $Target, '--out', $markerPath) | Out-Null
        }

        $outPath = Join-Path $resolvedOutDir $archive
        if (Test-Path -LiteralPath $outPath) { Remove-Item -Force -LiteralPath $outPath }

        if ($archive.EndsWith('.zip')) {
            if ($zipTool -eq 'zip') {
                Push-Location -LiteralPath $workDir
                try {
                    & zip -q -r $outPath $stem
                    if ($LASTEXITCODE -ne 0) { throw "zip failed with exit code $LASTEXITCODE" }
                } finally {
                    Pop-Location
                }
            } else {
                & tar.exe -a -c -f $outPath -C $workDir $stem
                if ($LASTEXITCODE -ne 0) { throw "tar.exe failed with exit code $LASTEXITCODE" }
            }
        } else {
            & tar -C $workDir -czf $outPath $stem
            if ($LASTEXITCODE -ne 0) { throw "tar failed with exit code $LASTEXITCODE" }
        }
        Write-Output "Wrote $outPath"
    }

    if ($WithNormal) { Write-ReleaseArchive -Portable $false }
    Write-ReleaseArchive -Portable $true

    if ($WithSbom) {
        $sbomArgs = @('release', 'sbom', '--target', $Target, '--version', $Tag)
        if ($NoDefaultFeatures) { $sbomArgs += '--no-default-features' }
        $sbomArgs += @('--out-dir', $resolvedOutDir)
        Invoke-Xtask -Arguments $sbomArgs | Out-Null
    }
} finally {
    Pop-Location
    if (Test-Path -LiteralPath $workDir) {
        Remove-Item -Recurse -Force -LiteralPath $workDir
    }
}
