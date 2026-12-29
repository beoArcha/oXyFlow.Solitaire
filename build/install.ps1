$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$RepoTarballUrl = 'https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz'
$WingetRustupId = 'Rustlang.Rustup'
$WingetBuildToolsId = 'Microsoft.VisualStudio.2022.BuildTools'
$DefaultRustVersion = '1.99.1'

$script:Mode = ''
$script:NoAudio = $false
$script:Target = ''
$script:ExpectedRustVersion = $DefaultRustVersion
$script:ActualRustVersion = ''
$script:MissingCurl = $false
$script:MissingTar = $false
$script:MissingRust = $false
$script:MissingRustVersion = $false
$script:MissingTarget = $false
$script:MissingMsvc = $false
$script:UnsupportedCrossTarget = $false
$script:MissingCount = 0
$script:HasWinget = $false

function Write-Line {
    param(
        [string]$Text = '',
        [switch]$ErrorStream
    )
    if ($ErrorStream) {
        [Console]::Error.WriteLine($Text)
    } else {
        [Console]::Out.WriteLine($Text)
    }
}

function Show-Usage {
    Write-Line 'Usage: install.ps1 [MODE] [--target <triple>] [--no-audio] [--help]'
    Write-Line ''
    Write-Line 'Modes:'
    Write-Line '  --check, -Check               Check every build dependency (Rust version, target, tools),'
    Write-Line '                                print every missing part with its install command, and exit non-zero.'
    Write-Line '  --list, -List                 List every missing dependency and the command to install it (exit 0).'
    Write-Line '  --install, -Install           Install missing dependencies (after asking), re-check, then build'
    Write-Line '                                and install oxysol from the release branch into %USERPROFILE%\.cargo\bin.'
    Write-Line ''
    Write-Line 'Options:'
    Write-Line '  --target, -Target <triple>    Target triple to check (defaults to the rustc host target).'
    Write-Line '  --no-audio, -NoAudio          Build with --no-default-features.'
    Write-Line '  -h, --help, -Help             Show this help message.'
    Write-Line ''
    Write-Line 'Without a mode flag, an interactive terminal asks which mode to run;'
    Write-Line 'a non-interactive run behaves like --list.'
    Write-Line 'After installing the game interactively, the script asks whether to install'
    Write-Line 'the oXySol fonts for the current user.'
}

function Select-InstallMode {
    param([string]$SelectedMode)
    if ($script:Mode -ne '' -and $script:Mode -ne $SelectedMode) {
        Write-Line "Conflicting mode flags: --$($script:Mode) and --$SelectedMode" -ErrorStream
        exit 2
    }
    $script:Mode = $SelectedMode
}

function Read-CommandLine {
    param([string[]]$CliArgs)
    for ($i = 0; $i -lt $CliArgs.Count; $i++) {
        $arg = $CliArgs[$i]
        $lower = $arg.ToLowerInvariant()
        if ($lower -eq '--target' -or $lower -eq '-target') {
            if ($i + 1 -ge $CliArgs.Count -or [string]::IsNullOrWhiteSpace($CliArgs[$i + 1])) {
                Write-Line 'Missing value for --target' -ErrorStream
                Show-Usage
                exit 2
            }
            $script:Target = $CliArgs[$i + 1]
            $i++
            continue
        }
        if ($lower.StartsWith('--target=')) {
            $val = $arg.Substring('--target='.Length)
            if ([string]::IsNullOrWhiteSpace($val)) {
                Write-Line 'Missing value for --target' -ErrorStream
                Show-Usage
                exit 2
            }
            $script:Target = $val
            continue
        }
        switch ($lower) {
            '--check' { Select-InstallMode 'check' }
            '-check' { Select-InstallMode 'check' }
            '--list' { Select-InstallMode 'list' }
            '-list' { Select-InstallMode 'list' }
            '--install' { Select-InstallMode 'install' }
            '-install' { Select-InstallMode 'install' }
            '--no-audio' { $script:NoAudio = $true }
            '-noaudio' { $script:NoAudio = $true }
            '-h' { Show-Usage; exit 0 }
            '--help' { Show-Usage; exit 0 }
            '-help' { Show-Usage; exit 0 }
            default {
                Write-Line "Unknown option: $arg" -ErrorStream
                Show-Usage
                exit 2
            }
        }
    }
}

