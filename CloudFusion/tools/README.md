# CloudFusion Development Environment Setup

**Installation Location:** `F:\All Projects\CloudFusion\tools`

This directory will contain all development tools required to build and run CloudFusion:

- Rust/Cargo (compiler and package manager)
- PostgreSQL 16 (database server)
- Rclone (cloud storage operations)

---

## 🚀 Quick Start

### Option A: Automated Setup (Recommended)

```powershell
# Run the setup script
cd F:\All Projects\CloudFusion\tools
.\01-setup.ps1

# Install Rust using the downloaded script
powershell -ExecutionPolicy Bypass .\rustup-init.ps1 --default-toolchain stable --profile minimal --prefix "F:\All Projects\CloudFusion\tools\rust"

# Install PostgreSQL (Windows installer from https://www.postgresql.org/download/windows/)
# During installation, choose custom location: F:\All Projects\CloudFusion\tools\postgresql

# Verify installation
.\verify-environment.bat
```

### Option B: Manual Setup

#### 1. Download and Extract Rclone

```powershell
cd F:\All Projects\CloudFusion\tools

# Download (already downloaded by setup script)
$url = "https://downloads.rclone.org/rclone-current-windows-amd64.zip"
Invoke-WebRequest -Uri $url -OutFile "rclone.zip"

# Extract
Expand-Archive -Path rclone.zip -DestinationPath .\rclone -Force

# Verify
.\rclone\rclone-current-windows-amd64\rclone.exe --version
```

#### 2. Install Rust

- Download from: https://rustup.rs
- Run installer
- Choose **Custom Installation**
- Set location to: `F:\All Projects\CloudFusion\tools\rust`
- Select minimal profile
- Add to PATH automatically

**Verify:**

```powershell
rustc --version
cargo --version
```

#### 3. Install PostgreSQL

- Download from: https://www.postgresql.org/download/windows/
- Run installer
- Choose **Custom Installation**
- Set location to: `F:\All Projects\CloudFusion\tools\postgresql`
- Select only: Server + Development Libraries
- Note the superuser password (default: postgres)

#### 4. Initialize Database Cluster

```powershell
.\init-postgresql.bat
```

#### 5. Start the Database Server

```powershell
.\start-database.bat
```

Server runs on port 5432.

#### 6. Create CloudFusion Database

```powershell
.\create-cloudfusion-db.bat
```

This:

- Creates the `cloudfusion` database
- Sets up user and password
- Runs all migration files

#### 7. Verify Everything Works

```powershell
.\verify-environment.bat
```

Expected output shows ✓ for Rust, Rclone, and PostgreSQL.

---

## 📁 Directory Structure

```
F:\All Projects\CloudFusion\tools\
├── rust/                          # Rust toolchain (after installation)
│   ├── bin/
│   │   ├── rustc.exe
│   │   └── cargo.exe
│   └── cargo/                     # Cargo home directory
├── postgresql/                    # PostgreSQL (after installation)
│   ├── bin/
│   │   ├── psql.exe
│   │   ├── initdb.exe
│   │   └── pg_ctl.exe
│   └── data/                      # Database cluster (created by init script)
│       └── server.log             # Runtime log file
├── rclone/                        # Rclone CLI
│   └── rclone-current-windows-amd64/
│       └── rclone.exe
├── tools/                         # Downloads folder
│   ├── rclone.zip
│   ├── postgresql.tar.gz (optional)
│   └── rustup-init.ps1
├── setup-tools.bat                # Initial download script
├── verify-environment.bat         # Verify all tools installed
├── init-postgresql.bat            # Initialize database cluster
├── start-database.bat             # Start PostgreSQL server
├── stop-database.bat              # Stop PostgreSQL server
├── create-cloudfusion-db.bat      # Create DB and apply migrations
├── 01-setup.ps1                   # Automated setup script
└── 02-complete-setup.bat          # Interactive setup guide
```

---

## 🛠️ Daily Workflow

### Start Development Session

```powershell
# Set PATH for current session (if not permanent)
$env:PATH = "F:\All Projects\CloudFusion\tools\rust\bin;F:\All Projects\CloudFusion\tools\postgresql\bin;" + $env:PATH

# Navigate to project
cd F:\All Projects\CloudFusion

# Ensure database is running
.\tools\start-database.bat
```

