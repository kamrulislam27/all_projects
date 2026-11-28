@echo off
REM === Stop PostgreSQL Database Server ===

set PGDIR=F:\Software_Install\postgresql
set DATADIR=%PGDIR%\data

if not exist "%DATADIR%" (
    echo ERROR: PostgreSQL data directory not found at %DATADIR%
    pause
    exit /b 1
)

echo Stopping PostgreSQL database server...
"%PGDIR%\bin\pg_ctl" stop -D "%DATADIR%" -m fast

if %ERRORLEVEL% == 0 (
    echo.
    echo ========================================
    echo PostgreSQL server stopped successfully!
    echo ========================================
) else (
    echo WARNING: Server may not be running or encountered an issue.
    echo This is OK if the server was already stopped.
)

pause