function Add-CargoToPath {
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
    $cargoBin = Join-Path $cargoHome 'bin'
    if (Test-Path -LiteralPath $cargoBin) {
        $entries = $env:PATH -split ';'
        if ($entries -notcontains $cargoBin) {
            $env:PATH = "$cargoBin;$env:PATH"
        }
    }
}

function Get-ExpectedRustVersion {
    if (-not [string]::IsNullOrEmpty($PSScriptRoot)) {
        $toolchainFile = Join-Path (Split-Path -Parent $PSScriptRoot) 'rust-toolchain.toml'
        if (Test-Path -LiteralPath $toolchainFile -PathType Leaf) {
            $lines = Get-Content -LiteralPath $toolchainFile -ErrorAction SilentlyContinue
            foreach ($line in $lines) {
                if ($line -match '^\s*channel\s*=\s*"([^"]+)"') {
                    return $Matches[1]
                }
            }
        }
    }
    return $DefaultRustVersion
}

function Invoke-QuietNative {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [Parameter(Mandatory = $true)][string[]]$Arguments
    )
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $output = @(& $FilePath @Arguments 2>$null)
        return $output
    } finally {
        $ErrorActionPreference = $prevEap
    }
}

function Resolve-TargetTriple {
    if (-not [string]::IsNullOrEmpty($script:Target)) {
        return
    }
    if ($null -ne (Get-Command rustc.exe -ErrorAction SilentlyContinue)) {
        $info = Invoke-QuietNative -FilePath 'rustc.exe' -Arguments @('-vV')
        foreach ($line in $info) {
            if ($line -match '^host:\s*(\S+)') {
                $script:Target = $Matches[1]
                return
            }
        }
    }
}

function Get-VcToolsComponent {
    if ($script:Target -like 'aarch64-pc-windows-msvc') {
        return 'Microsoft.VisualStudio.Component.VC.Tools.ARM64'
    }
    return 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64'
}

function Test-MsvcLink {
    $component = Get-VcToolsComponent
    $archSubdir = if ($script:Target -like 'aarch64-*') {
        'arm64'
    } elseif ($script:Target -like 'i686-*') {
        'x86'
    } else {
        'x64'
    }

    $pathLinks = @(Get-Command link.exe -All -ErrorAction SilentlyContinue | Where-Object {
        $_.Source -notmatch '\\usr\\bin\\link\.exe$' -and $_.Source -notmatch '\\Git\\' -and $_.Source -match "\\$archSubdir\\link\.exe$"
    })
    if ($pathLinks.Count -gt 0) {
        return $true
    }

    $pf86 = [Environment]::GetFolderPath('ProgramFilesX86')
    if (-not [string]::IsNullOrEmpty($pf86)) {
        $vswhere = Join-Path $pf86 'Microsoft Visual Studio\Installer\vswhere.exe'
        if (Test-Path -LiteralPath $vswhere) {
            $installPath = (Invoke-QuietNative -FilePath $vswhere -Arguments @('-latest', '-products', '*', '-requires', $component, '-property', 'installationPath') | Select-Object -First 1)
            if (-not [string]::IsNullOrEmpty($installPath)) {
                $vcTools = Join-Path $installPath 'VC\Tools\MSVC'
                if (Test-Path -LiteralPath $vcTools) {
                    $found = Get-ChildItem -Path $vcTools -Filter 'link.exe' -Recurse -ErrorAction SilentlyContinue |
                        Where-Object { $_.FullName -match "\\$archSubdir\\link\.exe$" } |
                        Select-Object -First 1
                    if ($null -ne $found) {
                        return $true
                    }
                }
            }
        }
    }

    return $false
}

# Compares major, minor and patch as numbers, so 1.100.0 is newer than 1.99.1.
function Test-RustVersionAtLeast {
    param(
        [string]$Have,
        [string]$Want
    )
    if ($Want -notmatch '^\d+\.\d+(\.\d+)?') { return $true }
    $wanted = [version]$Matches[0]
    if ($Have -notmatch '^\d+\.\d+(\.\d+)?') { return $false }
    return ([version]$Matches[0] -ge $wanted)
}

