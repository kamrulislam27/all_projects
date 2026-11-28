# CloudFusion Next Tasks

**Updated:** 2026-11-29 02:45 AM  
**Priority Order:** Critical → High → Medium → Low

---

## 🔴 CRITICAL (Must Complete)

### Task 1: Fix Route Compilation Issues
**Priority:** Critical  
**Effort:** 30 minutes  
**Status:** IN PROGRESS ⏸️

**Description:** Resolve Axum Router type mismatches preventing route integration

**Files to Modify:**
- `backend/src/main.rs` - Adjust router construction pattern
- `backend/src/routes/mod.rs` - Re-export functions correctly
- `backend/src/routes/users.rs` - Return `Router<AppState>` consistently
- `backend/src/routes/workspaces.rs` - Same as users

**Subtasks:**
1. ✅ Minimal server built (health endpoint working)
2. ⏸️ Fix router return types to accept merge before state setting
3. ⏸️ Test route integration with `/api/v1/users/register` and `/api/v1/workspaces/`
4. ⏸️ Verify user registration creates database entry
5. ⏸️ Verify login authenticates against hashed password

**Verification Commands:**
```bash
# After fix, test endpoints
Invoke-WebRequest http://localhost:3000/api/v1/users/register -Method POST -Body '{"email":"test@example.com","password":"password123"}'
Invoke-WebRequest http://localhost:3000/api/v1/workspaces -Method GET
```

**Dependencies:** None - standalone fix

---

### Task 2: Implement OAuth Infrastructure (Phase 1)
**Priority:** Critical  
**Effort:** 45 minutes  
**Status:** DESIGNED → READY TO IMPLEMENT ⏸️

**Description:** Build core OAuth services for token management and provider routing

**Files to Create:**
- `backend/src/services/oauth_router.rs` - Routes requests to providers
- `backend/src/services/token_manager.rs` - Token encryption/refresh logic
- `backend/src/db/oauth.rs` - Database schema for OAuth tokens
- Migrations: `backend/migrations/002_oauth_tokens.sql`

**Database Schema:**
```sql
CREATE TABLE oauth_tokens (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    provider TEXT NOT NULL CHECK(provider IN ('google_drive', 'onedrive', 'dropbox')),
    access_token TEXT NOT NULL,
    refresh_token TEXT,
    token_type TEXT DEFAULT 'Bearer',
    expires_at TIMESTAMP NOT NULL,
    scope TEXT NOT NULL,
    encrypted BOOLEAN DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(user_id, provider)
);

CREATE INDEX idx_oauth_user_provider ON oauth_tokens(user_id, provider);
CREATE INDEX idx_oauth_expires ON oauth_tokens(expires_at);
```

**Subtasks:**
1. ✅ OAuth design document complete (`OAUTH_FLOW_DESIGN.md`)
2. ⏸️ Create `oauth_router.rs` with provider routing logic
3. ⏸️ Implement token encryption (AES-256-GCM)
4. ⏸️ Add database migrations for tokens table
5. ⏸️ Build refresh token automatic renewal service
6. ⏸️ Test CSRF protection with state parameter

**Dependencies:** None - can build independently of UI

---

## 🔵 HIGH (Should Complete)

### Task 3: Google Drive Adapter Implementation
**Priority:** High  
**Effort:** 25 minutes  
**Status:** DESIGNED → READY TO CODE ⏸️

**Description:** Implement provider-specific API calls for Google Drive

**Files to Create:**
- `backend/src/adapters/google_drive.rs` - File operations with Drive API v3

**Key Functions:**
```rust
pub async fn list_files(token: &str, folder_path: Option<&str>) -> Result<Vec<FileInfo>>;
pub async fn upload_file(token: &str, file_content: &[u8], filename: &str) -> Result<FileMetadata>;
pub async fn search_files(token: &str, query: &str) -> Result<Vec<FileMetadata>>;
```

**Dependencies:** Task 2 (OAuth infrastructure must exist first)

---

### Task 4: OneDrive Adapter Implementation  
**Priority:** High  
**Effort:** 30 minutes  
**Status:** DESIGNED → READY TO CODE ⏸️

