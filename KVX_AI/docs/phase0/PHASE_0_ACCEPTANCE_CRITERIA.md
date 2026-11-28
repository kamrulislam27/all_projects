# PHASE_0_ACCEPTANCE_CRITERIA

**Date:** 2026-11-14 (correction pass: 2026-11-14)  
**Corrections:** C-12 (evidence marks; docs-only phase)

**Evidence marks (use only these):**

| Mark | Meaning |
|---|---|
| `[x]` | **Verified** — inspected in this session and true |
| `[ ]` | **Unverified** — not yet inspected / pending owner review |
| `[!]` | **Blocker** — required but not satisfied; Phase 0 cannot be accepted until cleared |

Phase 0 is a **documentation-only** phase. Acceptance does **not** require running code, cloud resources, provider sessions, credentials, or billing.

**Phase 0 is complete when every row is `[x]` (or an explicitly waived row) and no `[!]` remains.**

## A. Core document — KVX_COMPUTE_CONTROL_CENTER.md

| Mark | Criterion |
|---|---|
| [x] | File exists and covers objective and non-goals (no expiration prevention; independent providers) |
| [x] | Integrations with Dashboard, Core, Worker/Deployment/Model registries, Monitoring, Notification, Gateway |
| [x] | Launcher coexistence (not removed) |
| [x] | Unified session data model with optional/unknown fields + distinct timestamps (C-09) |
| [x] | Lifecycle states (10) + four non-interchangeable axes + separate expiry warning (C-07) |
| [x] | Historical 11-state list preserved as superseded history |
| [x] | Timeout monitoring with CONFIRMED/ESTIMATED/UNKNOWN + honesty rules + calculation base timestamp |
| [x] | Provider timeout evidence (Kaggle 12h max, Colab 12h max, no found expires_at API) |
| [x] | Worker heartbeat protocol (outbound-first, intervals, duplicates, auth, graceful stop) + heartbeats ≠ inference health |
| [x] | Dashboard pages A–G + all-provider sessions + lifecycle/expiry/inference-routable columns |
| [x] | Auto-refresh + notification thresholds |
| [x] | Session event timeline observed vs inferred |
| [x] | Provider adapter isolation + evidence labels (VERIFIED/CONDITIONAL/UNVERIFIED/BLOCKED) |
| [x] | Gateway session≠model availability + monitoring_ok vs inference_routable + fail-closed |
| [x] | Inference networking options A/B/C documented; routing disabled by default (C-04) |
| [x] | Degraded mode under quota exhaustion (C-06) §12.4 |
| [x] | Zero-cost summary |
| [x] | Security summary aligned with SECURITY_AND_PRIVACY (C-01/C-03) |
| [x] | Execution boundaries (no implementation this phase) |

## B. Required Phase 0 document set

| Mark | File |
|---|---|
| [x] | INDEX.md |
| [x] | PROJECT_VISION.md |
| [x] | REQUIREMENTS.md (incl. FR-CCC-18..23 corrections) |
| [x] | SYSTEM_ARCHITECTURE.md (§9.1 networking, §9A lifecycle/expiry, C-10 fix) |
| [x] | ZERO_COST_ANALYSIS.md (C-06, C-11) |
| [x] | FEASIBILITY_STUDY.md |
| [x] | GPU_INFRASTRUCTURE_RESEARCH.md (C-05 labels; Kaggle/Colab independent) |
| [x] | TECHNOLOGY_STACK_COMPARISON.md |
| [x] | SECURITY_AND_PRIVACY.md (C-01..C-03 rewrite) |
| [x] | RISKS_AND_LIMITATIONS.md (C-05, C-06) |
| [x] | DEVELOPMENT_ROADMAP.md |
| [x] | PHASE_0_ACCEPTANCE_CRITERIA.md (this file) |
| [x] | OPEN_QUESTIONS.md (restructured; Q-01..Q-17 preserved) |
| [x] | FINAL_PHASE_0_REVIEW_REPORT.md (sections A–G) |

## C. Continuity system

