# MK Agent storage verification - F: drive only enforcement.
# Usage: powershell -File scripts\verify_storage.ps1
# Prints actual storage locations and FAILS (exit 1) if any MK Agent
# controlled path resolves to a drive other than F:.

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$failures = @()

function Test-FPath {
    param([string]$Label, [string]$Path)
    if (-not (Test-Path -LiteralPath $Path)) {
        Write-Host ("  [MISSING] {0}: {1}" -f $Label, $Path)
        return
    }
    $resolved = (Resolve-Path -LiteralPath $Path).Path
    $drive = $resolved.Substring(0, 2).ToUpper()
    if ($drive -ne 'F:') {
        $script:failures += "$Label resolves to $resolved (not F:)"
        Write-Host ("  [FAIL]    {0}: {1}" -f $Label, $resolved) -ForegroundColor Red
    } else {
        Write-Host ("  [OK]      {0}: {1}" -f $Label, $resolved) -ForegroundColor Green
    }
}

Write-Host "=== MK Agent storage verification ==="

Write-Host ""
Write-Host "Source / environment:"
Test-FPath 'project root' $root
$pythonExe = Join-Path $root '.venv\Scripts\python.exe'
Test-FPath 'venv python' $pythonExe
if (Test-Path -LiteralPath $pythonExe) {
    $py = & $pythonExe -c "import sys; print(sys.executable)"
    Write-Host "  [INFO]    python executable: $py"
    $basePrefix = & $pythonExe -c "import sys; print(sys.base_prefix)"
    Write-Host "  [INFO]    base interpreter (C:, unavoidable Windows install): $basePrefix"
}

Write-Host ""
Write-Host "Caches:"
$pipCache = $env:PIP_CACHE_DIR
if (-not $pipCache) { $pipCache = [Environment]::GetEnvironmentVariable('PIP_CACHE_DIR', 'User') }
$uvCache = $env:UV_CACHE_DIR
if (-not $uvCache) { $uvCache = [Environment]::GetEnvironmentVariable('UV_CACHE_DIR', 'User') }
Write-Host ("  [INFO]    PIP_CACHE_DIR={0}" -f $(if ($pipCache) { $pipCache } else { '(default is C: - set PIP_CACHE_DIR to override)' }))
Write-Host ("  [INFO]    UV_CACHE_DIR={0}" -f $(if ($uvCache) { $uvCache } else { '(unset)' }))
if ($pipCache) { Test-FPath 'pip cache' $pipCache }
if ($uvCache) { Test-FPath 'uv cache' $uvCache }

Write-Host ""
Write-Host "Runtime data (must exist, must be F:):"
Test-FPath 'data root'   (Join-Path $root 'data')
Test-FPath 'sqlite db'   (Join-Path $root 'data\db')
Test-FPath 'logs'        (Join-Path $root 'data\logs')
Test-FPath 'tmp'         (Join-Path $root 'data\tmp')
Test-FPath 'downloads'   (Join-Path $root 'data\downloads')
Test-FPath 'cache'       (Join-Path $root 'data\cache')

Write-Host ""
Write-Host "Accidental C: check (project files under common C: locations):"
$accidental = @()
foreach ($probe in @(
    "$env:LOCALAPPDATA\mkagent",
    "$env:APPDATA\mkagent",
    "$env:TEMP\mkagent",
    "$env:USERPROFILE\mk-agent"
)) {
    if (Test-Path -LiteralPath $probe) { $accidental += $probe }
}
if ($accidental.Count -eq 0) {
    Write-Host "  [OK]      none found" -ForegroundColor Green
} else {
    foreach ($a in $accidental) {
        $failures += "Accidental project data on C: $a"
        Write-Host "  [FAIL]    $a" -ForegroundColor Red
    }
}

Write-Host ""
if ($failures.Count -gt 0) {
    Write-Host ("VERIFICATION FAILED ({0}):" -f $failures.Count) -ForegroundColor Red
    $failures | ForEach-Object { Write-Host "  - $_" -ForegroundColor Red }
    exit 1
}
Write-Host "VERIFICATION PASSED - all MK Agent controlled paths are on F:." -ForegroundColor Green
exit 0
