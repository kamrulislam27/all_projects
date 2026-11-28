# MK Agent stop - Phase 6 will add graceful shutdown signalling.
$ErrorActionPreference = 'Stop'
$procs = Get-CimInstance Win32_Process -Filter "Name = 'python.exe'" | Where-Object {
    $_.CommandLine -match 'mkagent'
}
if ($procs) {
    $procs | ForEach-Object { Stop-Process -Id $_.ProcessId -Force; Write-Host "Stopped PID $($_.ProcessId)" }
} else {
    Write-Host 'No running MK Agent process found.'
}
exit 0
