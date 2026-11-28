# AGENTS.md — KVX operating instructions

**Project:** KVX — Compute Control Center & Unified Session Monitoring  
**Working directory:** repository root  
**Phase:** 0 documentation complete; awaiting owner approval before implementation

## Mission

Follow Phase 0 docs under `docs/phase0/`. Prioritize **KVX_COMPUTE_CONTROL_CENTER.md**. Preserve **KVX Launcher** as an independent component. Never claim provider integrations are approved without evidence. Never present estimated timeouts as exact.

## Hard boundaries (Phase 0)

DO NOT:

- Start implementation unless owner explicitly approves Phase 1+
- Create cloud resources, deploy services, or install packages
- Modify Strata, Docker, Nextcloud, or Immich
- Request real provider credentials
- Enable billing or mandatory paid services
- Remove or absorb the KVX Launcher architecture
- Pool Kaggle and Colab GPUs/memory
- Scrape private/unofficial provider APIs for expiration
- Invent exact provider expiration times

DO:

- Keep documents consistent (four status axes; timeout confidence; zero-cost)
- Update continuity files after meaningful progress
- Mark provider features verified | conditional | unsupported | unverified from evidence

## Document map

See `docs/phase0/INDEX.md`.

## Continuity commands

When the owner (or a session) issues these commands, follow the matching action:

| Command | Action |
|---|---|
| `/checkpoint` | Write a checkpoint: current phase, completed work, blockers, next steps → append/update `PROJECT_MEMORY.md` § Checkpoints; set CHANGELOG entry if files changed |
| `/resume` | Read `PROJECT_MEMORY.md` latest checkpoint and continue without re-asking settled questions |
| `/status` | Print concise status: phase, % of Phase 0 acceptance criteria, open questions count, last checkpoint id |
| `/plan` | Show current plan from ROADMAP.md + TASKS.md (pending/in progress); do not implement unless asked |
| `/handoff` | Write handoff notes: goal, done, not done, risks, exact next action → `PROJECT_MEMORY.md` § Handoff |

Do not modify global OpenCode configuration (`~/.config/opencode`, user-level opencode.json, etc.).

## Quality bar

- Prefer official provider citations in GPU_INFRASTRUCTURE_RESEARCH.md
- Distinguish observed vs inferred
- Keep `$0` constraints visible in any infra proposal
- After doc edits: re-check links and cross-document terms (EXPIRING_SOON, confidence levels, Launcher)

## Review gate

STOP after Phase 0 deliverables. Wait for explicit owner review and approval before implementation.
