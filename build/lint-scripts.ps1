# Lint every PowerShell script under build/ and packaging/ with a pinned
# PSScriptAnalyzer version, installing it for the current user when missing.
# Every script is linted before the exit code is decided, so one clean file
# never hides findings in the next.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

$pssaVersion = '1.25.0'
$installed = Get-Module -ListAvailable -Name PSScriptAnalyzer |
    Where-Object { $_.Version -eq [version]$pssaVersion }
if (-not $installed) {
    Install-Module -Name PSScriptAnalyzer -RequiredVersion $pssaVersion -Force -Scope CurrentUser
}
Import-Module -Name PSScriptAnalyzer -RequiredVersion $pssaVersion -Force

$scripts = @(
    Get-ChildItem -Path 'build', 'packaging' -Recurse -File -Filter '*.ps1' |
        Sort-Object -Property FullName
)
if ($scripts.Count -eq 0) {
    throw 'No PowerShell scripts found under build/ or packaging/.'
}
$findings = @(foreach ($script in $scripts) {
    Invoke-ScriptAnalyzer -Path $script.FullName
})
if ($findings.Count -gt 0) {
    $findings | Format-Table -AutoSize | Out-String -Width 200 | Write-Output
    exit 1
}
