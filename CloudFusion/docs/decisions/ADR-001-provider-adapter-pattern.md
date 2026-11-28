# ADR-001: Provider Adapter Pattern with Rclone Integration

## Status

Accepted

## Context

CloudFusion must support multiple cloud storage providers (Google Drive, OneDrive, Dropbox, WebDAV, and future providers) while maintaining a consistent API for file operations. Each provider has unique:

- Authentication mechanisms (OAuth2 flows differ significantly)
- API rate limits and quotas
- Feature support (copy, move, checksums, etc.)
- Error handling patterns

## Decision

We adopt the **Provider Adapter Pattern** with **Rclone as the unified execution engine**:

1. **Adapter Abstraction**: Each provider has a Rust adapter implementing `ProviderAdapter` trait
2. **Rclone Orchestration**: All file operations execute through Rclone CLI
3. **Configuration per Account**: Each cloud account stores Rclone remote configuration name
4. **Capability Discovery**: Providers advertise supported operations at runtime

### Architecture Diagram

```
┌─────────────────────────────────────────────────────────┐
│                   CloudFusion API                      │
└─────────────────────────────────────────────────────────┘
                          │
                          ▼
        ┌───────────────────────────────────────┐
        │  Transfer/Copy Operations Coordinator │
        └───────────────────────────────────────┘
                          │
          ┌───────────────┼───────────────┐
          ▼               ▼               ▼
   ┌────────────┐  ┌────────────┐  ┌────────────┐
   │ GDriveAdap│  │ ODriveAdap│  │DropboxAdap │
   └────────────┘  └────────────┘  └────────────┘
          │               │               │
          └───────────────┼───────────────┘
                          ▼
                   ┌──────────┐
                   │ Rclone   │
                   │  CLI     │
                   └──────────┘
                          │
          ┌───────────────┼───────────────┐
          ▼               ▼               ▼
     Google Drive    OneDrive      Dropbox      WebDAV
```

### Justification

**Why Rclone over Direct API Integration?**

1. **Reduced Development Complexity**: 4 providers × OAuth2 flows = 8+ distinct integrations with Rclone's unified CLI interface
2. **Automatic Token Refresh**: Rclone handles provider-specific token refresh automatically
3. **Rate Limit Management**: Built-in retry and backoff logic for all providers
4. **Cross-Provider Operations**: Native support for cloud-to-cloud transfers without data transit through CloudFusion
5. **Community Maintenance**: Active project with regular provider updates
6. **Consistent Interface**: Single CLI command pattern across all providers

**Trade-offs:**

- **Binary Dependency**: Rclone must be installed on execution hosts (API server, workers, desktop)
- **Process Overhead**: Spawn overhead vs long-lived HTTP clients
- **Version Compatibility**: Must test against specific Rclone versions

### Implementation Details

#### Adapter Structure

```rust
pub struct GoogleDriveAdapter {
    config: GoogleDriveConfig,
}

pub struct OneDriveAdapter {
    config: OneDriveConfig,
}

// Each adapter wraps a Rclone remote name
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleDriveConfig {
    pub remote: String,          // e.g., "cloudfusion-gdrive-123"
    pub root_path: Option<String>, // Optional base path within Drive
}
```

#### Operation Execution

All operations execute as Rclone subprocess calls:

```rust
async fn list_files(&self, path: &str) -> Result<Vec<FileEntry>, CloudFusionError> {
    let remote_path = self.full_path(path);
    
    // Use rclone ljson for structured output
    let json_str = tokio::process::Command::new("rclone")
        .args(["ljson", &remote_path])
        .output()
        .await?;
    
    parse_list_output(&json_str.stdout)
}
```

#### Security Considerations

1. **Credential Isolation**: Each cloud account gets a unique Rclone remote name with encrypted credentials
2. **No Persistent Config**: Temporary Rclone configs generated per operation, never written to disk
3. **Path Validation**: Root path enforcement prevents access outside user's designated area
4. **Process Isolation**: Use `--transfers=1 --checkers=1` for sensitive operations

### Alternative Approaches Considered

#### 1. Direct OAuth2 HTTP Clients

**Pros:**
- No external binary dependency
- Full control over request timing
- Lower memory footprint

**Cons:**
- 4x OAuth2 flow implementations required
- Each provider API changes independently
- Rate limit handling per provider
- Longer time to market (estimated 3-4 months vs current implementation)

#### 2. Rclone RC HTTP Interface

**Pros:**
- No process spawning overhead
- Persistent connection pool

**Cons:**
- **Security Risk**: Exposes control interface over network
- Complex authentication setup
- Version compatibility issues across deployments
- Violates security principle of never exposing Rclone RC publicly

#### 3. Provider-Specific Rust Crates

**Pros:**
- Idiomatic Rust APIs
- Strong typing

**Cons:**
- Fragmented ecosystem (multiple competing crates per provider)
- Limited feature parity across providers
- Active maintenance uncertain for each crate
- OAuth state management still required

### Security Implications

1. **Credential Encryption**: Provider credentials stored encrypted in database using AES-256-GCM vault
2. **Ephemeral Configs**: Rclone configs generated in-memory, never persisted
3. **Path Traversal Prevention**: Root path validation before all operations
4. **Process Timeout**: All Rclone commands have 1-hour timeout to prevent hung processes

### Testing Strategy

1. **Unit Tests**: Adapter construction and path building
2. **Integration Tests**: Against Rclone's test server (rclonerc)
3. **Provider Sandbox**: Use each provider's developer sandbox accounts
4. **Mock Provider**: Create fake remote for smoke testing without live API calls

### Migration Path

**Phase 1 (Current)**: Rclone CLI orchestration - fully functional
**Phase 2 (Future)**: Rclone RC HTTP interface behind internal network only (optional optimization)
**Phase 3 (Long-term)**: Native Rust client for high-volume S3-compatible providers where Rclone is insufficient

## Decisions Made

1. ✅ Use Rclone CLI as primary execution engine for all provider operations
2. ✅ Each cloud account gets unique Rclone remote configuration name
3. ✅ All Rclone commands spawn as async processes via `tokio::process::Command`
4. ✅ JSON output parsing (`rclone ljson`) for consistent file metadata extraction
5. ✅ Root path enforcement per account to prevent cross-account access

## Consequences

**Positive:**
- All four providers (GDrive, OneDrive, Dropbox, WebDAV) now have complete implementations
- Single code path for all provider operations reduces bugs and maintenance
- New providers can be added by configuring Rclone remote only
- Cloud-to-cloud transfers work without data transit through CloudFusion servers

**Negative:**
- Deployment requires Rclone binary on all execution hosts
- Must version control Rclone deployment alongside application
- Process spawning adds ~50ms latency per operation vs HTTP client
- Error messages in stderr may not always be user-friendly

## References

- Rclone Documentation: https://rclone.org/docs/
- Rclone GitHub: https://github.com/rclone/rclone
- OAuth2 Flow Comparison: Each provider has distinct redirect and token endpoint patterns
- Security Best Practices: Never expose Rclone RC publicly (network-only interface)

## Date

November 23, 2026
