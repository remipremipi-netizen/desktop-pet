# Cai Desktop Pet cho user hien tai - KHONG can quyen admin.
# Chep exe vao %LOCALAPPDATA%\Programs\DesktopPet va tao shortcut trong Start Menu cua user.
$ErrorActionPreference = 'Stop'

$src  = Join-Path $PSScriptRoot 'desktop-pet.exe'
$dest = Join-Path $env:LOCALAPPDATA 'Programs\DesktopPet'
$exe  = Join-Path $dest 'desktop-pet.exe'

Get-Process desktop-pet -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

New-Item -ItemType Directory -Force -Path $dest | Out-Null
Copy-Item $src $exe -Force

$programs = [Environment]::GetFolderPath('Programs')
$ws  = New-Object -ComObject WScript.Shell
$lnk = $ws.CreateShortcut((Join-Path $programs 'Desktop Pet.lnk'))
$lnk.TargetPath = $exe
$lnk.WorkingDirectory = $dest
$lnk.Description = 'Desktop Pet'
$lnk.Save()

# Neu truoc do da bat "Khoi dong cung Windows" thi tro sang ban vua cai.
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if (Get-ItemProperty $run -Name DesktopPet -ErrorAction SilentlyContinue) {
    Set-ItemProperty $run -Name DesktopPet -Value "`"$exe`""
}

Start-Process $exe
Write-Host "Da cai Desktop Pet vao: $dest"
Write-Host "Mo lai tu Start Menu > Desktop Pet. Bat tu khoi dong: chuot phai icon o khay he thong."
