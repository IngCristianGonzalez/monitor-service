#Requires -Version 5.1
$ErrorActionPreference = "Stop"
$App = "monitor-service"
$Port = if ($env:PORT) { $env:PORT } else { "8787" }
cargo build --release
$Bin = Join-Path (Get-Location) "target\release\$App.exe"
$Dest = Join-Path $env:USERPROFILE "monitor-service"
New-Item -ItemType Directory -Force -Path $Dest | Out-Null
Copy-Item $Bin (Join-Path $Dest "$App.exe") -Force
# Tarea programada para arrancar al login (sin admin extra)
$Action = New-ScheduledTaskAction -Execute (Join-Path $Dest "$App.exe")
$Trigger = New-ScheduledTaskTrigger -AtLogOn
$Settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries
try {
  Register-ScheduledTask -TaskName $App -Action $Action -Trigger $Trigger -Settings $Settings -Force | Out-Null
  Start-ScheduledTask -TaskName $App
  Write-Host "Tarea $App instalada y arrancada."
} catch {
  Write-Host "No se pudo crear la tarea (ejecuta como admin). Arrancando ahora:"
  Start-Process (Join-Path $Dest "$App.exe")
}
Write-Host "Abre http://127.0.0.1:$Port"
Write-Host "Nota: instala ControlMyMonitor.exe (NirSoft) o ddcutil-win en PATH para DDC real."
