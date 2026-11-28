# Kiri Runtime Verification Guide

**Date:** November 23, 2026  
**Purpose:** Verify Kiri container runtime compatibility before production deployment  
**Status:** Pending verification (not yet tested in current environment)

---

## Kiri Overview

Kiri is a lightweight container runtime that provides OCI-compatible container execution with Docker-like interface. Official documentation: https://docs.runkiri.com/

This guide documents verification steps for CloudFusion infrastructure deployment.

---

## Pre-Verification Checklist

Before running tests, ensure:
1. ✅ Kiri installed on development machine
2. ✅ User has permissions to run container commands
3. ✅ WSL 2 available (Windows environment requirement)
4. ✅ Sufficient disk space (~2GB for base images)
5. ✅ Network access to pull container images

---

## Verification Step 1: Install Kiri

### Windows Installation

```powershell
# Download and install Kiri (verify latest version at runkiri.com)
# Option A: MSI installer (recommended)
Start-Process "msiexec.exe" -ArgumentList "/i", "kiri-installer.msi", "/quiet" -Wait

# Option B: Chocolatey package manager
choco install kiri -y

# Verify installation
kiri --version
```

### Expected Output
```
kiri version 0.x.x
commit: abc123
```

---

## Verification Step 2: WSL 2 Integration

Kiri requires WSL 2 on Windows. Verify configuration:

```powershell
# Check WSL 2 status
wsl --list --verbose

# Output should show Ubuntu or similar distro with VERSION 2
# NAME            STATE           VERSION
# Ubuntu          Running         2

# If not running WSL 2, update default version:
wsl --set-default-version 2
```

---

## Verification Step 3: Image Pulling Test

Verify Kiri can pull OCI images from Docker Hub:

```powershell
# Pull a small test image
kiri pull alpine:latest

# Verify image exists
kiri images

# Expected output includes:
# REPOSITORY    TAG       IMAGE ID       CREATED        SIZE
# alpine        latest    abc123def456   2 weeks ago    7.89MB
```

---

## Verification Step 4: Container Execution Test

Test basic container execution:

```powershell
# Run a simple command in a container
kiri run --rm alpine echo "Hello from Kiri"

# Expected output:
# Hello from Kiri
```

---

## Verification Step 5: Networking Test

Verify container networking works:

```powershell
# Create a test network
kiri network create cloudfusion-test

# Run two containers and verify they can communicate
kiri run --rm --network=cloudfusion-test --name=container-a alpine ping -c 1 container-b

# Verify bridge networking for external access
kiri run --rm -p 8080:80 nginx:alpine
# Should expose port 8080 on host, accessible at http://localhost:8080
```

---

## Verification Step 6: Volume Mounting Test

Verify bind mounts work correctly:

```powershell
# Create a test directory with content
New-Item -ItemType Directory -Path "C:\kiri-test-volume" -Force
Set-Content -Path "C:\kiri-test-volume\test.txt" -Value "Volume mount test"

# Mount into container and verify contents
kiri run --rm -v C:/kiri-test-volume:/data:ro alpine cat /data/test.txt

# Expected output:
# Volume mount test
```

---

## Verification Step 7: PostgreSQL Container Test

Test actual CloudFusion database container:

```dockerfile
# services/postgres.Dockerfile
FROM postgres:16-alpine
ENV POSTGRES_USER=cloudfusion
ENV POSTGRES_PASSWORD=password
ENV POSTGRES_DB=cloudfusion
COPY migrations/0001_initial_schema.sql /docker-entrypoint-initdb.d/

# Run container
kiri run --rm -d \
  --name cloudfusion-postgres \
  -p 5432:5432 \
  -v cloudfusion-pgdata:/var/lib/postgresql/data \
  -f services/postgres.Dockerfile

# Verify container started
kiri ps

# Connect and verify schema
kiri exec cloudfusion-postgres psql -U cloudfusion -d cloudfusion -c "SELECT tablename FROM pg_tables WHERE schemaname='public';"
```

---

## Verification Step 8: Redis Container Test

Test optional Redis caching layer:

```dockerfile
# services/redis.Dockerfile
FROM redis:7-alpine
REDIS_PORT=6379

# Run container
kiri run --rm -d \
  --name cloudfusion-redis \
  -p 6379:6379 \
  -f services/redis.Dockerfile

# Verify connectivity
kiri exec cloudfusion-redis redis-cli ping

# Expected output:
# PONG
```

