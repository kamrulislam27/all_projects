# CloudFusion OAuth Integration Design

**Version:** 1.0  
**Date:** 2026-11-29  
**Status:** Draft - Architecture Specification

---

## 📋 Overview

CloudFusion requires seamless integration with three major cloud storage providers:
- **Google Drive** (Gmail API, Drive API)
- **Microsoft OneDrive** (OneDrive API, Microsoft Graph)
- **Dropbox** (Dropbox API v2)

Each provider uses OAuth 2.0 for user authentication and authorization, but with different flows, endpoints, and scope requirements.

---

## 🔐 Authentication Flow Architecture

### High-Level Flow

```
User → CloudFusion UI → Backend Auth Service → OAuth Provider
                                   ↓
                           Token Storage (Encrypted)
                                   ↓
                         Rclone Integration Layer
                                   ↓
                          User's Cloud Files
```

### Core Components

1. **OAuth Router** - Routes requests to appropriate provider
2. **Token Manager** - Handles token storage, refresh, rotation
3. **Provider Adapters** - Provider-specific implementation details
4. **Rclone Bridge** - Maps OAuth tokens to Rclone remote configuration

---

## 📚 OAuth 2.0 Flow Types

### Authorization Code Flow (Primary)

**Used for:** Server-side applications with backend token storage

```
1. User clicks "Connect Google Drive"
2. CloudFusion redirects to Google OAuth consent screen
3. User grants permissions
4. Google redirects back with authorization code
5. Backend exchanges code for access + refresh tokens
6. Tokens stored encrypted in database
7. Rclone remote configured using access token
```

**Security:** Requires `state` parameter CSRF protection, PKCE for public clients

### Refresh Token Flow (Automatic)

**Used for:** Background sync, scheduled tasks

```
1. Access token expires (TTL: 1 hour typical)
2. CloudFusion detects 401 Unauthorized response
3. Backend automatically refreshes using refresh token
4. New access token returned
5. Request retried with new token
6. If refresh fails → prompt user to re-authorize
```

---

## 🔧 Provider-Specific Implementations

### 1. Google Drive Integration

#### OAuth Configuration
```json
{
  "provider": "google_drive",
  "client_id": "${GOOGLE_CLIENT_ID}",
  "client_secret": "${GOOGLE_CLIENT_SECRET}",
  "authorization_endpoint": "https://accounts.google.com/o/oauth2/v2/auth",
  "token_endpoint": "https://oauth2.googleapis.com/token",
  "scopes": ["drive.readonly", "drive.file"]
}
```

#### Token Storage Schema
```sql
CREATE TABLE oauth_tokens (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL,
    provider TEXT NOT NULL, -- 'google_drive', 'onedrive', 'dropbox'
    access_token TEXT NOT NULL,
    refresh_token TEXT,
    token_type TEXT DEFAULT 'Bearer',
    expires_at TIMESTAMP NOT NULL,
    scope TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_oauth_user_provider ON oauth_tokens(user_id, provider);
```

#### Endpoint Mapping
- **Read files:** `drive.files.get` with `fields=iconLink, name, size, webViewLink`
- **Upload files:** `drive.files.create` with `mimeType=file&uploadType=multipart`
- **Search:** `drive.files.list` with `q=search+query&orderBy=createdTime`

#### Error Handling
- `INVALID_TOKEN`: Token expired/revoked → trigger refresh/re-auth
- `QUOTA_EXCEEDED`: Storage full → notify user, pause sync
- `RATE_LIMITED`: Too many requests → exponential backoff (1s, 2s, 4s, 8s)

---

### 2. Microsoft OneDrive Integration

#### OAuth Configuration
```json
{
  "provider": "onedrive",
  "client_id": "${MICROSOFT_CLIENT_ID}",
  "client_secret": "${MICROSOFT_CLIENT_SECRET}",
  "authorization_endpoint": "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
  "token_endpoint": "https://login.microsoftonline.com/common/oauth2/v2.0/token",
  "scopes": ["Files.Read", "Files.ReadWrite"]
}
```

#### Microsoft Graph API Structure
```
Base URL: https://graph.microsoft.com/v1.0
User files: /me/drive/root:/{path}:/content
Metadata:   /me/drive/root:{path}
Search:     /drive/items/{id}/search(q='query')
```

#### Token Storage Schema (Same as Google)
OneDrive uses compatible OAuth 2.0 structure, so same table works.

#### Endpoint Mapping
- **Read files:** `GET /me/drive/root:/folder/file.txt`
- **Upload files:** `PUT /me/drive/root:/newfile.txt :/content`
- **Folder creation:** `POST /me/drive/root:/{folderName}:/children`

#### Special Considerations
- Large files (>250MB) require chunked upload protocol
- OneDrive Personal vs Business differ in API endpoints
- Requires Microsoft App Registration approval for production

