# Installs Zikr Counter for the current Windows user.
#   .\install.ps1              copies the app and adds a Start menu shortcut
#   .\install.ps1 -AutoStart   also opens the counter when you sign in to Windows

param([switch]$AutoStart)

$ErrorActionPreference = 'Stop'
$exe = Join-Path $PSScriptRoot 'zikr-counter.exe'
if (-not (Test-Path $exe)) { throw "zikr-counter.exe not found next to install.ps1" }

$installDir = Join-Path $env:LOCALAPPDATA 'ZikrCounter'
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Copy-Item $exe (Join-Path $installDir 'zikr-counter.exe') -Force

$shell = New-Object -ComObject WScript.Shell
function New-Shortcut([string]$folder) {
    $link = $shell.CreateShortcut((Join-Path $folder 'Zikr Counter.lnk'))
    $link.TargetPath = Join-Path $installDir 'zikr-counter.exe'
    $link.WorkingDirectory = $installDir
    $link.Description = 'Zikr Counter'
    $link.Save()
}

New-Shortcut ([Environment]::GetFolderPath('Programs'))
if ($AutoStart) {
    New-Shortcut ([Environment]::GetFolderPath('Startup'))
}

Write-Host "Installed to $installDir"
Write-Host "Your counts are kept in $env:APPDATA\ZikrCounter\data.json (uninstalling does not delete them)."