function Test-RustToolchain {
    $hasRustup = ($null -ne (Get-Command rustup.exe -ErrorAction SilentlyContinue))
    $hasCargo = ($null -ne (Get-Command cargo.exe -ErrorAction SilentlyContinue))
    $hasRustc = ($null -ne (Get-Command rustc.exe -ErrorAction SilentlyContinue))
    if (-not $hasRustup -or -not $hasCargo -or -not $hasRustc) {
        $script:MissingRust = $true
        $script:MissingCount++
        return
    }

    $versionLine = (Invoke-QuietNative -FilePath 'rustc.exe' -Arguments @('--version') | Select-Object -First 1)
    if ($versionLine -match '^rustc\s+(\S+)') {
        $script:ActualRustVersion = $Matches[1]
    }
    if (-not (Test-RustVersionAtLeast -Have $script:ActualRustVersion -Want $script:ExpectedRustVersion)) {
        $script:MissingRustVersion = $true
        $script:MissingCount++
    }

    if (-not $script:UnsupportedCrossTarget -and -not [string]::IsNullOrEmpty($script:Target)) {
        $installedTargets = @(Invoke-QuietNative -FilePath 'rustup.exe' -Arguments @('target', 'list', '--installed') | ForEach-Object { $_.Trim() })
        if ($installedTargets -notcontains $script:Target) {
            $script:MissingTarget = $true
            $script:MissingCount++
        }
    }
}

function Test-Dependency {
    Add-CargoToPath
    $script:ExpectedRustVersion = Get-ExpectedRustVersion
    Resolve-TargetTriple

    $script:MissingCurl = $false
    $script:MissingTar = $false
    $script:MissingRust = $false
    $script:MissingRustVersion = $false
    $script:MissingTarget = $false
    $script:MissingMsvc = $false
    $script:UnsupportedCrossTarget = $false
    $script:MissingCount = 0
    $script:ActualRustVersion = ''

    $script:HasWinget = ($null -ne (Get-Command winget.exe -ErrorAction SilentlyContinue))

    if ($null -eq (Get-Command curl.exe -ErrorAction SilentlyContinue)) {
        $script:MissingCurl = $true
        $script:MissingCount++
    }

    if ($null -eq (Get-Command tar.exe -ErrorAction SilentlyContinue)) {
        $script:MissingTar = $true
        $script:MissingCount++
    }

    if (-not [string]::IsNullOrEmpty($script:Target) -and $script:Target -notlike '*-windows-*') {
        $script:UnsupportedCrossTarget = $true
        $script:MissingCount++
    } elseif (-not (Test-MsvcLink)) {
        $script:MissingMsvc = $true
        $script:MissingCount++
    }

    Test-RustToolchain
}

function Write-MissingReport {
    param([switch]$ErrorStream)
    $component = Get-VcToolsComponent

    Write-Line 'Missing build dependencies:' -ErrorStream:$ErrorStream
    if ($script:MissingCurl) { Write-Line '  - curl.exe (download tool)' -ErrorStream:$ErrorStream }
    if ($script:MissingTar) { Write-Line '  - tar.exe (archive extractor)' -ErrorStream:$ErrorStream }
    if ($script:UnsupportedCrossTarget) {
        Write-Line "  - Target $($script:Target) is not a Windows target; build it on its own operating system with build/install.sh" -ErrorStream:$ErrorStream
    }
    if ($script:MissingMsvc) {
        Write-Line "  - MSVC Build Tools with $component (link.exe for $($script:Target))" -ErrorStream:$ErrorStream
    }
    if ($script:MissingRust) { Write-Line '  - Rust (rustup / cargo)' -ErrorStream:$ErrorStream }
    if ($script:MissingRustVersion) {
        $found = if ($script:ActualRustVersion) { $script:ActualRustVersion } else { 'unknown' }
        Write-Line "  - Rust $($script:ExpectedRustVersion) or newer (found $found)" -ErrorStream:$ErrorStream
    }
    if ($script:MissingTarget) {
        Write-Line "  - Rust target $($script:Target)" -ErrorStream:$ErrorStream
    }

    Write-Line '' -ErrorStream:$ErrorStream
    Write-Line 'Install commands:' -ErrorStream:$ErrorStream
    if ($script:HasWinget) {
        if ($script:MissingCurl) {
            Write-Line '  winget install --id cURL.cURL -e --source winget' -ErrorStream:$ErrorStream
        }
        if ($script:MissingTar) {
            Write-Line '  winget install --id GnuWin32.Tar -e --source winget' -ErrorStream:$ErrorStream
        }
        if ($script:MissingMsvc) {
            Write-Line "  winget install --id $WingetBuildToolsId -e --source winget --override `"--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --add $component --includeRecommended`"" -ErrorStream:$ErrorStream
        }
        if ($script:MissingRust) {
            Write-Line "  winget install --id $WingetRustupId -e --source winget" -ErrorStream:$ErrorStream
        }
    } else {
        if ($script:MissingCurl -or $script:MissingTar -or $script:MissingMsvc -or $script:MissingRust) {
            Write-Line 'winget is not available. Install manually:' -ErrorStream:$ErrorStream
        }
        if ($script:MissingCurl -or $script:MissingTar) {
            Write-Line '  - Update Windows 10/11 (curl.exe and tar.exe are built in) or install curl and tar.' -ErrorStream:$ErrorStream
        }
        if ($script:MissingMsvc) {
            Write-Line "  - Visual Studio Build Tools (`"Desktop development with C++`" workload + $component): https://visualstudio.microsoft.com/visual-cpp-build-tools/" -ErrorStream:$ErrorStream
        }
        if ($script:MissingRust) {
            Write-Line '  - Rust (rustup-init.exe): https://rustup.rs' -ErrorStream:$ErrorStream
        }
    }
    if ($script:MissingRustVersion) {
        Write-Line "  rustup toolchain install $($script:ExpectedRustVersion)" -ErrorStream:$ErrorStream
        Write-Line "  rustup default $($script:ExpectedRustVersion)" -ErrorStream:$ErrorStream
    }
    if ($script:MissingTarget) {
        Write-Line "  rustup target add $($script:Target)" -ErrorStream:$ErrorStream
    }
    if ($script:UnsupportedCrossTarget) {
        Write-Line "  Run sh build/install.sh --check --target $($script:Target) on that operating system." -ErrorStream:$ErrorStream
    }
}