---

### 3. Dropbox Integration

#### OAuth Configuration
```json
{
  "provider": "dropbox",
  "client_id": "${DROPBOX_CLIENT_ID}",
  "client_secret": "${DROPBOX_CLIENT_SECRET}",
  "authorization_endpoint": "https://www.dropbox.com/oauth2/authorize",
  "token_endpoint": "https://api.dropboxapi.com/oauth2/token",
  "scopes": ["account_info.read", "files.metadata.read", "files.content.read"],
  "app_type": "full_access" // or "team" for Dropbox Business
}
```

#### API Structure
```
Base URL: https://api.dropboxapi.com/2
File info:  /users/get_current_account
Upload:     /files/upload (with session_id for large files)
Download:   /files/download
Content:    /files/read
```

#### Token Storage Schema (Same as Google)
Dropbox returns both access and refresh tokens in same response.

#### Endpoint Mapping
- **Read files:** `POST /files/download` → streaming download
- **Upload files:** `POST /files/upload` with file stream
- **Folder ops:** `POST /files/create_folder_v2`

---

## 🛠️ Implementation Strategy

### Phase 1: Core OAuth Infrastructure (Week 1-2)

**Tasks:**
1. Create unified OAuth router service
2. Implement token encryption/decryption
3. Build database schema for tokens
4. Add CSRF protection with state parameter
5. PKCE support for mobile/web apps

**Deliverables:**
- `backend/src/services/oauth_router.rs` - Centralized routing
- `backend/src/services/token_manager.rs` - Token lifecycle
- Database migrations for OAuth tables

### Phase 2: Provider Adapters (Week 3-4)

**Tasks:**
1. Google Drive adapter with file listing/upload
2. OneDrive adapter with Graph API integration
3. Dropbox adapter with SDK usage
4. Error handling and retry logic
5. Rate limiting compliance

**Deliverables:**
- `backend/src/adapters/google_drive.rs`
- `backend/src/adapters/onedrive.rs`
- `backend/src/adapters/dropbox.rs`
- Unified provider trait interface

### Phase 3: Rclone Integration (Week 5)

**Tasks:**
1. Auto-generate Rclone config on OAuth completion
2. Map CloudFusion users to Rclone remotes
3. Handle token refresh → Rclone reload
4. Support multiple providers per user

**Deliverables:**
- `backend/src/services/rclone_bridge.rs`
- Dynamic Rclone config generation
- Token sync mechanism

### Phase 4: UI Integration (Week 6)

**Tasks:**
1. OAuth consent screen components (React)
2. Token status display ("Connected", "Expired")
3. Re-authentication flow triggers
4. Progress indicators for file operations

**Deliverables:**
- `frontend/src/components/OAuthConnectButton.tsx`
- Status badges and notification system
- Connection wizard for first-time setup

---

## 🔒 Security Requirements

### Token Encryption Standards
- **Algorithm:** AES-256-GCM
- **Key Derivation:** PBKDF2 with salt per user
- **Storage:** Never log tokens, always encrypt at rest
- **Transmission:** HTTPS only (TLS 1.3)

### CSRF Protection
```rust
// Generate state parameter
pub fn generate_state() -> String {
    let mut random = [0u8; 32];
    getrandom::getrandom(&mut random).unwrap();
    base64::encode(random)
}

// Validate on callback
if request.state != stored_session.state {
    return Err(StatusCode::FORBIDDEN);
}
```

### Token Refresh Strategy
```rust
pub async fn refresh_token(refresh_token: &str, provider: &Provider) -> Result<TokenSet> {
    let response = reqwest::Client::new()
        .post(provider.token_endpoint())
        .form(&RefreshRequest {
            grant_type: "refresh_token",
            client_id: ENV.client_id,
            client_secret: ENV.client_secret,
            refresh_token,
        })
        .send()
        .await?;

    let token_set = response.json::<TokenSet>().await?;
    
    // Store new refresh token if rotated
    if token_set.refresh_token != old_refresh {
        update_token_in_db(token_set.refresh_token).await?;
    }

    Ok(token_set)
}
```

---

## 📊 Rate Limiting & Quotas

### Google Drive Quotas (per user)
- **200,000 requests per 100 seconds**
- **5 GB upload/day** for free accounts
- **2 TB storage total** for paid accounts

### Microsoft Graph Limits
- **200 calls/minute** per user
- **250 MB/file** max upload (free)
- **1 TB storage** for personal accounts

### Dropbox Limits
- **30,000 requests/day** for free tier
- **2 GB/file** max upload
- **2 TB storage** standard

