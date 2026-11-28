# CloudFusion Known Issues

**Version:** 0.1  
**Last Updated:** November 26, 2026  

---

## 🔴 Critical Blockers (Session Init-001)

### Issue CI-001: Rust Toolchain Not Installed - RESOLVED ✅
**Status:** ✅ Resolved | **Resolved:** Nov 26, 2026  
**Environment:** Current development environment  

**Description:**  
Rust compiler and Cargo package manager not initially installed in current development environment.

**Resolution:** Task 1 completed successfully with compilation verified. Server running on localhost:3000.

**Impact Before Resolution:**
- Backend scaffolding cannot be verified
- No compilation error detection
- All Rust-related tasks blocked

**Current Status:** ✅ Resolved - Rust toolchain installed and working, backend compiles and runs successfully.

**Related Tasks:** Task 1 completed; Task 2 and beyond now unblocked.

---

### Issue CI-002: Rclone CLI Not Available
**Status:** 🟡 Warning | **First Reported:** Nov 26, 2026  
**Environment:** Current development environment  
**Severity:** 🟡 Medium  

**Description:**  
Rclone command-line binary not available on system PATH. Cannot test provider integration at runtime or verify subprocess execution model.

**Impact:**
- Provider adapter approaches cannot be validated
- Rclone version compatibility unknown
- Option A (subprocess) vs Option B (daemon) decision lacks empirical basis

**Workaround:**  
Document both integration options in TECHNICAL_DECISIONS.md with pros/cons before installation required.

**Resolution Path:**
```powershell
# Install rclone (official installer)
# Option 1: Chocolatey (if available)
choco install rclone

# Option 2: Manual download
Invoke-WebRequest -Uri https://downloads.rclone.org/rclone-latest-windows-amd64.zip -OutFile rclone.zip
Expand-Archive rclone.zip -DestinationPath C:\Program Files\rclone
# Add C:\Program Files\rclone to PATH
```

**Estimated Resolution Time:** 3-5 minutes

**Related Tasks:** Blocks Task 3 (Rclone integration decision and implementation)

---

### Issue CI-003: SQLite Environment Not Configured
**Status:** 🟢 Informational | **First Reported:** Nov 26, 2026  
**Environment:** Current development environment  
**Severity:** 🟢 Low  

**Description:**  
SQLite database not initialized. Migrations directory exists but no `.db` file present. Cannot test migration execution or schema validation.

**Impact:**
- Database schema cannot be verified until first migration run
- File path configuration unknown (relative vs absolute)
- WAL mode and foreign key pragmas need testing

**Workaround:**  
Schema SQL file can be written in advance; requires SQLite3 CLI to validate syntax (`sqlite3 cloudfusion.db ".read migrations/001_initial_schema.sql"`).

**Resolution Path:**
```powershell
# Create migrations directory (already exists)
New-Item -ItemType Directory -Path "backend\migrations" -Force

# Create initial schema file (Task 2 responsibility)
# Then test with: sqlite3 cloudfusion.db < backend/migrations/001_initial_schema.sql
```

**Estimated Resolution Time:** 0 minutes (documented, requires Task 2 implementation)

**Related Tasks:** Blocks Task 2 verification step only (not file creation)

---

### Issue CI-004: Owner Approval Required for Implementation Start
**Status:** 🔴 Authorization Blocker | **First Reported:** Nov 26, 2026  
**Environment:** Project governance  
**Severity:** 🔴 Critical  

**Description:**  
Per Section A9 of AGENTS.md (Working Style): "Do not begin feature development until the memory system in Part B is established and validated" AND "Ask me before making major architecture or product assumptions."

Memory system IS established. However, explicit owner approval required for Task 1 (Backend Scaffolding) before any implementation begins.

**Impact:**  
Development workflow paused pending owner confirmation. Cannot proceed autonomously.

**Workaround:**  
Review Task 1 proposal in `NEXT_TASKS.md` and provide explicit approval or alternative direction.

**Resolution Path:**  
Project owner to review proposed backend scaffolding plan (Task 1 in NEXT_TASKS.md) and respond with:
- "APPROVED" → proceed with implementation
- "MODIFY: <changes>" → revise proposal accordingly
- "DELAYED" → wait for conditions to change

**Estimated Resolution Time:** Depends on owner response time (communication-dependent)

**Related Tasks:** Blocks ALL implementation tasks (0 through 6+)

---

## 🟠 Medium Priority Issues (Anticipated)

### Issue MI-001: JWT Secret Management Strategy
**Status:** ⏳ Anticipated | **Expected In:** Task 2  
**Severity:** 🟠 High (if not addressed)  

**Description:**  
Project requires secure JWT secret handling but environment variable `CLOUDFUSION_JWT_SECRET` must be configured before authentication implementation.

