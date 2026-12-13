# Windows용. Classic, Headless, Desktop의 release 빌드를 먼저 준비한다.
param(
    [string]$EngineTarget = 'target/v04-p1',
    [string]$DesktopTarget = 'target/v04-desktop'
)
$ErrorActionPreference = 'Stop'
function Get-RuntimeGraph([string]$Manifest) {
    $rows = cargo tree --manifest-path $Manifest -p aihack-runtime --locked -e normal,build --prefix none --format '{p}|{f}'
    if ($LASTEXITCODE) { throw "cargo tree failed for $Manifest" }
    $rows | ForEach-Object { $_ -replace ' \(\*\)$','' } | Sort-Object -Unique
}
Push-Location (Join-Path $PSScriptRoot '..')
$vars = @('CARGO_TARGET_DIR','AIHACK_P9_CAPTURE','AIHACK_P9_BIN','AIHACK_TEST_BATCH','AIHACK_PROFILE')
$old = @{}
foreach ($key in $vars) { $old[$key] = [Environment]::GetEnvironmentVariable($key) }
try {
    if ($env:OS -ne 'Windows_NT') { throw 'Windows ConPTY and WebView2 required' }
    $env:AIHACK_P9_BIN = (Resolve-Path $EngineTarget).Path
    $desktop = (Resolve-Path $DesktopTarget).Path
    $env:CARGO_TARGET_DIR = $env:AIHACK_P9_BIN
    $env:AIHACK_PROFILE = 'release'
    $env:AIHACK_TEST_BATCH = 'exchange-' + [guid]::NewGuid().ToString('N')
    $dir = (New-Item -ItemType Directory -Path "target/v04/P9/$env:AIHACK_TEST_BATCH").FullName
    $env:AIHACK_P9_CAPTURE = $dir
    Write-Output $dir
    & ./scripts/check-p7.ps1
    $a = Get-RuntimeGraph 'Cargo.toml'
    $b = Get-RuntimeGraph 'apps/aihack-desktop/src-tauri/Cargo.toml'
    $a | Set-Content "$dir/root-tree.txt"
    $b | Set-Content "$dir/desktop-tree.txt"
    $versions = Compare-Object ($a -replace '\|.*','') ($b -replace '\|.*','')
    $rules = '^((aihack-|rand|sha2 |getrandom )[^|]*)\|'
    if ($versions -or (Compare-Object ($a -match $rules) ($b -match $rules))) { throw 'Runtime dependency mismatch' }
    Get-FileHash Cargo.lock,apps/aihack-desktop/src-tauri/Cargo.lock,apps/aihack-desktop/package-lock.json,"$EngineTarget/release/aihack.exe","$EngineTarget/release/aihack-headless.exe","$DesktopTarget/release/aihack-desktop.exe" | Export-Csv -NoTypeInformation "$dir/inputs.csv"
    $testConfig = @("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
    cargo build --locked -p aihack-tui --example p9_classic --profile test @testConfig
    if ($LASTEXITCODE) { throw 'ConPTY driver failed' }
    cargo test --locked -p aihack --test v04_p9 @testConfig -- --nocapture
    if ($LASTEXITCODE) { throw 'Control failed' }
    $env:CARGO_TARGET_DIR = $desktop
    node apps/aihack-desktop/tests/exchange.mjs
    if ($LASTEXITCODE) { throw 'Exchange failed' }
} finally {
    foreach ($key in $vars) { [Environment]::SetEnvironmentVariable($key,$old[$key]) }
    Pop-Location
}
