param(
  [string]$Version = '0.2.2',
  [string]$InstallDir = "$env:LOCALAPPDATA\Programs\zcode-acp-native",
  [switch]$Uninstall
)

$ErrorActionPreference = 'Stop'

if ($Uninstall) {
  if (Test-Path $InstallDir) {
    Remove-Item -Recurse -Force $InstallDir
    Write-Host "Removed $InstallDir"
  } else {
    Write-Host "Not installed at $InstallDir"
  }
  $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
  if ($userPath) {
    $entries = $userPath -split ';' | Where-Object { $_ -and $_ -ne $InstallDir }
    [Environment]::SetEnvironmentVariable('Path', ($entries -join ';'), 'User')
  }
  Write-Host 'Data under %USERPROFILE%\.zcode is left untouched.'
  exit 0
}

$arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'aarch64' } else { 'x86_64' }
$asset = "zcode-acp-native-$arch-windows.zip"
$base = 'https://github.com/desktop-tools-which-may-be-useful/zcode-acp-native/releases/download/v' + $Version
$zip = Join-Path $env:TEMP $asset
$sums = Join-Path $env:TEMP 'zcode-acp-native-SHA256SUMS'

Invoke-WebRequest -Uri "$base/$asset" -OutFile $zip
Invoke-WebRequest -Uri "$base/SHA256SUMS" -OutFile $sums

$expected = (Get-Content $sums | Where-Object { $_ -match " $asset$" } | Select-Object -First 1) -split '\s+' | Select-Object -First 1
if (-not $expected) { throw "missing sha256 for $asset" }
$actual = (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLowerInvariant()
if ($actual -ne $expected.ToLowerInvariant()) { throw "sha256 mismatch: expected $expected, got $actual" }

New-Item -ItemType Directory -Force $InstallDir | Out-Null
Expand-Archive -Force -Path $zip -DestinationPath $InstallDir
if (Test-Path (Join-Path $InstallDir 'martty.exe')) {
  Copy-Item -Force (Join-Path $PSScriptRoot 'zcode-acp-tui.ps1') (Join-Path $InstallDir 'zcode-acp-tui.ps1')
}

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if ($userPath -notlike "*$InstallDir*") {
  [Environment]::SetEnvironmentVariable('Path', "$userPath;$InstallDir", 'User')
}

Write-Host "Installed to $InstallDir"
Write-Host "Open a new shell, then run: zcode-acp-native --version"
