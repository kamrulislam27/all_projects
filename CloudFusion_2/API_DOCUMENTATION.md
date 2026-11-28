# CloudFusion_2 - API Documentation v0.1.0

## Base URL
```
http://localhost:3000/api/v1
```

## Authentication
- No authentication required for current endpoints
- Token-based auth planned for future (JWT implementation)

---

## Health Endpoints

### 1. Basic Health Check
**Endpoint:** `GET /api/v1/health`

**Description:** Basic server health status check

**Request:**
```http
GET /api/v1/health HTTP/1.1
Host: localhost:3000
```

**Response (200 OK):**
```json
{
  "status": "ok",
  "version": "0.1.0",
  "timestamp": 1795711992
}
```

**Purpose:** Monitor server health in load balancers and monitoring systems

---

### 2. Detailed Health Check
**Endpoint:** `GET /api/v1/health/detailed`

**Description:** Comprehensive health status including database connectivity

**Request:**
```http
GET /api/v1/health/detailed HTTP/1.1
Host: localhost:3000
```

**Response (200 OK):**
```json
{
  "status": "ok",
  "version": "0.1.0",
  "timestamp": 1795711992,
  "services": {
    "database": "connected"
  }
}
```

**Service Status Values:**
- `"database": "connected"` - Database pool is active and responding
- `"database": "disconnected"` - Database connection failed

**Purpose:** Detailed health checks for production deployments, includes dependency status

---

## User Management Endpoints (In Development)

### 3. User Registration (Planned)
**Endpoint:** `POST /api/v1/users/register`

**Description:** Register a new user account

**Request Body:**
```json
{
  "email": "user@example.com",
  "password": "SecurePass123!",
  "first_name": "John",
  "last_name": "Doe"
}
```

**Validation Rules:**
- `email`: Required, valid email format, must be unique
- `password`: Required, minimum 8 characters (bcrypt hashing applied)
- `first_name`: Optional
- `last_name`: Optional

**Response (201 Created):**
```json
{
  "id": 1,
  "email": "user@example.com",
  "first_name": "John",
  "last_name": "Doe",
  "created_at": 1795711992
}
```

**Error Responses:**
- `400 Bad Request`: Invalid input, missing required fields
- `409 Conflict`: Email already registered
- `500 Internal Server Error`: Server-side error

**Status:** Implemented in code, pending compilation fix

---

### 4. User Login (Planned)
**Endpoint:** `POST /api/v1/users/login`

**Description:** Authenticate user and receive access token

**Request Body:**
```json
{
  "email": "user@example.com",
  "password": "SecurePass123!"
}
```

**Response (200 OK):**
```json
{
  "access_token": "cloudfusion_1_1795711992",
  "user": {
    "id": 1,
    "email": "user@example.com",
    "first_name": "John",
    "last_name": "Doe",
    "created_at": 1795711992,
    "last_login_at": 1795711992
  }
}
```

**Error Responses:**
- `400 Bad Request`: Invalid input
- `401 Unauthorized`: Wrong credentials or account inactive
- `500 Internal Server Error`: Server-side error

**Token Format:** `cloudfusion_{user_id}_{timestamp}` (UUID-based for demo)
- Will be replaced with JWT tokens in production version

**Status:** Implemented in code, pending compilation fix

---

### 5. Get User Profile (Planned)
**Endpoint:** `GET /api/v1/users/me`

**Description:** Retrieve current user profile information

**Request:**
```http
GET /api/v1/users/me HTTP/1.1
Host: localhost:3000
Authorization: Bearer {access_token}
```

**Response (200 OK):**
```json
{
  "id": 1,
  "email": "user@example.com",
  "first_name": "John",
  "last_name": "Doe",
  "created_at": 1795711992,
  "last_login_at": 1795711992
}
```

**Status:** Demo mode (returns first active user), pending compilation fix

---

## Workspace Management Endpoints (In Development)

### 6. Create Workspace (Planned)
**Endpoint:** `POST /api/v1/workspaces`

**Request Body:**
```json
{
  "name": "Engineering Team",
  "description": "Engineering workspace",
  "workspace_type": "organization"
}
```

**Response (201 Created):**
```json
{
  "id": 1,
  "name": "Engineering Team",
  "description": "Engineering workspace",
  "workspace_type": "organization",
  "owner_id": 1,
  "is_active": true,
  "created_at": 1795711992
}
```