function Invoke-CheckMode {
    if ($script:MissingCount -eq 0) {
        Write-Line "All build dependencies are present (Rust $($script:ActualRustVersion), target $($script:Target))."
        return
    }
    Write-MissingReport -ErrorStream
    exit 1
}

function Invoke-ListMode {
    if ($script:MissingCount -eq 0) {
        Write-Line "All build dependencies are present (Rust $($script:ActualRustVersion), target $($script:Target))."
        return
    }
    Write-MissingReport
}

function Test-Interactive {
    if (-not [Environment]::UserInteractive) {
        return $false
    }
    try {
        return (-not [Console]::IsInputRedirected)
    } catch {
        return $true
    }
}

function Read-YesNo {
    param([string]$Prompt)
    try {
        $answer = Read-Host "$Prompt [y/N]"
    } catch {
        return $false
    }
    if ($null -eq $answer) {
        return $false
    }
    return ($answer.Trim() -match '^(y|yes)$')
}

function Invoke-OptionalFontInstall {
    param([string]$SourceDir)
    if (-not (Test-Interactive)) {
        Write-Line 'Non-interactive session: skipping font installation.'
        return
    }
    $fontScript = Join-Path $SourceDir 'packaging\fonts\fonts.ps1'
    if (-not (Test-Path -LiteralPath $fontScript -PathType Leaf)) {
        Write-Line 'Note: font helper was not found in the source archive; skipping font installation.'
        return
    }
    if (-not (Read-YesNo 'Install oXySol fonts for the current user (no administrator rights)?')) {
        Write-Line 'Skipping font installation.'
        return
    }
    $psExe = if ($PSVersionTable.PSEdition -eq 'Core') { 'pwsh' } else { 'powershell.exe' }
    try {
        & $psExe -NoProfile -ExecutionPolicy Bypass -File $fontScript install -Yes
        $exitCode = $LASTEXITCODE
    } catch {
        Write-Line "Warning: font installation failed ($($_.Exception.Message)). oXySol itself was installed successfully." -ErrorStream
        Write-Line 'You can install the fonts later by running fonts.ps1 from a portable release archive.' -ErrorStream
        return
    }
    if ($exitCode -ne 0) {
        Write-Line "Warning: font installation failed (exit code $exitCode). oXySol itself was installed successfully." -ErrorStream
        Write-Line 'You can install the fonts later by running fonts.ps1 from a portable release archive.' -ErrorStream
    }
}

