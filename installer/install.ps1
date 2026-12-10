# Cai Desktop Cat cho user hien tai - KHONG can quyen admin.
# Chep exe vao %LOCALAPPDATA%\Programs\DesktopCat va tao shortcut trong Start Menu cua user.
$ErrorActionPreference = 'Stop'

$src  = Join-Path $PSScriptRoot 'desktop-cat.exe'
$dest = Join-Path $env:LOCALAPPDATA 'Programs\DesktopCat'
$exe  = Join-Path $dest 'desktop-cat.exe'

Get-Process desktop-cat -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

New-Item -ItemType Directory -Force -Path $dest | Out-Null
Copy-Item $src $exe -Force
# File tai tu internet bi Windows danh dau -> go dau de khong bi hoi/chan khi mo.
Unblock-File $exe -ErrorAction SilentlyContinue

$programs = [Environment]::GetFolderPath('Programs')
$ws  = New-Object -ComObject WScript.Shell
$lnk = $ws.CreateShortcut((Join-Path $programs 'Desktop Cat.lnk'))
$lnk.TargetPath = $exe
$lnk.WorkingDirectory = $dest
$lnk.Description = 'Desktop Cat'
$lnk.Save()

# Neu truoc do da bat "Khoi dong cung Windows" thi tro sang ban vua cai.
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if (Get-ItemProperty $run -Name DesktopCat -ErrorAction SilentlyContinue) {
    Set-ItemProperty $run -Name DesktopCat -Value "`"$exe`""
}

try {
    Start-Process $exe -ErrorAction Stop
} catch {
    Write-Host 'Khong mo duoc app tu dong (Windows SmartScreen / Smart App Control co the da chan).'
    Write-Host 'App da duoc cai. Hay mo tu Start Menu > Desktop Cat; neu SmartScreen hien thi bam More info > Run anyway.'
}
Write-Host "Da cai Desktop Cat vao: $dest"
Write-Host "Mo lai tu Start Menu > Desktop Cat. Bat tu khoi dong: chuot phai icon o khay he thong."
