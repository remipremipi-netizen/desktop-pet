# Go Stick Duel cua user hien tai - KHONG can quyen admin.
$dest = Join-Path $env:LOCALAPPDATA 'Programs\StickDuel'

Get-Process stick-duel -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name StickDuel -ErrorAction SilentlyContinue
Remove-Item 'HKCU:\Software\StickDuel' -Recurse -ErrorAction SilentlyContinue
Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'Stick Duel.lnk') -ErrorAction SilentlyContinue
Remove-Item $dest -Recurse -Force -ErrorAction SilentlyContinue

Write-Host 'Da go Stick Duel.'