**Mitigation:**  
Create `.env.example` template with placeholder:
```
CLOUDFUSION_JWT_SECRET=CHANGE_THIS_TO_SECURE_RANDOM_VALUE_IN_PRODUCTION
```

Developer responsible for generating secure value and setting in actual `.env` file (never committed to Git).

**Resolution Path:** Task 1 implementation phase.

---

### Issue MI-002: Provider OAuth Sandbox Credentials Missing
**Status:** ⏳ Anticipated | **Expected In:** Task 3  
**Severity:** 🟠 Medium  

**Description:**  
No test accounts available for Google Drive, OneDrive, Dropbox OAuth flows. Cannot validate provider integration without developer console credentials.

**Mitigation:**  
Create sandbox accounts at provider developer consoles:
- [Google Cloud Console](https://console.cloud.google.com) → OAuth consent screen + credentials
- [Microsoft Azure Portal](https://portal.azure.com) → App registrations for OneDrive
- [Dropbox Developers](https://developers.dropbox.com) → App creation

**Estimated Effort:** 15-30 minutes per provider (including verification steps)

---

## 🟢 Low Priority Issues (Documentation & Best Practices)

### Issue LI-001: .gitignore File Missing
**Status:** ⏳ Recommended | **Expected In:** Task 1  
**Severity:** 🟢 Low  

**Description:**  
No `.gitignore` defined in project root. Should exclude sensitive files and build artifacts before first commit.

**Recommended Content:**
```gitignore
# Dependencies
node_modules/
target/
vendor/

# Environment
.env
.env.local
*.env.*  # Except .env.example

# Database
*.db
*.sqlite
*.sqlite3

# IDE
.vscode/
.idea/
*.swp
*.swo

# OS files
.DS_Store
Thumbs.db

# Build outputs
frontend/dist/
frontend/build/
backend/target/
```

**Resolution Path:** Create during Task 1 scaffolding phase.

---

### Issue LI-002: OpenAPI Specification Not Generated
**Status:** ⏳ Future Phase | **Expected In:** Post-Phase 3  
**Severity:** 🟢 Low  

**Description:**  
No OpenAPI 3.0 specification document exists. API endpoints not formally documented in machine-readable format.

**Future Resolution Path:**  
After all API routes implemented, generate spec via:
- `utoipa` crate annotations (Rust side) OR
- Manual YAML document (`docs/api/openapi.yaml`)

Add interactive Swagger UI endpoint at `/api/v1/docs` for developer exploration.

---

### Issue LI-003: Security Penetration Testing Not Conducted
**Status:** ⏳ Future Phase | **Expected In:** Post-Phase 8  
**Severity:** 🟢 Low (but critical long-term)  

**Description:**  
No formal security audit or penetration testing performed. Threat model incomplete.

**Future Resolution Path:**  
After production hardening phase, engage:
1. Automated dependency scanning (`cargo outdated`, `npm audit`)
2. Third-party penetration testing engagement OR
3. Internal red team exercise

Document findings in `docs/security/threat_model.md`.

---

## Issue Resolution Tracking

| Issue ID | Status | Expected Resolution | Assigned To | Dependencies |
|----------|--------|---------------------|-------------|--------------|
| CI-001 | 🔴 Active | Rust toolchain installation | Project Owner | None |
| CI-002 | 🟡 Warning | Rclone CLI installation | Project Owner | CI-001 (optional) |
| CI-003 | 🟢 Info | Task 2 implementation | Architect | CI-001 |
| CI-004 | 🔴 Blocker | Owner approval response | Project Owner | None |
| MI-001 | ⏳ Anticipated | Task 1 `.env` creation | Architect | CI-004 |
| MI-002 | ⏳ Anticipated | OAuth sandbox setup | Project Owner | CI-002 |
| LI-001 | ⏳ Recommended | .gitignore creation | Architect | CI-004 |
| LI-002 | ⏳ Future | Phase 3+ OpenAPI gen | Architect | All API routes complete |
| LI-003 | ⏳ Future | Post-bettaudit | External vendor | Production deployment |

---

## Issue Reporting Template (For New Issues)

When discovering new issues during implementation:

```markdown
### Issue [CATEGORY]-[NNN]: [Brief Description]
**Status:** 🔴 Critical | 🟡 Warning | 🟢 Informational | ⏳ Anticipated  
**First Reported:** [Date]  
**Environment:** [Component/Location]  
**Severity:** [Rating from status]  

**Description:**  
[Detailed problem statement]

**Impact:**  
[List affected components and downstream consequences]

**Workaround:**  
[Temporary mitigation if available]

**Resolution Path:**  
[Specific steps to fix, with commands if applicable]

**Estimated Resolution Time:** [Hours/Minutes]

**Related Tasks:** [Task numbers that are blocked or affected]
```

---

*This list is maintained by the memory system. Issues are resolved when verified working and documented in COMPLETED_TASKS.md.*  
*See DEVELOPMENT_LOG.md for session-by-session issue discovery history.*
