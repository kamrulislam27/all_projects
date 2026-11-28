@echo off
REM === CloudFusion Development Environment Setup Script ===
REM This script sets up all tools in F:\All Projects\CloudFusion\tools

echo ========================================
echo CloudFusion Setup - Installing Tools
echo ========================================
echo.

SET BASE_DIR=F:\All Projects\CloudFusion\tools
SET RUST_DIR=%BASE_DIR%\rust
SET RCLONE_DIR=%BASE_DIR%\rclone
SET PGDIR=%BASE_DIR%\postgresql

echo [1/4] Setting up directory structure...
if not exist %RUST_DIR% mkdir %RUST_DIR%
if not exist %RCLONE_DIR% mkdir %RCLONE_DIR%
if not exist %PGDIR% mkdir %PGDIR%
if not exist %TOOLS_DIR% mkdir %TOOLS_DIR%
echo Directory structure created.
echo.

echo [2/4] Downloading Rclone installer...
set RCURL=https://downloads.rclone.org/rclone-current-windows-amd64.zip
powershell -Command "& Invoke-WebRequest -Uri '%RCURL%' -OutFile '%TOOLS_DIR%\rclone.zip'"
if %ERRORLEVEL% == 0 (
    powershell -Command "& Add-Type -AssemblyName System.IO.Compression.FileSystem; [System.IO.Compression.ZipFile]::ExtractToDirectory('%TOOLS_DIR%\rclone.zip', '%RCLONE_DIR%')"
    echo Rclone downloaded and extracted successfully.
) else (
    echo ERROR: Failed to download Rclone. Please install manually from https://rclone.org/downloads/
)
echo.

echo [3/4] Downloading PostgreSQL installer...
set PGURL=https://ftp.postgresql.org/pub/source/v16.4/postgresql-16.4.tar.gz
powershell -Command "& Invoke-WebRequest -Uri '%PGURL%' -OutFile '%TOOLS_DIR%\postgresql.tar.gz'"
echo PostgreSQL source downloaded (v16.4). You can compile it or use the Windows installer from https://www.postgresql.org/download/windows/
echo Note: For easiest setup, download the Windows .exe installer and install to %PGDIR%
echo.

echo [4/4] Downloading Rustup installer...
set RUSTURL=https://sh.rustup.rs
powershell -Command "& Invoke-WebRequest -Uri '%RUSTURL%' -OutFile '%TOOLS_DIR%\rustup-init.ps1'"
echo Rustup init script downloaded. Please run the PowerShell version manually:
echo    cd %TOOLS_DIR%
echo    powershell -ExecutionPolicy Bypass -File rustup-init.ps1 --default-toolchain stable --profile minimal
echo.

echo ========================================
echo Setup scripts created successfully!
echo ========================================
echo.
echo Next steps:
echo 1. Install Rust using the script at %TOOLS_DIR%\rustup-init.ps1
echo    (Specify install location: %RUST_DIR%)
echo.
echo 2. Install PostgreSQL using Windows installer
echo    (Specify install location: %PGDIR%)
echo.
echo 3. Rclone is already downloaded and ready to configure
echo.
echo After installation, run: verify-environment.bat

pause