function Install-MissingDependency {
    if (-not $script:HasWinget -and ($script:MissingCurl -or $script:MissingTar -or $script:MissingMsvc -or $script:MissingRust)) {
        Invoke-ListMode
        exit 1
    }

    if ($script:MissingCurl) {
        & winget.exe install --id cURL.cURL -e --source winget
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
    if ($script:MissingTar) {
        & winget.exe install --id GnuWin32.Tar -e --source winget
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
    if ($script:MissingMsvc) {
        $component = Get-VcToolsComponent
        & winget.exe install --id $WingetBuildToolsId -e --source winget --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --add $component --includeRecommended"
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
    if ($script:MissingRust) {
        & winget.exe install --id $WingetRustupId -e --source winget
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }

    $machinePath = [Environment]::GetEnvironmentVariable('PATH', 'Machine')
    $userPath = [Environment]::GetEnvironmentVariable('PATH', 'User')
    $env:PATH = "$userPath;$machinePath"
    Add-CargoToPath

    if ($script:MissingRust -or $script:MissingRustVersion) {
        & rustup.exe toolchain install $script:ExpectedRustVersion
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        & rustup.exe default $script:ExpectedRustVersion
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
    if ($script:MissingTarget -and -not [string]::IsNullOrEmpty($script:Target)) {
        & rustup.exe target add $script:Target
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
}

function Invoke-BuildAndInstall {
    if ($script:NoAudio) {
        Write-Line 'Building and installing oxysol without audio (--no-default-features)...'
    } else {
        Write-Line 'Building and installing oxysol...'
    }

    $workDir = Join-Path ([IO.Path]::GetTempPath()) ("oxysol-install-" + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $workDir | Out-Null
    try {
        $tarball = Join-Path $workDir 'oxysol-source.tar.gz'
        & curl.exe -fsSL -o $tarball $RepoTarballUrl
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        & tar.exe -xzf $tarball -C $workDir
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        $srcDir = Join-Path $workDir 'oXyFlow.Solitaire-release'
        if (-not (Test-Path -LiteralPath $srcDir)) {
            Write-Line "Expected source directory not found: $srcDir" -ErrorStream
            exit 1
        }

        if ($script:NoAudio) {
            & cargo.exe install --path $srcDir --locked --no-default-features
        } else {
            & cargo.exe install --path $srcDir --locked
        }
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
        $binPath = Join-Path (Join-Path $cargoHome 'bin') 'oxysol.exe'
        Write-Line "oxysol installed to $binPath"
        Invoke-OptionalFontInstall -SourceDir $srcDir
    } finally {
        if (Test-Path -LiteralPath $workDir) {
            Remove-Item -LiteralPath $workDir -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

function Invoke-InstallMode {
    if ($script:MissingCount -gt 0) {
        Invoke-ListMode
        if ($script:UnsupportedCrossTarget) {
            exit 1
        }
        if (-not (Test-Interactive)) {
            Write-Line 'Non-interactive session: refusing to install without confirmation.' -ErrorStream
            exit 1
        }
        if (-not (Read-YesNo 'Install the missing dependencies listed above?')) {
            Write-Line 'Cancelled.'
            exit 1
        }

        Install-MissingDependency
        Test-Dependency
        if ($script:MissingCount -gt 0) {
            Write-Line 'Dependencies are still missing after installation:' -ErrorStream
            Write-MissingReport -ErrorStream
            exit 1
        }
    }

    Invoke-BuildAndInstall
}

function Select-InteractiveMode {
    Write-Line 'oXySol dependency check and installer'
    Write-Line '  1) Check dependencies (--check)'
    Write-Line '  2) List missing dependencies and install commands (--list)'
    Write-Line '  3) Install missing dependencies, then build and install (--install)'
    $choice = Read-Host 'Choose [1-3] (default 2)'
    switch ($choice) {
        '1' { $script:Mode = 'check' }
        '' { $script:Mode = 'list' }
        '2' { $script:Mode = 'list' }
        '3' { $script:Mode = 'install' }
        default {
            Write-Line "Invalid choice: $choice" -ErrorStream
            exit 2
        }
    }
}

Read-CommandLine -CliArgs $args

if ($script:Mode -eq '') {
    if (Test-Interactive) {
        Select-InteractiveMode
    } else {
        $script:Mode = 'list'
    }
}

Test-Dependency

switch ($script:Mode) {
    'check' { Invoke-CheckMode }
    'list' { Invoke-ListMode }
    'install' { Invoke-InstallMode }
}
