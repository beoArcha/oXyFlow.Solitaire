# Run build-dev.ps1 with a stand-in cargo that records its calls, then check
# that a missing cargo is named in the error.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

$tempRoot = [System.IO.Path]::GetTempPath()
$fakeDir = Join-Path $tempRoot ('fake-cargo-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $fakeDir | Out-Null
$savedPath = $env:PATH
try {
    $record = Join-Path $fakeDir 'calls.txt'
    $env:CARGO_RECORD_FILE = $record
    Set-Content -LiteralPath (Join-Path $fakeDir 'cargo.cmd') -Value @('@echo off', 'echo %* >> "%CARGO_RECORD_FILE%"')
    $env:PATH = "$fakeDir;$savedPath"
    powershell -NoProfile -ExecutionPolicy Bypass -File build/build-dev.ps1
    if ($LASTEXITCODE -ne 0) { throw "build-dev.ps1 exited with $LASTEXITCODE" }
    $calls = @(Get-Content -LiteralPath $record | ForEach-Object { $_.Trim() })
    if ($calls -notcontains 'build -p oxysol-mcp --target-dir target/mcp-server') { throw 'Missing MCP server build call' }
    if ($calls -notcontains 'build --no-default-features --features dev-bridge --target-dir target/mcp') { throw 'Missing game build call' }
    if ($calls.Count -ne 2) { throw "Expected 2 cargo calls, got $($calls.Count)" }

    $emptyDir = Join-Path $fakeDir 'empty'
    New-Item -ItemType Directory -Path $emptyDir | Out-Null
    $env:PATH = "$emptyDir;$env:SystemRoot\System32"
    $errFile = Join-Path $fakeDir 'missing.txt'
    $proc = Start-Process -FilePath "$PSHOME\powershell.exe" -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', 'build/build-dev.ps1' -RedirectStandardError $errFile -NoNewWindow -Wait -PassThru
    if ($proc.ExitCode -eq 0) { throw 'build-dev.ps1 succeeded without cargo' }
    $output = Get-Content -Raw -LiteralPath $errFile
    if ($output -notmatch 'cargo') { throw 'build-dev.ps1 did not name cargo' }
}
finally {
    $env:PATH = $savedPath
    Remove-Item -Recurse -Force -LiteralPath $fakeDir -ErrorAction SilentlyContinue
}
