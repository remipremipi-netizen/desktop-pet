# Go Desktop Cat cua user hien tai - KHONG can quyen admin.
$dest = Join-Path $env:LOCALAPPDATA 'Programs\DesktopCat'

Get-Process desktop-cat -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name DesktopCat -ErrorAction SilentlyContinue
Remove-Item 'HKCU:\Software\DesktopCat' -Recurse -ErrorAction SilentlyContinue
Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'Desktop Cat.lnk') -ErrorAction SilentlyContinue
Remove-Item $dest -Recurse -Force -ErrorAction SilentlyContinue

Write-Host 'Da go Desktop Cat.'
