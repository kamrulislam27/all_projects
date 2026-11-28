@echo off
REM === Start PostgreSQL Database Server ===

set PGDIR=F:\All Projects\CloudFusion\tools\postgresql
set DATADIR=%PGDIR%\data

if not exist "%DATADIR%" (
    echo ERROR: PostgreSQL data directory not found at %DATADIR%
    echo Please run init-postgresql.bat first.
    pause
    exit /b 1
)

echo Starting PostgreSQL database server...
echo.
echo Database cluster location: %DATADIR%
echo Log file will be created at: %DATADIR%\server.log

start "" "%PGDIR%\bin\pg_ctl" start -D "%DATADIR%" -l "%DATADIR%\server.log" -w

if %ERRORLEVEL% == 0 (
    echo.
    echo ========================================
    echo PostgreSQL server started successfully!
    echo ========================================
    echo.
    echo To connect: psql -U postgres
    echo To stop the server: stop-database.bat
) else (
    echo ERROR: Failed to start PostgreSQL server.
    echo Check %DATADIR%\server.log for details.
)

pause
