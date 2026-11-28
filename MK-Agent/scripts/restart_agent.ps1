# MK Agent restart
$ErrorActionPreference = 'Stop'
& (Join-Path $PSScriptRoot 'stop_agent.ps1')
Start-Sleep -Seconds 1
& (Join-Path $PSScriptRoot 'start_agent.ps1')
exit $LASTEXITCODE
