# CloudFusion Initial Setup Script
# Run this after creating F:\Software_Install directory

param(
    [string]$InstallPath = "F:\All Projects\CloudFusion\tools",
    [string]$RustDir = "$InstallPath\rust",
    [string]$RcloneDir = "$InstallPath\rclone",
    [string]$PgDir = "$InstallPath\postgresql",
    [string]$ToolsDir = "$InstallPath"
)

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "CloudFusion Development Environment Setup" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Create directory structure
$directories = @($RustDir, $RcloneDir, $PgDir, $ToolsDir)
foreach ($dir in $directories) {
    if (-not (Test-Path $dir)) {
        New-Item -ItemType Directory -Path $dir -Force | Out-Null
        Write-Host "[✓] Created: $dir" -ForegroundColor Green
    } else {
        Write-Host "[✓] Exists: $dir" -ForegroundColor Gray
    }
}
Write-Host ""

# Download Rclone
$rcUrl = "https://downloads.rclone.org/rclone-current-windows-amd64.zip"
$rcZip = "$ToolsDir\rclone.zip"

Write-Host "[1/3] Downloading Rclone..." -ForegroundColor Yellow
try {
    Invoke-WebRequest -Uri $rcUrl -OutFile $rcZip -UseBasicParsing
    Write-Host "  Downloaded: $(Get-Item $rcZip).Length / 2 MB" -ForegroundColor Green
    
    # Extract
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::ExtractToDirectory($rcZip, $RcloneDir)
    Write-Host "  Extracted to: $RcloneDir" -ForegroundColor Green
    
    # Remove zip file
    Remove-Item $rcZip -Force
} catch {
    Write-Host "  ERROR: Failed to download Rclone" -ForegroundColor Red
    Write-Host "  Manual download required from: $rcUrl" -ForegroundColor Yellow
}
Write-Host ""

# Download PostgreSQL source
$pgVersion = "16.4"
$pgUrl = "https://ftp.postgresql.org/pub/source/v${pgVersion}/postgresql-${pgVersion}.tar.gz"
$pgTarball = "$ToolsDir\postgresql-${pgVersion}.tar.gz"

Write-Host "[2/3] Downloading PostgreSQL source (v$pgVersion)..." -ForegroundColor Yellow
try {
    Invoke-WebRequest -Uri $pgUrl -OutFile $pgTarball -UseBasicParsing
    Write-Host "  Downloaded: $(Get-Item $pgTarball).Length / MB" -ForegroundColor Green
    Write-Host "  Note: This is source code. For easier installation," -ForegroundColor Gray
    Write-Host "        download Windows installer from:" -ForegroundColor Gray
    Write-Host "        https://www.postgresql.org/download/windows/" -ForegroundColor Cyan
} catch {
    Write-Host "  ERROR: Failed to download PostgreSQL source" -ForegroundColor Red
    Write-Host "  Please use Windows installer instead." -ForegroundColor Yellow
}
Write-Host ""

# Download Rustup installer script
$rustUrl = "https://sh.rustup.rs"
$rustInit = "$ToolsDir\rustup-init.ps1"

Write-Host "[3/3] Downloading Rustup initialization script..." -ForegroundColor Yellow
try {
    Invoke-WebRequest -Uri $rustUrl -OutFile $rustInit -UseBasicParsing
    Write-Host "  Saved to: $rustInit" -ForegroundColor Green
} catch {
    Write-Host "  ERROR: Failed to download Rustup script" -ForegroundColor Red
}
Write-Host ""

# Create configuration file
$configContent = @"
# CloudFusion Environment Configuration
# These are the installation paths for development tools

\$RUST_INSTALL="$RustDir"
\$RUST_BIN=`"$RustDir`\bin"
\$CARGO_HOME=`"$RustDir`\cargo"
\$RCLONE_PATH="$RcloneDir"
\$POSTGRES_PATH="$PgDir"
\$PG_BIN=`"$PgDir`\bin"

# Add to PATH (run this after setup):
# \$env:PATH = "`"$RustDir`\bin`;`"$PgDir`\bin`";`$env:PATH"
"@

Set-Content -Path "$InstallPath\env-config.ps1" -Value $configContent

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Setup Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Next Steps:" -ForegroundColor Yellow
Write-Host "1. Install Rust using the script below:" -ForegroundColor Cyan
Write-Host "   cd $ToolsDir" -ForegroundColor Gray
Write-Host "   powershell -ExecutionPolicy Bypass -File rustup-init.ps1 --default-toolchain stable --profile minimal --prefix $RustDir" -ForegroundColor Green
Write-Host ""
Write-Host "2. Install PostgreSQL using Windows installer from:" -ForegroundColor Cyan
Write-Host "   https://www.postgresql.org/download/windows/" -ForegroundColor White
Write-Host "   Set install location to: $PgDir" -ForegroundColor Gray
Write-Host ""
Write-Host "3. Run verification after both installations:" -ForegroundColor Cyan
Write-Host "   F:\All Projects\CloudFusion\tools\verify-environment.bat" -ForegroundColor Green
Write-Host ""
