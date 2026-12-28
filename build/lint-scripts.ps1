# Lint the PowerShell build scripts with PSScriptAnalyzer, installing it for
# the current user when it is missing. Every script is linted before the exit
# code is decided, so one clean file never hides findings in the next.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

if (-not (Get-Module -ListAvailable -Name PSScriptAnalyzer)) {
    Install-Module -Name PSScriptAnalyzer -Force -Scope CurrentUser
}
$findings = @(foreach ($script in @('build/install.ps1', 'build/build-dev.ps1', 'build/test-build-dev.ps1', 'build/lint-scripts.ps1', 'packaging/fonts/fonts.ps1')) {
    Invoke-ScriptAnalyzer -Path $script
})
if ($findings.Count -gt 0) {
    $findings | Format-Table -AutoSize | Out-String -Width 200 | Write-Output
    exit 1
}
