$ErrorActionPreference = 'Continue'

$repoRoot = Split-Path -Parent $PSScriptRoot
$missing = @()
if ($null -eq (Get-Command cargo -ErrorAction SilentlyContinue)) { $missing += 'cargo' }
if ($null -eq (Get-Command git -ErrorAction SilentlyContinue)) { $missing += 'git' }
if ($missing.Count -gt 0) {
    [Console]::Error.WriteLine("Missing program(s): $($missing -join ', ')")
    [Console]::Error.WriteLine('Run build/install.ps1 --list for the install commands.')
    exit 1
}

$exitCode = 0
$oldBuildTarget = [Environment]::GetEnvironmentVariable('CARGO_BUILD_TARGET')
Push-Location -LiteralPath $repoRoot
try {
    & cargo build -q -p oxysol-mcp --target-dir target/mcp-server
    if ($LASTEXITCODE -ne 0) {
        $exitCode = $LASTEXITCODE
        [Console]::Error.WriteLine('The MCP server build failed. Run build/install.ps1 --list for the install commands.')
    } else {
        [Environment]::SetEnvironmentVariable('CARGO_BUILD_TARGET', $null)
        & cargo build -q --no-default-features --features dev-bridge --target-dir target/mcp
        if ($LASTEXITCODE -ne 0) {
            $exitCode = $LASTEXITCODE
            [Console]::Error.WriteLine('The game build failed. Run build/install.ps1 --list for the install commands.')
        }
    }
} finally {
    Pop-Location
    [Environment]::SetEnvironmentVariable('CARGO_BUILD_TARGET', $oldBuildTarget)
}
if ($exitCode -ne 0) { exit $exitCode }
