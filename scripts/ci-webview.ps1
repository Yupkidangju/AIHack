# Only provision a disposable hosted runner, never a developer workstation.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or
    $env:RUNNER_OS -ne 'Windows' -or $env:RUNNER_ARCH -ne 'X64') {
    throw 'This step requires a GitHub-hosted Windows x64 runner'
}
function Get-WebViewRuntime {
    $client = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    foreach ($key in "HKLM:\SOFTWARE\WOW6432Node\$client", "HKCU:\Software\$client") {
        if (!(Test-Path -LiteralPath $key)) { continue }
        $pv = (Get-ItemProperty -LiteralPath $key).pv
        if (!$pv -or $pv -eq '0.0.0.0') { continue }
        foreach ($base in [Environment]::GetFolderPath('ProgramFilesX86'),$env:LOCALAPPDATA,$env:ProgramFiles) {
            $exe = Join-Path $base "Microsoft\EdgeWebView\Application\$pv\msedgewebview2.exe"
            if (Test-Path -LiteralPath $exe -PathType Leaf) {
                $sig = Get-AuthenticodeSignature -LiteralPath $exe
                if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch '^CN=Microsoft Corporation,') {
                    throw 'WebView2 runtime signature invalid'
                }
                return $pv
            }
        }
    }
}

$runtime = Get-WebViewRuntime
if (!$runtime) {
    Write-Output 'No usable Evergreen registration. Installing Microsoft WebView2 x64.'
    # The pinned package checks the same x64 installer SHA-256 as the offline lab.
    choco install webview2-runtime --version=159.0.4402.55 --yes --no-progress
    if ($LASTEXITCODE -notin 0,3010) { throw "WebView2 package failed: $LASTEXITCODE" }
    $runtime = Get-WebViewRuntime
    if (!$runtime) { throw 'WebView2 still unavailable' }
}
Write-Output "Microsoft WebView2 $runtime, session $((Get-Process -Id $PID).SessionId)"