### Implementation Strategy
```rust
pub struct RateLimiter {
    token_bucket: TokenBucket, // Sliding window algorithm
}

impl RateLimiter {
    pub fn wait(&self) -> Result<(), RateLimitError> {
        match self.token_bucket.try_acquire() {
            Ok(_) => Ok(()),
            Err(remaining_ms) => {
                sleep(Duration::from_millis(remaining_ms)).await;
                self.wait() // Retry after wait
            }
        }
    }
}
```

---

## 🧪 Testing Strategy

### Unit Tests
- Token encryption/decryption round-trip
- State parameter generation/validation
- Rate limiter token bucket logic

### Integration Tests (Mock Providers)
- Mock Google Drive API responses
- Simulate rate limit 429 errors
- Test refresh token rotation edge cases

### E2E Tests (Sandbox Environments)
- **Google:** Use Drive API sandbox mode
- **Microsoft:** Use OneDrive Developer accounts
- **Dropbox:** Dropbox Box SDK testing tools

---

## 🚀 Deployment Checklist

### Pre-Launch Requirements
1. ✅ Register all three OAuth apps with providers
2. ✅ Configure redirect URIs for each environment (dev/staging/prod)
3. ✅ Generate and store client secrets securely (AWS Secrets Manager / Azure Key Vault)
4. ✅ Set up encrypted token database column encryption keys
5. ✅ Implement audit logging for OAuth operations

### Environment Variables Required
```bash
# Google Drive
GOOGLE_CLIENT_ID=your_client_id_here
GOOGLE_CLIENT_SECRET=your_secret_here
REDIRECT_URI=https://cloudfusion.com/oauth/google/callback

# Microsoft OneDrive
MICROSOFT_CLIENT_ID=your_client_id
MICROSOFT_CLIENT_SECRET=your_secret
TENANT_ID=common (or specific tenant for Business)

# Dropbox
DROPBOX_CLIENT_ID=your_client_id
DROPBOX_CLIENT_SECRET=your_secret
```

### Post-Launch Monitoring
- OAuth token expiration alerts (24h before expiry)
- Failed authorization rate spikes → possible security incident
- Rclone remote connection failures after token refresh
- Provider API quota usage tracking

---

## 📈 Metrics & Observability

### Key Performance Indicators
1. **OAuth Completion Rate** - % users who complete flow
2. **Token Success Rate** - % successful token exchanges
3. **Average Auth Duration** - Time from click to connected
4. **Refresh Latency** - How quickly auto-refresh works
5. **Error Distribution** - Most common OAuth errors

### Logging Requirements
```rust
#[tracing::instrument(skip_all, fields(user_id))]
pub async fn authorize_with_google() {
    tracing::info!("Initiating Google OAuth");
    // ... flow logic
    tracing::info!("OAuth completed successfully");
}

// Error logging with redaction
#[tracing::instrument(skip_all)]
pub async fn token_exchange(code: &str) -> Result<TokenSet> {
    match exchange_code(code).await {
        Ok(token) => Ok(token),
        Err(e) => {
            tracing::error!("Token exchange failed: {}", e.to_string()
                .trim_end_matches("token")); // Redact tokens from logs
            Err(e)
        }
    }
}
```

---

## 🔄 Future Enhancements

### Phase 2 Features (Post-MVP)
1. **Single Sign-On (SSO)** - Enterprise SAML/OIDC integration
2. **Multi-Factor Authentication** - TOTP/U2F for sensitive operations
3. **Shared Links** - Generate public sharing links from CloudFusion UI
4. **Offline Access** - Background sync without user interaction
5. **Provider Agnostic Search** - Unified search across all connected clouds

### Potential Integrations
- AWS S3 (S3 API compatibility)
- Azure Blob Storage
- Backblaze B2
- Oracle Cloud Storage

---

## 📞 Support & Documentation

### Provider Documentation Links
- [Google Drive API v3](https://developers.google.com/drive/api/v3/reference)
- [Microsoft Graph Files API](https://docs.microsoft.com/en-us/graph/api/overview?view=graph-rest-1.0)
- [Dropbox Platform Docs](https://dropbox.tech/developers/sdks)

### CloudFusion OAuth Guide (Internal)
Located at: `project-docs/OAUTH_IMPLEMENTATION_GUIDE.md`

---

## ✅ Acceptance Criteria

OAuth integration is complete when:
1. ✅ All three providers can be connected via OAuth flow
2. ✅ Tokens persist across server restarts
3. ✅ Automatic token refresh works without user intervention
4. ✅ Rate limit compliance maintained (no 429 errors in normal operation)
5. ✅ CSRF protection prevents cross-site request forgery
6. ✅ All tokens encrypted at rest and in transit
7. ✅ Users can disconnect any provider independently
8. ✅ Error messages guide users to re-authenticate when needed

---

**Document Owner:** Backend Architecture Team  
**Last Updated:** 2026-11-29  
**Review Date:** 2026-12-06 (Post-MVP)
