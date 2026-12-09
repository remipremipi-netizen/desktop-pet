# Go Desktop Pet cua user hien tai - KHONG can quyen admin.
$dest = Join-Path $env:LOCALAPPDATA 'Programs\DesktopPet'

Get-Process desktop-pet -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name DesktopPet -ErrorAction SilentlyContinue
Remove-Item 'HKCU:\Software\DesktopPet' -Recurse -ErrorAction SilentlyContinue
Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'Desktop Pet.lnk') -ErrorAction SilentlyContinue
Remove-Item $dest -Recurse -Force -ErrorAction SilentlyContinue

Write-Host 'Da go Desktop Pet.'
