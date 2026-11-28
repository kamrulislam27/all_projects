@echo off
REM === Create CloudFusion Database ===

set PGDIR=F:\All Projects\CloudFusion\tools\postgresql
set DATADIR=%PGDIR%\data
set DB_NAME=cloudfusion
set DB_USER=cloudfusion
set DB_PASS=password123
set MIGRATIONS_DIR=F:\All Projects\CloudFusion\migrations

echo ================================
echo Create CloudFusion Database
echo ================================
echo.

REM Check if server is running
"%PGDIR%\bin\pg_ctl" status -D "%DATADIR%" >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo WARNING: PostgreSQL server appears to be stopped.
    echo You may need to run start-database.bat first.
    pause
)

echo Creating database user and CloudFusion database...
echo.

"%PGDIR%\bin\psql" -U postgres -c "CREATE USER %DB_USER% WITH PASSWORD '%DB_PASS%' CREATEDB;" 2>nul
if %ERRORLEVEL% == 0 (
    echo ✓ User %DB_USER% created or already exists.
) else (
    echo ⚠ User might already exist. Continuing...
)

"%PGDIR%\bin\psql" -U postgres -c "CREATE DATABASE %DB_NAME% OWNER %DB_USER%;" 2>nul
if %ERRORLEVEL% == 0 (
    echo ✓ Database %DB_NAME% created successfully.
) else (
    echo ⚠ Database might already exist. Continuing...
)

echo.
echo Running database migrations from: %MIGRATIONS_DIR%
for %%f in ("%MIGRATIONS_DIR%\*.sql") do (
    echo Processing: %%f
    "%PGDIR%\bin\psql" -U postgres -d %DB_NAME% -f "%%f" 2>nul
    if %ERRORLEVEL% == 0 (
        echo   ✓ Completed: %%~nxf
    ) else (
        echo   ✗ Error processing: %%~nxf
    )
)

echo.
echo ================================
echo Database setup complete!
echo ================================
echo Connection details:
echo   Host: localhost
echo   Port: 5432
echo   Database: %DB_NAME%
echo   User: %DB_USER%
echo   Password: %DB_PASS%
echo.
echo To connect: psql -U %DB_USER% -d %DB_NAME%
pause
