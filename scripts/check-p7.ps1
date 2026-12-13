# 루트와 Desktop 제품의 실제 빌드 그래프를 대조한다.
$ErrorActionPreference = 'Stop'
$root = Join-Path $PSScriptRoot '..'
$desktop = Join-Path $root 'apps/aihack-desktop/src-tauri/Cargo.toml'
function Get-ProductTree([string]$Manifest, [string]$Package) {
    $lines = cargo tree --manifest-path $Manifest --locked -p $Package -e normal,build,features --prefix none
    if ($LASTEXITCODE -ne 0) { throw "cargo tree failed for $Package" }
    if ($lines -match '^aihack-.* feature "testing"') { throw "testing in $Package" }
    if ($Package -ne 'aihack-desktop' -and ($lines -match '^(tauri|wry|tao)(-| |$)')) {
        throw "Desktop dependency in $Package"
    }
    return $lines
}

$manifest = Join-Path $root 'Cargo.toml'
$graphs = @{}
foreach ($package in 'aihack-tui','aihack-headless') {
    $graphs[$package] = Get-ProductTree $manifest $package
}
$graphs['aihack-desktop'] = Get-ProductTree $desktop 'aihack-desktop'
foreach ($name in 'aihack-core','aihack-content','aihack-ai-contract','aihack-runtime') {
    $versions = foreach ($package in $graphs.Keys) {
        $rows = @($graphs[$package] -match "^$name v" | ForEach-Object { $_ -replace ' \(\*\)$','' } | Sort-Object -Unique)
        if ($rows.Count -ne 1) { throw "$name missing or duplicated in $package" }
        $rows[0]
    }
    if (@($versions | Sort-Object -Unique).Count -ne 1) { throw "$name path or version mismatch" }
    Write-Output $versions[0]
}
Write-Output 'Classic, Headless and Desktop graphs OK'
