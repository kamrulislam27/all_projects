# MK Agent start - Phase 6 will extend with health checks and Task Scheduler integration.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root
$env:PIP_CACHE_DIR = Join-Path $root '.cache\pip'
$env:UV_CACHE_DIR = Join-Path $root '.cache\uv'
$env:TMP = Join-Path $root 'data\tmp'
$env:TEMP = Join-Path $root 'data\tmp'
$python = Join-Path $root '.venv\Scripts\python.exe'
if (-not (Test-Path -LiteralPath $python)) { Write-Error "venv missing: $python"; exit 1 }
if (-not (Test-Path -LiteralPath 'F:\')) { Write-Error 'F: drive unavailable'; exit 1 }
& $python -m mkagent
exit $LASTEXITCODE
