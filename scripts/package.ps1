param([string]$Version = '')
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path $PSScriptRoot -Parent
if (-not $Version) {
    $Version = (Select-String -LiteralPath (Join-Path $repoRoot 'Cargo.toml') -Pattern '^version = "([^"]+)"' |
        Select-Object -First 1).Matches.Groups[1].Value
}
if ($Version -notmatch '^\d+\.\d+\.\d+([-.][A-Za-z0-9.-]+)?$') { throw 'Invalid version' }
$binary = Join-Path $repoRoot 'target\release\polterdesk.exe'
if (-not (Test-Path -LiteralPath $binary)) { throw 'Run cargo build --release first.' }
$dist = Join-Path $repoRoot 'dist'
New-Item -ItemType Directory -Path $dist -Force | Out-Null
$bundle = Join-Path $dist "polterdesk-$Version-windows-x64"
New-Item -ItemType Directory -Path $bundle -Force | Out-Null
foreach ($file in @($binary, (Join-Path $repoRoot 'LICENSE'), (Join-Path $repoRoot 'NOTICE'),
    (Join-Path $repoRoot 'README.md'), (Join-Path $repoRoot 'README.en.md'))) {
    Copy-Item -LiteralPath $file -Destination $bundle -Force
}
$zip = "$bundle.zip"
Compress-Archive -Path (Join-Path $bundle '*') -DestinationPath $zip -Force
Copy-Item -LiteralPath $binary -Destination (Join-Path $dist 'polterdesk.exe') -Force
$lines = foreach ($file in @($zip, (Join-Path $dist 'polterdesk.exe'))) {
    $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $(Split-Path $file -Leaf)"
}
$lines | Set-Content -LiteralPath (Join-Path $dist 'SHA256SUMS.txt') -Encoding ascii
Write-Output "Package: $zip"