**Description:** Microsoft Graph API integration for file operations

**Files to Create:**
- `backend/src/adapters/onedrive.rs` - OneDrive-specific implementation

**Special Considerations:**
- Chunked upload support for files >250MB
- Microsoft App Registration approval required for production
- Different endpoints for Personal vs Business accounts

**Dependencies:** Task 2 (OAuth infrastructure), Task 3 (Google adapter pattern)

---

### Task 5: Dropbox Adapter Implementation
**Priority:** High  
**Effort:** 25 minutes  
**Status:** DESIGNED → READY TO CODE ⏸️

**Description:** Dropbox SDK integration for file operations

**Files to Create:**
- `backend/src/adapters/dropbox.rs` - Dropbox-specific implementation

**Dependencies:** Task 2 (OAuth infrastructure)

---

## 🟡 MEDIUM (Nice to Have)

### Task 6: Rclone Bridge Integration
**Priority:** Medium  
**Effort:** 40 minutes  
**Status:** DESIGNED → PENDING OAUTH ⏸️

**Description:** Map OAuth tokens to Rclone remote configuration dynamically

**Files to Create:**
- `backend/src/services/rclone_bridge.rs` - Config generation and token sync
- `backend/src/services/rclone_cli.rs` - Rclone subprocess management

**Key Functions:**
```rust
pub async fn create_remote_config(user_id: i64, provider: &str, token: &str) -> Result<()>;
pub async fn refresh_remote_token(user_id: i64, provider: &str, new_token: &str) -> Result<()>;
pub async fn reload_rclone_remote(remote_name: &str) -> Result<()>;
```

**Dependencies:** Task 2-5 (OAuth + adapters must be functional first)

---

### Task 7: Frontend OAuth Integration
**Priority:** Medium  
**Effort:** 35 minutes  
**Status:** DESIGNED → PENDING BACKEND ⏸️

**Description:** React components for OAuth consent and status display

**Components to Create:**
- `frontend/src/components/OAuthConnectButton.tsx` - Provider selection
- `frontend/src/components/ConnectionStatusBadge.tsx` - Shows "Connected"/"Expired"
- `frontend/src/components/OAuthReauthPrompt.tsx` - Re-authentication flow
- `frontend/src/components/CloudProviderSelector.tsx` - Multi-provider setup wizard

**Dependencies:** Task 1 (routes must be working), Tasks 2-5 (OAuth services functional)

---

## 🟢 LOW (Future Considerations)

### Task 8: Rate Limiting & Quota Monitoring
**Priority:** Low  
**Effort:** 30 minutes  
**Status:** Not Started

**Description:** Implement token bucket rate limiting and quota tracking

**Features:**
- Per-user request counters for each provider
- Automatic backoff on 429 responses
- Dashboard metrics for API quotas

**Dependencies:** Tasks 3-5 (all adapters implemented)

---

### Task 9: Multi-Factor Authentication
**Priority:** Low  
**Effort:** 45 minutes  
**Status:** Not Started

**Description:** TOTP/U2F support for sensitive OAuth operations

**Features:**
- Admin enforcement of MFA
- Backup codes for recovery
- Device trust for trusted browsers

**Dependencies:** Task 2 (OAuth infrastructure), external TOTP library integration

---

### Task 10: Enterprise SSO Integration
**Priority:** Low  
**Effort:** 50 minutes  
**Status:** Not Started

**Description:** SAML/OIDC support for organizational deployments

**Features:**
- Azure AD SSO configuration
- Okta integration
- LDAP directory sync

**Dependencies:** Task 2 (OAuth core), enterprise customers

---

## 📋 Current Session Actions Required

1. **Fix Route Compilation** - Resolve Axum type errors (30 min)
2. **Start OAuth Phase 1** - Begin implementing router and token manager (45 min)
3. **Test Health Endpoint** - Confirm `/api/v1/health` continues working after changes

## 🔄 Session Handoff Notes
- All memory files synchronized with actual code state
- OAuth design document complete, implementation ready to begin
- Server running independently for testing during route fixes
- Recommended to fix routes before implementing OAuth services (better testability)

---

**Next Review:** After Task 1 completion or Task 2 start
