## Server Startup Diagnostic Script

### Issue Observed:
Server starts but exits immediately after database initialization completes.

### Possible Causes:
1. Database file locked/wrong permissions
2. Migration parsing logic has edge case issues
3. Port binding conflict on 3000

### Immediate Actions Required:

1. **Verify Server Process Running:**
   ```powershell
   Get-Process cloudfusion-backend -ErrorAction SilentlyContinue | Select-Object Id, Name, StartTime
   ```

2. **Check if port 3000 is in use:**
   ```powershell
   netstat -ano | findstr ":3000"
   ```

3. **Test Health Endpoint After Server Starts:**
   ```powershell
   Invoke-WebRequest -Uri "http://localhost:3000/api/v1/health" -UseBasicParsing
   ```

4. **Review Server Logs (if any):**
   Check console output for crash errors after "Axum server started successfully"

### Recommended Fix Path:

**Option A:** Add better error handling to `src/db.rs` to prevent panic on SQL parsing issues

**Option B:** Simplify migration file - remove PRAGMA statements from main file, handle in Rust

**Option C:** Test with fresh database and simplified schema first

---

### Testing Commands (Manual):

```powershell
# Kill any existing process
Stop-Process -Name cloudfusion-backend -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2

# Remove old DB files  
Remove-Item backend\data\cloudfusion.db* -ErrorAction SilentlyContinue

# Start server with verbose output
$env:CLOUDFUSION_ENV="development"
$env:DATABASE_URL="sqlite:F:\ALL PROJECTS\CLOUDFUSION_2\data\cloudfusion.db"
.\backend\target\debug\cloudfusion-backend.exe 2>&1 | Out-File server_output.txt -Encoding UTF8

# Wait for startup
Start-Sleep -Seconds 5

# Check if running
Get-Process cloudfusion-backend

# Try health endpoint
try {
    $r = Invoke-WebRequest http://localhost:3000/api/v1/health
    Write-Output "SUCCESS: Server is responding"
} catch {
    Write-Output "FAILED: Server not reachable"
}
```

---

### Next Steps After Server Stable:

1. ✅ Verify 19 tables accessible via Rust code
2. 🚀 Implement user authentication endpoints
3. 🔧 Add cloud account OAuth flow
4. 📊 Build job queue management API
5. 🎨 Start frontend development (Tauri)
