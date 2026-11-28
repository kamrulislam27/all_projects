@echo off
REM === CloudFusion Tools - Complete Installation Wizard ===
REM This wizard guides you through installing all required tools

cls
echo ========================================
echo  CloudFusion Development Setup Wizard
echo ========================================
echo.
echo Target installation directory: F:\All Projects\CloudFusion\tools
echo.
echo This wizard will help you install:
echo   - Rust/Cargo compiler
echo   - PostgreSQL database server
echo   - Rclone cloud storage utility
echo.
pause

cd /d F:\All Projects\CloudFusion\tools

REM Check if already initialized
if exist rust\bin\rustc.exe (
    echo ✓ Rust directory found, checking installation...
    rustc --version 2>nul
    if %ERRORLEVEL% == 0 (
        echo   Status: Installed and ready!
    ) else (
        echo   Status: Directory exists but Rust not installed yet.
    )
) else (
    echo ✗ Rust directory not found or empty.
)

echo.
if exist postgresql\bin\psql.exe (
    echo ✓ PostgreSQL directory found, checking initialization...
    if exist postgresql\data (
        echo   Status: Database cluster initialized!
    ) else (
        echo   Status: Installed but database not initialized yet.
    )
) else (
    echo ✗ PostgreSQL not installed in this location.
)

echo.
if exist rclone\rclone-current-windows-amd64\rclone.exe (
    echo ✓ Rclone is ready!
    rclone --version 2>nul
) else (
    echo ⚠ Rclone needs to be configured.
)

echo.
echo ========================================
echo Next Steps:
echo ========================================
echo.
echo 1. Install Rust if not already done:
echo      Download from https://rustup.rs
echo      Choose custom install location: F:\All Projects\CloudFusion\tools\rust
echo.
echo 2. Install PostgreSQL if not already done:
echo      Download from https://www.postgresql.org/download/windows/
echo      Choose custom install location: F:\All Projects\CloudFusion\tools\postgresql
echo.
echo 3. Once both are installed, run:
echo      start-database.bat
echo      create-cloudfusion-db.bat
echo.
echo 4. Verify everything works:
echo      verify-environment.bat
echo.

pause
goto :end

:end
exit /b 0
