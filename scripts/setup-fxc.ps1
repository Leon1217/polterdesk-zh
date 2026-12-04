# GPUI needs the shader compiler from an installed Windows SDK.
$ErrorActionPreference = 'Stop'
$sdkBin = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$fxc = Get-ChildItem -LiteralPath $sdkBin -Directory |
    Sort-Object { try { [version]$_.Name } catch { [version]'0.0' } } -Descending |
    ForEach-Object { Join-Path $_.FullName 'x64\fxc.exe' } |
    Where-Object { Test-Path -LiteralPath $_ } |
    Select-Object -First 1
if (-not $fxc) { throw 'fxc.exe not found. Install the Windows 10/11 SDK.' }
$env:GPUI_FXC_PATH = $fxc
if ($env:GITHUB_ENV) { "GPUI_FXC_PATH=$fxc" | Out-File -FilePath $env:GITHUB_ENV -Encoding utf8 -Append }
Write-Output "Using shader compiler: $fxc"
