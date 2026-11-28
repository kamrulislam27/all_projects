@echo off
REM === Verify Environment Setup ===
REM Checks if all required tools are properly installed

set BASE_DIR=F:\All Projects\CloudFusion\tools
set RUST_DIR=%BASE_DIR%\rust
set CARGO_DIR=%RUST_DIR%\bin
set PGDIR=%BASE_DIR%\postgresql
set RCLONE_DIR=%BASE_DIR%\rclone

echo ================================
echo CloudFusion Environment Check
echo ================================
echo.

REM Check Rust
echo [Checking Rust...]
if exist "%CARGO_DIR%\cargo.exe" (
    for /f "tokens=*" %%i in ('"%CARGO_DIR%\cargo.exe" --version') do echo   ✓ Rust found: %%i
    set RUST_OK=1
) else if exist "%RUST_DIR%\bin\cargo.exe" (
    for /f "tokens=*" %%i in ('"%RUST_DIR%\bin\cargo.exe" --version') do echo   ✓ Rust found: %%i
    set RUST_OK=1
) else (
    echo   ✗ Rust NOT installed. Please run rustup installer first.
    set RUST_OK=0
)
echo.

REM Check Rclone
echo [Checking Rclone...]
if exist "%RCLONE_DIR%\rclone-current-windows-amd64\rclone.exe" (
    for /f "tokens=*" %%i in ('"%RCLONE_DIR%\rclone-current-windows-amd64\rclone.exe" --version') do echo   ✓ Rclone found: %%i
    set RC_OK=1
) else if exist "%RCLONE_DIR%\rclone.exe" (
    for /f "tokens=*" %%i in ('"%RCLONE_DIR%\rclone.exe" --version') do echo   ✓ Rclone found: %%i
    set RC_OK=1
) else (
    echo   ✗ Rclone NOT installed. Download from https://rclone.org/downloads/
    set RC_OK=0
)
echo.

REM Check PostgreSQL
echo [Checking PostgreSQL...]
if exist "%PGDIR%\bin\psql.exe" (
    for /f "tokens=*" %%i in ('"%PGDIR%\bin\psql.exe" --version') do echo   ✓ PostgreSQL found: %%i
    set PG_OK=1
    
    REM Check if data directory initialized
    if exist "%PGDIR%\data" (
        echo   ✓ PostgreSQL data directory exists.
    ) else (
        echo   ⚠ PostgreSQL data directory not initialized yet. Run initdb first.
    )
) else (
    echo   ✗ PostgreSQL NOT installed. Download from https://www.postgresql.org/download/windows/
    set PG_OK=0
)
echo.

REM Summary
echo ================================
echo Environment Status Summary:
echo ================================
if %RUST_OK%==1 (echo ✓ Rust - Ready) else (echo ✗ Rust - Not installed)
if %RC_OK%==1 (echo ✓ Rclone - Ready) else (echo ✗ Rclone - Not installed)
if %PG_OK%==1 (echo ✓ PostgreSQL - Ready or needs init) else (echo ✗ PostgreSQL - Not installed)
echo.

REM Overall status
if %RUST_OK%==1 if %RC_OK%==1 (
    echo All required tools are available! You can start development.
    exit /b 0
) else (
    echo Some tools are missing. Please complete the installation steps above.
    exit /b 1
)
