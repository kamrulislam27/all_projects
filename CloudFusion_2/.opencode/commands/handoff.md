---
title: /handoff
description: Prepare project for new AI session
usage: /handoff [destination-file] | /handoff --optimized
---

# /handoff - Prepare Project for New AI Session

**Purpose:** Create optimized handoff document enabling seamless continuation in a completely new AI session (different model, provider, or context window).

**When to Use:**
- Before switching to a different AI model/provider
- When project has complex state that needs preservation
- Preparing documentation for team collaboration
- Creating backup context independent of conversation history

---

## What This Command Does

1. **Performs complete checkpoint** - Ensures all memory files are current and verified
2. **Creates optimized RESUME_CONTEXT.md** - Concise handoff document with all essential information
3. **Includes precise next development action** - Unambiguous continuation point
4. **Summarizes important context:**
   - Project architecture overview (2-3 sentences)
   - Current development state and last completed operation
   - Critical technical decisions made
   - Active blockers and their mitigations
   - Files to inspect immediately on resume
5. **Optimizes for brevity** - Removes conversational fluff, keeps only essential facts

---

## Handoff Document Structure

```markdown
# CloudFusion Session Handoff

**Handoff ID:** [timestamp]-[session-id]  
**From:** [Original session context]  
**To:** [New session model/provider]  

## Project Summary (Read This First)
[2-3 sentences: what the project does, current architecture, why it matters]

## Critical Context (Do Not Skip)
- **Current Phase:** [Phase name and completion %]
- **Last Completed Task:** [Exact task ID + description + verification evidence]
- **Immediate Next Action:** [Step-by-step instructions for first thing to do]
- **Active Blockers:** [N issues preventing progress + workarounds]

## Architecture Brief
- **Stack:** Rust/Axum/SQLite/React/Tailwind/Tauri 2/Rclone/WinFsp
- **Layout:** `frontend/` (UI), `backend/` (API) + memory system in `project-memory/`
- **Key Decisions:** [Link to TECHNICAL_DECISIONS.md]
- **Constraints:** No secrets in Git, owner approval required for implementation

## Current State Verification
✅ **Memory files:** All 8 core documents synchronized  
⚠️ **Code verification:** [Status of code vs. memory comparison]  
🔴 **Blockers:** CI-001 through CI-004 (see KNOWN_ISSUES.md)  

## Files to Inspect Immediately on Resume
1. `AGENTS.md` - Session rules and approval requirements
2. `project-memory/RESUME_CONTEXT.md` - This handoff document
3. `project-memory/CURRENT_STATUS.md` - Current state details
4. `backend/` or `frontend/` - Source code context as needed

## Commands to Resume Work
```bash
# Read project setup and continue from last point
Read AGENTS.md
Read project-memory/RESUME_CONTEXT.md  
Read project-memory/CURRENT_STATUS.md
cd backend && cargo check  # Verify backend state
```

## Approval Required Before Continuing
- **Task:** [Name of next task]
- **Owner confirmation:** Required (see AGENTS.md Section A9)
- **Prerequisites:** [Any tasks that must complete first]

## Session Continuity Guarantee
This handoff ensures the new session can:
1. Understand exact project state without reviewing full conversation history
2. Identify verified completed work vs. assumptions
3. Know precisely what to do next with all dependencies listed
4. Respect architectural constraints and approval workflow

**Handoff complete.** New session should read AGENTS.md first, then RESUME_CONTEXT.md.
```

---

## Example Usage

```bash
# Standard handoff (creates optimized RESUME_CONTEXT.md)
/handoff

# Save to custom destination file
/handoff backup_context_2026-11-26.md

# Optimized for minimal token usage
/handoff --optimized
```

---

## Handoff Best Practices

1. **Always create handoff before switching contexts** - Don't rely on conversation history
2. **Verify all memory files synchronized** - Checkpoint first if unsure of state
3. **Be precise about next action** - Include commands to run, files to check
4. **Document active blockers clearly** - New session must know what's blocked
5. **Keep architecture brief accurate** - Ensure tech stack and decisions are current

---

## When Handoff Is Essential

- Switching AI models (e.g., qwen3.5 → different model)
- Changing providers (local → cloud API, or vice versa)
- Context window limits approaching
- Preparing for team handoff to another developer
- Long-term project preservation (weeks/months between sessions)

---

## Constraints

- Does NOT modify application code
- Does NOT assume state without memory file verification
- Does NOT include secrets or sensitive information in handoff documents
- Maintains all approval workflow constraints from AGENTS.md