| Mark | Criterion |
|---|---|
| [x] | AGENTS.md (includes `/checkpoint` `/resume` `/status` `/plan` `/handoff`) |
| [x] | PROJECT_MEMORY.md (checkpoint + handoff updated after correction pass) |
| [x] | ROADMAP.md |
| [x] | TASKS.md |
| [x] | CHANGELOG.md |
| [x] | Global OpenCode config NOT modified |

## D. Consistency checks (C-13)

| Mark | Criterion |
|---|---|
| [x] | Launcher architecture preserved and described |
| [x] | Kaggle and Colab not pooled; independent policy evaluation for external inference |
| [x] | No claim of confirmed provider expiry without evidence |
| [x] | No claim of approved provider integration without evidence |
| [x] | Estimates never presented as exact; max durations labeled as maxima, not guarantees |
| [x] | Four status axes consistent across docs |
| [x] | Lifecycle vs expiry_warning separated (C-07) |
| [x] | monitoring_ok vs inference_routable (C-04) |
| [x] | Evidence labels VERIFIED/CONDITIONAL/UNVERIFIED/BLOCKED used consistently (C-05) |
| [x] | Zero-cost: billing not enabled; no mandatory paid service; optional paid labeled (C-11) |
| [x] | Secrets: no plaintext-in-D1 claim; KV not vault; revocation window not instantaneous (C-01/C-03) |
| [x] | Cross-links between CCC doc and related docs resolve |
| [x] | `decompute` typo fixed → `terminate` (C-10) |

## E. Process

| Mark | Criterion |
|---|---|
| [x] | Full file list of added/changed files recorded in final report |
| [x] | Architecture explanations delivered per original Phase 0 scope |
| [x] | Unresolved questions listed (OPEN_QUESTIONS + final report §F) |
| [x] | Checkpoint + handoff notes updated |
| [x] | **STOP — await explicit owner review/approval before implementation** |

## F. Explicit non-requirements for Phase 0 (by design — not blockers)

- Running code  
- Cloud resources  
- Real credentials / provider sessions  
- Package installs  
- Strata/Docker/Nextcloud/Immich changes  
- Global OpenCode config changes  

## G. Known open decisions (do not block doc acceptance; block Phase 1)

**Complete outstanding IDs (all owner approval = PENDING):** Q-01, Q-02, Q-03, Q-04, Q-05, Q-06, Q-07, Q-08, Q-09, Q-10, Q-11, Q-12, Q-13, Q-14, Q-15, Q-16, **Q-17**, Q-18, Q-19, Q-20, Q-21, Q-22, Q-23, **Q-24** — full tables in [OPEN_QUESTIONS.md](./OPEN_QUESTIONS.md); also listed in [FINAL_PHASE_0_REVIEW_REPORT.md](./FINAL_PHASE_0_REVIEW_REPORT.md) §G.1.

Highest-priority explicit IDs:

| ID | Decision |
|---|---|
| Q-02 / Q-18 | External inference policy + networking option (A/B/C) |
| Q-01 | Target concurrent session count (options **5** · 10 · 20 · 50 · other; rec: start at **5**) |
| Q-03 | EXPIRING_SOON gateway behavior |
| Q-04 | Event retention |
| Q-10 | SSE vs Durable Objects |
| Q-12 | Gateway client auth model |
| Q-13 | Launcher registration path |
| Q-14 | Billing stays disabled |
| **Q-17** | **First Phase 1 slice (generic Linux vs Kaggle vs both thin)** |
| **Q-24** | **Initial Phase 1 scope boundary (docs-only vs authorize Phase 1)** |
| (new) | Heartbeat signature algorithm (Ed25519 vs HMAC) = Q-19 |
| (new) | Revocation max propagation window = Q-20 |

## Owner acceptance

| Role | Action | Status |
|---|---|---|
| Owner | Review FINAL_PHASE_0_REVIEW_REPORT.md | **Pending** |
| Owner | Approve or reject Phase 0 | **Pending** |
| Owner | Authorize Phase 1+ implementation | **Not authorized** |
