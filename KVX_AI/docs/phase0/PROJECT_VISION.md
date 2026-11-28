# PROJECT_VISION

**Project:** KVX  
**Phase:** 0 (architecture & documentation)  
**Date:** 2026-11-14

## Vision

KVX is a zero-cost-oriented AI compute orchestration platform that lets a single owner launch, monitor, and route inference across temporary free-tier GPU notebook sessions (Kaggle, Google Colab) and generic Linux GPU hosts — without treating any provider as permanent infrastructure.

## Owner priority

**One dashboard. All sessions. Accurate status. Clear timeouts.**

The most important requirement is that the owner can monitor all connected Kaggle and Google Colab compute sessions from one place.

## What success looks like

1. Every registered session appears with provider, model, GPU, and live status.
2. Session status, worker status, model runtime, and API health are shown as **distinct** axes — never conflated.
3. Remaining time before expected expiration is visible with **confidence** (confirmed / estimated / unknown).
4. The owner always knows whether a deployment is available to the API gateway.
5. Automatic dashboard updates; in-dashboard notifications for timeout and health thresholds.
6. Historical timeline explains what happened to each session/deployment.
7. Infrastructure cost remains **$0 mandatory**.

## What KVX accepts

- Temporary sessions and provider time limits.
- Session expiration (KVX does not prevent it).
- Independent Kaggle and Colab environments (no GPU/memory pooling).
- Provider limits that change without notice.

## What KVX will not do

- Evade or bypass provider session limits.
- Artificially maintain sessions against provider policy.
- Disguise prohibited background workloads.
- Present estimated timeouts as exact provider expirations.
- Claim provider integrations are approved without evidence.
- Require paid monitoring services.

## Components (Phase 0)

| Component | Role |
|---|---|
| KVX Launcher | Independent session start/stop + worker injection |
| KVX Compute Control Center | Centralized monitoring, status, timeouts, health |
| KVX Worker Agent | Runs in notebook; heartbeats; reports runtime/API state |
| KVX API Gateway | Stable client API; routes only healthy eligible deployments |
| KVX Registries | Worker, Deployment, Model |
| KVX Monitoring / Notification | Probes, thresholds, alert acknowledgement |
| KVX Dashboard | Owner UI pages A–G (Overview → Notifications) |

## Design principles

1. Evidence over assumption (provider claims, status marks).
2. Observed vs inferred never blurred.
3. Outbound-first worker connectivity (no required inbound port on notebooks).
4. Isolated provider adapters.
5. Zero-cost discipline; billing stays off.
6. Launcher remains independent of CCC.

## Related

- [KVX_COMPUTE_CONTROL_CENTER.md](./KVX_COMPUTE_CONTROL_CENTER.md)
- [REQUIREMENTS.md](./REQUIREMENTS.md)
- [SYSTEM_ARCHITECTURE.md](./SYSTEM_ARCHITECTURE.md)
