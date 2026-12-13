# Read-only check for an isolated x64 test machine. No SDK, Git, Node or Python.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Directory,
    [Parameter(Mandatory)][string]$Identity,
    [Parameter(Mandatory)][string]$CandidateDate,
    [Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$ManifestHash,
    [switch]$Preview
)
$ErrorActionPreference = 'Stop'
if (-not [Environment]::Is64BitProcess) { throw 'Use 64-bit PowerShell' }
$pattern = if ($Preview) { '^WORKTREE-[a-f0-9]{64}$' } else { '^[a-f0-9]{40}$' }
if ($Identity -cnotmatch $pattern) { throw 'Expected independent candidate identity' }
$date = [datetime]::ParseExact($CandidateDate, 'yyyy-MM-dd', [Globalization.CultureInfo]::InvariantCulture)
$root = (Resolve-Path -LiteralPath $Directory).ProviderPath
$manifest = Join-Path $root SHA256SUMS
if ((Get-FileHash -LiteralPath $manifest).Hash -ne $ManifestHash) { throw 'Untrusted SHA256SUMS' }
$prefix = 'aihack-0.4.0'
if ($Preview) { $prefix += '-preview' }
$lines = @(Get-Content -LiteralPath $manifest -Encoding UTF8)
if ($lines.Count -ne 3) { throw 'Expected three ZIP records' }
Add-Type -AssemblyName System.IO.Compression.FileSystem
$files = [ordered]@{}
foreach ($suffix in 'classic-windows-x64','desktop-windows-x64','source') {
    $name = "$prefix-$suffix.zip"
    $path = Join-Path $root $name
    $actual = (Get-FileHash -LiteralPath $path).Hash.ToLowerInvariant()
    if ($lines -cnotcontains "$actual  $name") { throw "Hash mismatch for $name" }
    $files[$name] = $actual
    $zip = [IO.Compression.ZipFile]::OpenRead($path)
    try {
        $entries = @($zip.Entries | Where-Object { $_.FullName -ceq 'RELEASE-METADATA' })
        if ($entries.Count -ne 1 -or $entries[0].Length -gt 4096) { throw "Invalid metadata in $name" }
        $reader = [IO.StreamReader]::new($entries[0].Open())
        try { $records = $reader.ReadToEnd().TrimEnd() -split '\r?\n' }
        finally { $reader.Dispose() }
        foreach ($pair in 'product=AIHack','version=0.4.0',"commit=$Identity","candidate_date=$CandidateDate") {
            $key = $pair.Split('=')[0]
            $matchesForKey = @($records | Where-Object { $_.StartsWith("$key=") })
            if ($matchesForKey.Count -ne 1 -or $matchesForKey[0] -cne $pair) { throw "$name $key mismatch" }
        }
    } finally { $zip.Dispose() }
}
$client = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
function Get-RegisteredWebViewVersion([string]$Path) {
    if (Test-Path -LiteralPath $Path) {
        return [string](Get-ItemProperty -LiteralPath $Path).pv
    }
    return $null
}
[ordered]@{
    utc = [datetime]::UtcNow.ToString('o')
    os = [Environment]::OSVersion.VersionString
    architecture = $env:PROCESSOR_ARCHITECTURE
    preview = [bool]$Preview
    commit = $Identity
    candidate_date = $date.ToString('yyyy-MM-dd')
    manifest = $ManifestHash
    archives = $files
    machineWebView = Get-RegisteredWebViewVersion "HKLM:\SOFTWARE\WOW6432Node\$client"
    userWebView = Get-RegisteredWebViewVersion "HKCU:\Software\$client"
    browserOverride = [bool]$env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER
    executableTests = 'NOT RUN by this script'
} | ConvertTo-Json -Depth 3