**Status:** Implemented in code, pending compilation fix

---

### 7. List Workspaces (Planned)
**Endpoint:** `GET /api/v1/workspaces`

**Description:** Get all workspaces for current user

**Response (200 OK):**
```json
[
  {
    "id": 1,
    "name": "Engineering Team",
    "description": "Engineering workspace",
    "workspace_type": "organization",
    "owner_id": 1,
    "is_active": true,
    "created_at": 1795711992
  },
  {
    "id": 2,
    "name": "Personal Projects",
    "description": null,
    "workspace_type": "personal",
    "owner_id": 1,
    "is_active": true,
    "created_at": 1795712000
  }
]
```

**Status:** Implemented in code, pending compilation fix

---

## Error Response Format

All error responses follow this format:

```json
{
  "error": true,
  "message": "Descriptive error message",
  "status_code": 409
}
```

**Common HTTP Status Codes:**
- `200 OK`: Successful request
- `201 Created`: Resource successfully created
- `400 Bad Request`: Invalid input data
- `401 Unauthorized`: Authentication required or failed
- `403 Forbidden`: Insufficient permissions
- `404 Not Found`: Resource doesn't exist
- `409 Conflict`: Resource already exists (e.g., duplicate email)
- `500 Internal Server Error`: Unexpected server error

---

## Database Schema

### Users Table
| Column | Type | Description |
|--------|------|-------------|
| id | INTEGER | Primary key, auto-increment |
| email | TEXT | Unique, not null |
| password_hash | TEXT | Bcrypt hash (never raw password) |
| first_name | TEXT | Optional |
| last_name | TEXT | Optional |
| is_active | BOOLEAN | Default 1 (true) |
| created_at | DATETIME | Unix timestamp |
| updated_at | DATETIME | Unix timestamp |
| last_login_at | DATETIME | Unix timestamp (nullable) |

### Workspaces Table
| Column | Type | Description |
|--------|------|-------------|
| id | INTEGER | Primary key, auto-increment |
| name | TEXT | Not null |
| description | TEXT | Optional |
| workspace_type | TEXT | 'personal' or 'organization' |
| owner_id | INTEGER | Foreign key to users.id |
| is_active | BOOLEAN | Default 1 (true) |
| created_at | DATETIME | Unix timestamp |
| updated_at | DATETIME | Unix timestamp |

### Workspace Members Table
| Column | Type | Description |
|--------|------|-------------|
| id | INTEGER | Primary key, auto-increment |
| workspace_id | INTEGER | Foreign key to workspaces.id |
| user_id | INTEGER | Foreign key to users.id |
| role | TEXT | 'owner', 'admin', 'editor', or 'viewer' |
| joined_at | DATETIME | Unix timestamp |
| left_at | DATETIME | Unix timestamp (nullable) |

---

## Security Considerations

### Current Implementation:
- Passwords hashed with bcrypt (cost factor 12)
- No raw passwords stored anywhere
- Session tokens in memory only (demo mode)

### Planned Enhancements:
- JWT-based authentication
- Rate limiting on login attempts
- Account lockout after failed attempts
- Password reset flow
- Email verification
- MFA/2FA support

---

## Testing Examples

### Using cURL:

**Health Check:**
```bash
curl http://localhost:3000/api/v1/health/detailed
```

**Register User (when available):**
```bash
curl -X POST http://localhost:3000/api/v1/users/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "SecurePass123!",
    "first_name": "Test",
    "last_name": "User"
  }'
```

**Login (when available):**
```bash
curl -X POST http://localhost:3000/api/v1/users/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "SecurePass123!"
  }'
```

### Using PowerShell:

**Health Check:**
```powershell
Invoke-WebRequest http://localhost:3000/api/v1/health/detailed | Select StatusCode, Content
```

---

## Version History

### v0.1.0 (Current)
- Health check endpoints operational
- Database schema complete (19 tables)
- User authentication code written (pending compilation fix)
- Workspace management code written (pending compilation fix)

### Upcoming Versions
- **v0.2.0**: JWT authentication, user & workspace endpoints live
- **v0.3.0**: OAuth integration (Google Drive, OneDrive)
- **v0.4.0**: Desktop application (Tauri) with virtual drive support
- **v1.0.0**: Production-ready release

---

**Document Status:** Active  
**Last Updated:** 2026-11-27
