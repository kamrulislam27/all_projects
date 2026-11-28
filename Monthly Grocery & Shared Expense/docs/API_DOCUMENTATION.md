# API_DOCUMENTATION.md

Base: Worker origin. All responses are JSON envelopes: `{"ok": true, "data": ...}` or `{"ok": false, "error": "..."}`.

Money: all amounts are **integer cents** (`amountCents` / stored `amount_minor`). Dates: `YYYY-MM-DD`. Months: `YYYY-MM` (validated; expenses' month is derived server-side from the date, never trusted from the client).

## Auth (role-based)
Endpoints ending in a session cookie carry a signed role (`admin` or `client`). Writes (POST/PUT/PATCH/DELETE) require admin rights: `ACCESS_TOKEN` bearer, Cloudflare Access identity, or the admin cookie. Clients (household-password cookie) may only GET — writes return 403.

Every endpoint except `/api/health` and `/api/auth/*` requires one of:
- `Authorization: Bearer <ACCESS_TOKEN>` — admin
- Cloudflare Access identity (`cf-access-authenticated-user`, via Access; optional allowlist `CF_ACCESS_ALLOWED_EMAILS`) — admin
- Session cookie from `/api/auth/login` (client, read-only) or `/api/auth/admin/login` (admin, full)

| Method | Path | Body | Response `data` |
|---|---|---|---|
| POST | `/api/auth/login` | `{password}` (one of `HOUSEHOLD_PASSWORDS`) | `{authenticated:true, role:"client"}` + cookie (401 bad password, 429 rate-limited, 501 not configured) |
| POST | `/api/auth/admin/login` | `{username, password}` (`ADMIN_USERNAME`/`ADMIN_PASSWORD`) | `{authenticated:true, role:"admin"}` + cookie |
| POST | `/api/auth/logout` | — | `{authenticated:false}` + cleared cookie |
| GET | `/api/auth/status` | — | `{authenticated, kind: "access"|"token"|"admin"|"client"|null, admin: boolean}` |

## Household / members / settings
| Method | Path | Notes | `data` |
|---|---|---|---|
| GET | `/api/household` | | `{household:{id,name,currency}, members, settings}` |
| GET | `/api/members` | | `{members:[{id,name,active}]}` |
| PUT | `/api/members/:id` | `{name?, active?}` (name ≤80 chars, non-empty) | `{member}` — renaming never changes IDs or history; last active member cannot be deactivated (400) |
| GET | `/api/settings` | | `{settings:{currency,householdName,accountingPeriod,appConfig}}` |
| PUT | `/api/settings` | `{currency?, householdName?, accountingPeriod?, appConfig?}` (at least one) | `{settings}` |

## Expenses (no Paid By — never member-linked)
| Method | Path | Body | `data` |
|---|---|---|---|
| GET | `/api/expenses?month=YYYY-MM` | — (month optional) | `{expenses:[{id,date,month,item,quantity,amountCents,purchasedFrom,category,notes,createdAt}]}` |
| POST | `/api/expenses` | `{date,item,quantity>0,amountCents≥0,purchasedFrom,category?,notes?}` | `{expense}` (201) |
| PUT | `/api/expenses/:id` | same body | `{expense}` (404 unknown) |
| DELETE | `/api/expenses/:id` | — | `{deleted:id}` (404 unknown) |

Create/update/delete also deletes that month's **pending** settlements; completed ones are preserved.

## Payments (separate from expenses)
| Method | Path | Body | `data` |
|---|---|---|---|
| GET | `/api/payments?month=YYYY-MM` | — | `{payments:[{id,date,month,memberId,amountCents,method,notes,createdAt}]}` |
| POST | `/api/payments` | `{date,memberId,amountCents>0,method?,notes?}` | `{payment}` (201; 400 unknown member) |
| PUT | `/api/payments/:id` | same body | `{payment}` |
| DELETE | `/api/payments/:id` | — | `{deleted:id}` |

Also invalidates pending settlements for affected month(s).

## Dashboard
GET `/api/dashboard?month=YYYY-MM` (month required):
```json
{
  "month": "2026-11",
  "totalExpensesCents": 100000,
  "fairSharesCents": [33334, 33333, 33333],
  "totalPaymentsCents": 60000,
  "remainingCents": 40000,
  "balances": [{"memberId","name","paidCents","shareCents","balanceCents"}],
  "transfers": [{"fromMemberId","toMemberId","amountCents"}],
  "balanced": false,
  "pendingSettlements": 0
}
```
`transfers` are suggestions computed on effective balances (raw balances minus completed settlement transfers). Excess contributions are derivable as `totalPaymentsCents − totalExpensesCents` when positive; `remainingCents` never negative.

## Settlements
| Method | Path | Body | `data` |
|---|---|---|---|
| GET | `/api/settlements?month=YYYY-MM` | — | `{settlements:[{id,month,fromMemberId,toMemberId,amountCents,status,settlementDate}]}` |
| POST | `/api/settlements` | `{month,fromMemberId,toMemberId,amountCents>0,status?("pending"|"completed"),settlementDate?}` | `{settlement}` (201; 400 self-transfer/unknown member) |
| PATCH | `/api/settlements/:id` | `{status:"completed"|"pending", settlementDate?}` | `{settlement}` — completed sets a date; undo (pending) clears it |
| DELETE | `/api/settlements/:id` | — | `{deleted:id}` |

Settlements never affect expense/payment totals.

## Analytics
| Method | Path | `data` |
|---|---|---|
| GET | `/api/analytics/shops?month=YYYY-MM` (month optional = all time) | `{month, shops:[{name,count,amountCents}], topShop}` |
| GET | `/api/analytics/history?year=YYYY` (required) | `{year, members, settings, expenses, payments, settlements}` |

## Month state & backup/migration
| Method | Path | Notes |
|---|---|---|
| GET | `/api/month?month=YYYY-MM` | single round-trip: `{month, members, settings, expenses, payments, settlements}` (frontend fetches this) |
| GET | `/api/export?month=YYYY-MM` (optional) | all household records for backup |
| POST | `/api/import` | `{members?, expenses?, payments?, settlements?}` — payments/settlements resolve members by `memberId` or `memberName` (case-insensitive); unknown reference → 400; returns `{imported:{members,expenses,payments,settlements}}` (201) |

## Status codes
400 validation · 401 missing/bad credentials · 403 cross-origin cookie write · 404 unknown record · 429 login rate limit · 500 DB/server (sanitized message).
