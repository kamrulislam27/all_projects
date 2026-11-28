# CloudFusion Frontend

**Framework:** React + TypeScript + Vite + Tailwind CSS  
**Status:** Empty scaffold (ready for setup)  

---

## Installation & Setup

### Prerequisites
- Node.js 20+ and npm installed
- Git initialized in project root

### Install Dependencies
```bash
npm install
```

### Development
```bash
# Start Vite dev server with hot reload
npm run dev

# Test suite
npm test

# Type checking
npm run typecheck

# Production build
npm run build

# Preview production build
npm run preview
```

---

## Project Structure (To Be Created)

```
frontend/
├── src/
│   ├── components/     # Reusable UI components
│   ├── hooks/          # React custom hooks (TanStack Query)
│   ├── api/            # API client setup (axios/fetch)
│   │   └── client.ts   # Axios or fetch client configuration
│   ├── types/          # TypeScript API type definitions
│   ├── pages/          # Route-level page components
│   │   ├── Dashboard.tsx
│   │   ├── Files.tsx
│   │   ├── Accounts.tsx
│   │   └── ... (12 pages total)
│   ├── App.tsx         # Main app component + React Router
│   ├── main.tsx        # Entry point
│   └── index.css       # Tailwind imports
├── vite.config.ts      # Vite configuration
├── tsconfig.json       # TypeScript configuration
├── tailwind.config.js  # Tailwind configuration
├── package.json        # Dependencies and scripts
└── README.md           # This file
```

---

## Dependencies (Planned)

| Package | Purpose | Version |
|---------|---------|---------|
| `@tanstack/react-query` | Server-state management | Latest |
| `react-router-dom` | Client-side routing | Latest |
| `recharts` | Charts and analytics | Latest |
| `tailwindcss` | Utility-first CSS | Latest |
| `vite` | Build tool | Latest |
| `typescript` | Type checking | Latest |
| `axios` (or native fetch) | HTTP client | TBD |

---

## API Integration Contract

Frontend communicates with backend via REST API at `http://localhost:3000/api/v1/...`.

### Authentication Flow
1. User submits credentials to `POST /api/v1/auth/login`
2. Backend returns JWT token and session metadata
3. Frontend stores token (HTTP-only cookie or localStorage)
4. All subsequent requests include `Authorization: Bearer <token>` header
5. Token expires after 24 hours (configurable); refresh flow TBD

### Error Handling
All API errors return consistent format:
```json
{
  "error": {
    "code": "ERROR_CODE",
    "message": "Human-readable error",
    "details": {} // Optional validation errors, resource info
  }
}
```

Frontend displays user-friendly messages while logging detailed errors for debugging.

---

## Development Workflow

1. Define API endpoint contract in `src/api/types/` (TypeScript interfaces)
2. Create TanStack Query hook in `src/hooks/use<Feature>.ts`
3. Implement page component using hook
4. Add routing in `App.tsx`
5. Test via dev server at `http://localhost:5173`

---

## Notes for New Sessions

- **No Git commits** without owner approval (see AGENTS.md)
- **Never commit** `.env` files or secrets
- **Verify API contracts** match backend implementation before coding
- **Run typecheck** after all changes: `npm run typecheck`

---

*This README is maintained by the memory system. Update when dependencies or setup procedures change.*
