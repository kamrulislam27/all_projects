@echo off
REM === PostgreSQL Initialization Script ===
REM Run this after installing PostgreSQL to initialize the database cluster

set PGDIR=F:\All Projects\CloudFusion\tools\postgresql

echo ================================
echo Initialize PostgreSQL Database
echo ================================
echo.

if not exist "%PGDIR%\bin\initdb" (
    echo ERROR: initdb not found at %PGDIR%\bin\
    echo Please ensure PostgreSQL is installed correctly.
    pause
    exit /b 1
)

echo Creating database cluster in: %PGDIR%\data
"%PGDIR%\bin\initdb" -D "%PGDIR%\data" -U postgres

if %ERRORLEVEL% == 0 (
    echo.
    echo ========================================
    echo PostgreSQL cluster created successfully!
    echo ========================================
    echo.
    echo To start the database server, run:
    echo   start-database.bat
    echo.
    echo To create CloudFusion database, run:
    echo   create-cloudfusion-db.bat
    echo.
) else (
    echo ERROR: Failed to initialize PostgreSQL cluster.
    pause
    exit /b 1
)

pause
