@echo off
REM === CloudFusion Complete Setup Guide ===
REM Run this file after executing 01-setup.ps1

echo ========================================
echo CloudFusion - Installation Instructions
echo ========================================
echo.
echo This guide will help you complete the setup of all development tools.
echo All tools will be installed in: F:\All Projects\CloudFusion\tools
echo.

set BASE_DIR=F:\All Projects\CloudFusion\tools
set RUST_DIR=%BASE_DIR%\rust
set PGDIR=%BASE_DIR%\postgresql
set RCURL=https://downloads.rclone.org/rclone-current-windows-amd64.zip
set PGURL=https://www.postgresql.org/download/windows/

echo [STEP 1/3] Rust Installation (Required)
echo ----------------------------------------
if exist "%RUST_DIR%" (
    echo ✓ Rust directory already exists: %RUST_DIR%
    echo   Checking if Rust is installed...
    if exist "%RUST_DIR%\bin\rustc.exe" (
        for /f "tokens=*" %%i in ('"%RUST_DIR%\bin\rustc.exe" --version') do echo   ✓ Version found: %%i
    ) else (
        echo ✗ Rust not installed. Running installer...
        echo.
        cd %BASE_DIR%\tools
        powershell -ExecutionPolicy Bypass -File rustup-init.ps1 --default-toolchain stable --profile minimal --prefix "%RUST_DIR%"
        
        if %ERRORLEVEL% == 0 (
            echo ✓ Rust installation complete!
        ) else (
            echo ✗ Installation failed. Please try manually:
            echo   Download from: https://rustup.rs
            echo   Choose custom install location: %RUST_DIR%
        )
    )
) else (
    echo Creating Rust directory...
    mkdir "%RUST_DIR%"
    echo ✓ Created: %RUST_DIR%
    echo.
    echo Please run the Rust installer and specify this location:
    echo   %RUST_DIR%
    pause
)

echo.
echo [STEP 2/3] PostgreSQL Installation (Required)
echo ----------------------------------------
if exist "%PGDIR%\bin\psql.exe" (
    echo ✓ PostgreSQL already installed at: %PGDIR%
    if exist "%PGDIR%\data" (
        echo   Database cluster initialized.
        pg_ctl status -D "%PGDIR%\data" 2>nul
    ) else (
        echo ⚠ PostgreSQL installed but database not initialized yet.
        echo   Run: init-postgresql.bat
    )
) else (
    echo ✗ PostgreSQL NOT installed in this location.
    echo.
    echo Download the Windows installer from:
    echo   %PGURL%
    echo.
    echo During installation, choose:
    echo   - Custom Installation
    echo   - Install to: %PGDIR%
    echo   - Components: Server + Development Libraries
    pause
    
    REM After you install PostgreSQL manually, this script will run again
    goto :end
)

echo.
echo [STEP 3/3] Rclone Installation (Optional but Recommended)
echo ----------------------------------------
if exist "%BASE_DIR%\rclone" (
    echo ✓ Rclone already downloaded.
    if exist "%BASE_DIR%\rclone\rclone-current-windows-amd64\rclone.exe" (
        for /f "tokens=*" %%i in ('"%BASE_DIR%\rclone\rclone-current-windows-amd64\rclone.exe" --version') do echo   Version: %%i
        echo ✓ Rclone is ready!
    ) else (
        echo ⚠ Rclone downloaded but not extracted. Extracting now...
        powershell -Command "& Add-Type -AssemblyName System.IO.Compression.FileSystem; [System.IO.Compression.ZipFile]::ExtractToDirectory('%BASE_DIR%\tools\rclone.zip', '%BASE_DIR%\rclone')"
    )
) else (
    echo Rclone already downloaded in tools folder.
    echo Extracting now...
    
    if exist "%BASE_DIR%\tools\rclone.zip" (
        mkdir "%BASE_DIR%\rclone"
        powershell -Command "& Add-Type -AssemblyName System.IO.Compression.FileSystem; [System.IO.Compression.ZipFile]::ExtractToDirectory('%BASE_DIR%\tools\rclone.zip', '%BASE_DIR%\rclone')"
        echo ✓ Rclone extracted to: %BASE_DIR%\rclone
    ) else (
        echo ✗ Rclone download not found. Download manually from:
        echo   https://downloads.rclone.org/rclone-current-windows-amd64.zip
        echo   Extract to: %BASE_DIR%\rclone
    )
)

echo.
echo ========================================
echo Installation Complete!
echo ========================================
echo.
echo Next Steps:
echo 1. Run the verification script:
echo      F:\Software_Install\verify-environment.bat
echo.
echo 2. Initialize PostgreSQL database (if not done):
echo      F:\Software_Install\init-postgresql.bat
echo.
echo 3. Start the database server:
echo      F:\Software_Install\start-database.bat
echo.
echo 4. Create CloudFusion database and apply migrations:
echo      F:\Software_Install\create-cloudfusion-db.bat
echo.

:end
pause