---

## Verification Step 9: Build Container Test

Verify Kiri can build from Dockerfiles:

```powershell
# Create a simple Rust test Dockerfile
New-Item -ItemType Directory -Path "C:\kiri-build-test" -Force
Set-Content -Path "C:\kiri-build-test\Dockerfile" -Value @"
FROM rust:1.75-slim as builder
RUN echo "Build successful"

FROM alpine:latest
COPY --from=builder /dev/stdout /app/test.txt
CMD ["cat", "/app/test.txt"]
"@

# Build and run
cd C:\kiri-build-test
kiri build -t cloudfusion-test-image .
kiri run --rm cloudfusion-test-image

# Expected output:
# Build successful
```

---

## Verification Step 10: Compose Compatibility Test

Test if Kiri supports Compose files (verify against documentation):

```dockerfile
# docker-compose.yml for CloudFusion services
version: "3.8"
services:
  api-server:
    build: ./services/api-server
    ports:
      - "3000:3000"
    depends_on:
      - postgres
  
  postgres:
    build: ./services/postgres
    ports:
      - "5432:5432"
  
  redis:
    build: ./services/redis
    ports:
      - "6379:6379"

# Check if kiri supports compose (documentation required)
kiri compose version
```

**Note:** Compose support varies by Kiri version. Verify via official docs before relying on it.

---

## Verification Step 11: Resource Limits Test

Verify container resource constraints:

```powershell
# Run with CPU and memory limits
kiri run --rm --cpus=1 --memory=256m alpine sh -c "free -h"

# Expected output shows limited memory (~256MB)
```

---

## Verification Step 12: Restart Policy Test

Verify container restart policies work:

```powershell
# Run with always restart policy
kiri run --rm --restart=always alpine sleep 10

# After stopping or killing the process, verify it restarts
# (Requires background execution for full test)
```

---

## Kiri-Specific Considerations

### Limitations to Document

1. **Image Pull Speed:** May be slower than Docker Desktop on Windows
2. **WSL 2 Overhead:** Additional layer of containerization may impact performance
3. **Volume Mount Paths:** Must use WSL-compatible paths (C:/path not C:\path)
4. **Compose Support:** Verify specific version supports all required features
5. **BuildKit Compatibility:** May require specific flags for Rust builds

### Recommended Kiri Configuration

```yaml
# .kiri/config.yaml (if supported)
storage:
  driver: overlay2
  
log-driver:
  type: json-file
  options:
    max-size: "10m"
    max-file: "3"

security:
  seccomp-profile: default
```

---

## Production Readiness Assessment

### Kiri as Production Runtime

Based on verification results:

| Criteria | Required Status | Verification Result |
|----------|----------------|---------------------|
| Image pull reliability | ✅ Verified | ⏳ Pending testing |
| Network stability | ✅ Verified | ⏳ Pending testing |
| Volume persistence | ✅ Verified | ⏳ Pending testing |
| Restart policies | ✅ Verified | ⏳ Pending testing |
| Resource limits | ✅ Verified | ⏳ Pending testing |
| Health check support | ✅ Required | ⏳ Pending verification |
| Log aggregation | ✅ Required | ⏳ Pending verification |
| Compose compatibility | ⚠️ Preferred | ⏳ Pending verification |

### Decision Framework

**If all verifications pass:** Kiri suitable for production deployment  
**If critical features missing:** Consider alternative runtime or document fallback procedures  

---

## Next Steps After Verification

1. **Document Verified Commands:** Create `infrastructure/scripts/kiri-commands.md` with tested command patterns
2. **Create Compose Definitions:** Write production-ready docker-compose.yaml for all services
3. **Configure Health Checks:** Add OCI health check definitions to each service
4. **Set Up Monitoring:** Configure log aggregation and container metrics collection
5. **Test Failover Scenarios:** Simulate container failures and verify restart behavior

---

## Contact & Support

**Kiri Official Docs:** https://docs.runkiri.com/  
**Kiri GitHub:** https://github.com/libracoder/kiri  
**CloudFusion Maintainer:** Report Kiri-specific issues to project maintainers

---

*This guide should be updated after each verification step is completed.*