### Compile and Test CloudFusion

```powershell
# Quick syntax check
cargo check --all

# Run all tests
cargo test --all

# Build specific package
cargo build --package providers
cargo build --package auth
```

### Database Management

**Start server:**

```powershell
.\tools\start-database.bat
```

**Stop server:**

```powershell
.\tools\stop-database.bat
```

**Connect to database:**

```powershell
psql -U postgres -d cloudfusion
# Or with password prompt:
psql -U cloudfusion -d cloudfusion
```

**Re-apply migrations:**

```powershell
.\tools\create-cloudfusion-db.bat
```

### Test Rclone Configuration

```powershell
# Check version
rclone --version

# List available remotes
rclone config show

# Create new remote (Google Drive example)
rclone config create cloudfusion-gdrive google_drive
```

---

## 🔧 Environment Variables

### Permanent Setup (Recommended)

1. Right-click "This PC" → Properties → Advanced System Settings
2. Click "Environment Variables"
3. Edit user variable `PATH`
4. Add entries:
   - `F:\All Projects\CloudFusion\tools\rust\bin`
   - `F:\All Projects\CloudFusion\tools\postgresql\bin`

### Temporary (Current Session Only)

```powershell
$env:PATH = "F:\All Projects\CloudFusion\tools\rust\bin;F:\All Projects\CloudFusion\tools\postgresql\bin;" + $env:PATH
```

---

## 🚨 Troubleshooting

### Rust/Cargo not found

**Problem:** `rustc` or `cargo` command not recognized
**Solution:** Ensure paths are in your environment variable PATH.

```powershell
# Check current PATH
$env:PATH

# Add temporarily
$env:PATH = "F:\All Projects\CloudFusion\tools\rust\bin;F:\All Projects\CloudFusion\tools\postgresql\bin;" + $env:PATH
```

### PostgreSQL won't start

**Problem:** Server fails to start or port 5432 in use**Solutions:**

1. Check if another instance is running: `netstat -an | findstr "5432"`
2. Verify data directory exists: `F:\All Projects\CloudFusion\tools\postgresql\data`
3. Check logs: `F:\All Projects\CloudFusion\tools\postgresql\data\server.log`
4. Reinitialize if needed: Run `init-postgresql.bat` again

### Rclone authentication errors

**Problem:** Cannot connect to cloud provider**Solutions:**

1. Verify OAuth credentials are correct in Rclone config
2. Check token expiration (refresh if needed)
3. Ensure internet connectivity
4. Re-run `rclone config` with new credentials

### Database migration fails

**Problem:** Migration script errors during setup**Solution:**

1. Check PostgreSQL logs for specific error messages
2. Verify you're using the correct database name and user
3. Run migrations manually: `.\tools\create-cloudfusion-db.bat`
4. Review individual migration files in `F:\All Projects\CloudFusion\migrations/`

---

## 📊 Disk Space Requirements

After full installation, expect approximately:

- **Rust/Cargo:** ~500 MB
- **PostgreSQL:** ~150 MB
- **Rclone:** ~15 MB
- **Database cluster + data:** ~20 MB (grows with usage)

**Total:** ~685 MB

---

## 📞 Support Resources

- **Rust Documentation:** https://doc.rust-lang.org/book/
- **PostgreSQL Docs:** https://www.postgresql.org/docs/16/
- **Rclone Docs:** https://rclone.org/docs/
- **CloudFusion AGENTS.md:** `F:\All Projects\CloudFusion\AGENTS.md`

---

## ✅ Pre-Development Checklist

- [ ] Rust installed at `F:\All Projects\CloudFusion\tools\rust`
- [ ] PostgreSQL installed and initialized
- [ ] Database server is running
- [ ] CloudFusion database created with migrations applied
- [ ] Environment variables in PATH
- [ ] Verification script shows all tools ready (✓ for all)
- [ ] Can compile project: `cargo check --all`

---

**Last Updated:** November 23, 2026
**Maintained by:** CloudFusion Development Team
