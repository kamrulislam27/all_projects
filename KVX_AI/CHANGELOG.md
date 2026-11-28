# CHANGELOG.md — KVX

Format: ISO date + summary.

## 2026-11-14

### Changed — Phase 0 micro-update (documentation only)

- **OPEN_QUESTIONS.md:** Q-01 options aligned with recommendation (options **5** · 10 · 20 · 50 · other; rec: start at **5**).
- **FINAL_PHASE_0_REVIEW_REPORT.md §G:** full outstanding ID list Q-01..Q-24; **Q-17** and **Q-24** explicit; all owner approvals verified **PENDING**.
- **PHASE_0_ACCEPTANCE_CRITERIA.md §G:** same complete ID list for consistency.
- **No implementation.** Links re-checked OK.

---

### Added — Phase 0 correction pass (C-01..C-13) + final review report

**New file:**

- `docs/phase0/FINAL_PHASE_0_REVIEW_REPORT.md` (sections A–G; owner review packet)

**Updated `docs/phase0/` files:**

| File | Corrections |
|---|---|
| SECURITY_AND_PRIVACY.md | C-01..C-03 rewrite (secrets, keys, revocation window, heartbeat signing proposal) |
| KVX_COMPUTE_CONTROL_CENTER.md | C-04..C-09, C-13: §4 two-field status, §9A lifecycle/expiry, §11 networking options, §12.4 degraded mode, timestamps, security table, open items |
| SYSTEM_ARCHITECTURE.md | C-04 §9.1, C-07 §9A, C-10 typo `decompute`→`terminate`, C-01 secrets row, C-09 timestamps |
| REQUIREMENTS.md | C-04 FR-CCC-18, C-07 FR-CCC-19, C-08 generic Linux, C-09 FR-CCC-20, C-06 FR-CCC-21, C-01 FR-CCC-22, C-03 FR-CCC-23, C-05 NFR-06, C-11 NFR-08 |
| ZERO_COST_ANALYSIS.md | C-06 §10 degraded mode, C-11 §0 financial policy + §11 optional paid |
| RISKS_AND_LIMITATIONS.md | C-05 evidence labels, C-06 failure taxonomy / stale-as-unsafe |
| GPU_INFRASTRUCTURE_RESEARCH.md | C-05 legend + independent Kaggle vs Colab serving evaluation |
| PHASE_0_ACCEPTANCE_CRITERIA.md | C-12 rewrite with `[x]`/`[ ]`/`[!]` |
| OPEN_QUESTIONS.md | Restructure: status/options/recommendation/owner-approval; Q-01..Q-17 preserved; Q-18..Q-24 added |
| INDEX.md | Status + link to final report |

**Continuity:**

- PROJECT_MEMORY.md → CP-2026-11-14-02  
- TASKS.md → correction tasks done; review pending  
- CHANGELOG.md → this entry  
- ROADMAP.md → gate unchanged (owner approval required)  

**Verification:** relative links in `docs/phase0/*.md` resolve; no `decompute` left in body text; cross-terms checked (four axes, evidence labels, lifecycle vs expiry, monitoring_ok vs inference_routable, zero-cost/billing, Launcher).

**Process:** Documentation only. Implementation **unauthorized**. STOP for owner review.

---

### Added — Phase 0 documentation suite (initial)

Repository was empty at start; created full Phase 0 set per Compute Control Center specification.

**New `docs/phase0/` files:**

1. INDEX.md  
2. KVX_COMPUTE_CONTROL_CENTER.md  
3. PROJECT_VISION.md  
4. REQUIREMENTS.md  
5. SYSTEM_ARCHITECTURE.md  
6. ZERO_COST_ANALYSIS.md  
7. FEASIBILITY_STUDY.md  
8. GPU_INFRASTRUCTURE_RESEARCH.md  
9. TECHNOLOGY_STACK_COMPARISON.md  
10. SECURITY_AND_PRIVACY.md  
11. RISKS_AND_LIMITATIONS.md  
12. DEVELOPMENT_ROADMAP.md  
13. PHASE_0_ACCEPTANCE_CRITERIA.md  
14. OPEN_QUESTIONS.md  

**New root continuity files:**

- AGENTS.md  
- PROJECT_MEMORY.md  
- ROADMAP.md  
- TASKS.md  
- CHANGELOG.md  

**Substantive decisions (initial):**

- Compute Control Center as centralized monitoring plane; KVX Launcher remains independent  
- Unified session model + four non-interchangeable status axes  
- Timeout confidence confirmed/estimated/unknown; no invented exact expiry  
- Outbound-first worker heartbeat protocol  
- Dashboard pages A–G; in-dashboard notifications; thresholds 60/30/15  
- Gateway session≠model availability; no silent substitution  
- Evidence marks: none verified for authoritative expiration  
- $0 Cloudflare-oriented stack analysis; billing stays off  

**Process:** Documentation only. STOP for owner review before implementation.

---

*Prepend newer entries above this line.*
