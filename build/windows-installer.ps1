[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet('x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc')]
    [string]$Target,
    [string]$Tag = '',
    [switch]$WithPortable,
    [switch]$WithSbom,
    [string]$OutDir = 'dist',
    [switch]$SkipBuild,
    [string]$IsccPath = ''
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$InnoVersion = '7.1.1'
$InnoUrl = "https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-$InnoVersion-x64.exe"
$InnoSha256 = '8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0'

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

if (-not (Test-RequiredTool -Name 'cargo' -InstallHint 'Run build/install.ps1 --list (or winget install Rustlang.Rustup)')) { $missing += 'cargo' }
if (-not (Test-RequiredTool -Name 'cargo-about' -InstallHint 'cargo install cargo-about --version 0.9.3 --locked --features cli')) { $missing += 'cargo-about' }
if ($WithSbom -and -not (Test-RequiredTool -Name 'cargo-cyclonedx' -InstallHint 'cargo install cargo-cyclonedx --version 0.5.10 --locked')) { $missing += 'cargo-cyclonedx' }
if ($WithPortable -and ($null -eq (Get-Command 'zip' -ErrorAction SilentlyContinue)) -and ($null -eq (Get-Command 'tar.exe' -ErrorAction SilentlyContinue))) {
    [Console]::Error.WriteLine('Missing required tool: tar.exe or zip')
    [Console]::Error.WriteLine('  Install: winget install GnuWin32.Zip (or use Windows 10/11 built-in tar.exe)')
    $missing += 'tar'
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

if ($Target -eq 'x86_64-pc-windows-msvc') {
    $archAllowed = 'x64compatible'
    $archMode = 'x64compatible'
} else {
    $archAllowed = 'arm64'
    $archMode = 'arm64'
}

$workDir = Join-Path ([System.IO.Path]::GetTempPath()) ('oxysol-win-setup-' + [Guid]::NewGuid().ToString('N'))
$innoDir = Join-Path $workDir 'inno'
$installedTempInno = $false

Push-Location -LiteralPath $repoRoot
try {
    New-Item -ItemType Directory -Force -Path $workDir | Out-Null
    New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
    $resolvedOutDir = (Resolve-Path -LiteralPath $OutDir).Path

    if ([string]::IsNullOrWhiteSpace($Tag)) {
        $Tag = (Invoke-Xtask -Arguments @('version', '--tag') | Select-Object -Last 1).Trim()
    }
    $bareVersion = $Tag.TrimStart('v')

    if (-not $SkipBuild) {
        $oldIncremental = [Environment]::GetEnvironmentVariable('CARGO_INCREMENTAL')
        [Environment]::SetEnvironmentVariable('CARGO_INCREMENTAL', '0')
        try {
            & cargo build --release --locked --target $Target -p oxysol
            if ($LASTEXITCODE -ne 0) {
                throw "cargo build failed with exit code $LASTEXITCODE"
            }
        } finally {
            [Environment]::SetEnvironmentVariable('CARGO_INCREMENTAL', $oldIncremental)
        }
    }

    if ([string]::IsNullOrWhiteSpace($IsccPath)) {
        $existingIscc = Get-Command 'ISCC.exe' -ErrorAction SilentlyContinue
        if ($null -ne $existingIscc) {
            $IsccPath = $existingIscc.Source
        } else {
            $innoSetupExe = Join-Path $workDir 'innosetup-setup.exe'
            Write-Output "Downloading Inno Setup $InnoVersion..."
            [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
            Invoke-WebRequest -Uri $InnoUrl -OutFile $innoSetupExe -UseBasicParsing
            $actualHash = (Get-FileHash -Algorithm SHA256 -Path $innoSetupExe).Hash.ToLowerInvariant()
            if ($actualHash -ne $InnoSha256) {
                throw "Inno Setup SHA-256 mismatch: expected $InnoSha256, got $actualHash"
            }
            $innoArgs = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', "/DIR=$innoDir")
            $proc = Start-Process -FilePath $innoSetupExe -ArgumentList $innoArgs -Wait -PassThru
            if ($proc.ExitCode -ne 0) {
                throw "Inno Setup installation failed with exit code $($proc.ExitCode)"
            }
            $installedTempInno = $true
            $IsccPath = Join-Path $innoDir 'ISCC.exe'
        }
    }

    if (-not (Test-Path -LiteralPath $IsccPath -PathType Leaf)) {
        throw "ISCC.exe not found at: $IsccPath"
    }

    $stage = Join-Path $workDir 'stage'
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    $licensesFile = Join-Path $stage 'THIRD-PARTY-LICENSES.md'
    Invoke-Xtask -Arguments @('release', 'licenses', '--target', $Target, '--out', $licensesFile) | Out-Null

    $fileEntries = @(Invoke-Xtask -Arguments @('release', 'files', '--target', $Target))
    foreach ($line in $fileEntries) {
        if ([string]::IsNullOrWhiteSpace($line)) { continue }
        $parts = $line -split "`t", 2
        $src = $parts[0]
        $dst = $parts[1]
        if ($src -eq 'THIRD-PARTY-LICENSES.md') { continue }
        if (-not (Test-Path -LiteralPath $src -PathType Leaf)) {
            throw "Missing required installer file: $src"
        }
        $dstPath = Join-Path $stage $dst
        $dstParent = Split-Path -Parent $dstPath
        New-Item -ItemType Directory -Force -Path $dstParent | Out-Null
        Copy-Item -LiteralPath $src -Destination $dstPath
    }

    $setupFileName = (Invoke-Xtask -Arguments @('release', 'package-name', '--format', 'exe', '--target', $Target, '--version', $Tag) | Select-Object -Last 1).Trim()
    $outputBase = [System.IO.Path]::GetFileNameWithoutExtension($setupFileName)
    $issPath = Join-Path $repoRoot 'packaging\windows\oxysol.iss'

    $isccArgs = @(
        "/DAppVersion=$bareVersion",
        "/DStageDir=$stage",
        "/DOutputDir=$resolvedOutDir",
        "/DOutputBaseFilename=$outputBase",
        "/DArchAllowed=$archAllowed",
        "/DArchMode=$archMode",
        "/DRepoRoot=$repoRoot",
        $issPath
    )
    & $IsccPath @isccArgs
    if ($LASTEXITCODE -ne 0) {
        throw "ISCC.exe failed with exit code $LASTEXITCODE"
    }
    Write-Output "Wrote $(Join-Path $resolvedOutDir $setupFileName)"

    if ($WithPortable) {
        $portableScript = Join-Path $repoRoot 'build\portable.ps1'
        $portableParams = @{
            Target = $Target
            Tag = $Tag
            OutDir = $resolvedOutDir
            SkipBuild = $true
        }
        if ($WithSbom) { $portableParams.WithSbom = $true }
        & $portableScript @portableParams
    } elseif ($WithSbom) {
        Invoke-Xtask -Arguments @('release', 'sbom', '--target', $Target, '--version', $Tag, '--out-dir', $resolvedOutDir) | Out-Null
    }
} finally {
    if ($installedTempInno) {
        $innoUnins = Join-Path $innoDir 'unins000.exe'
        if (Test-Path -LiteralPath $innoUnins -PathType Leaf) {
            Start-Process -FilePath $innoUnins -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait | Out-Null
        }
    }
    Pop-Location
    if (Test-Path -LiteralPath $workDir) {
        Remove-Item -Recurse -Force -LiteralPath $workDir -ErrorAction SilentlyContinue
    }
}
