---
title: /resume
description: Recover previous session state
usage: /resume [session-id]
---

# /resume - Recover Previous Session State

**Purpose:** Reconstruct project context and identify exact continuation point from saved memory.

**When to Use:**
- Starting a new AI session after a break
- After computer restart or VS Code reopen
- When switching between different AI models/providers
- Every time you begin work on the project (recommended)

---

## What This Command Does

1. **Reads project instructions and memory files** - All 8 core memory documents
2. **Inspects actual codebase** - Verifies saved state matches source code
3. **Checks Git status and recent changes** - Identifies uncommitted work
4. **Verifies last completed task** - Confirms evidence of completion
5. **Identifies exact next task** - Clear continuation point with dependencies
6. **Identifies unresolved problems** - Blockers, warnings, information items
7. **Presents concise recovery report** - Structured summary for immediate action

---

## Recovery Workflow

### Step 1: Memory Reading (Automatic)
Reads these files in order:
1. `AGENTS.md` - Session instructions and rules
2. `project-memory/RESUME_CONTEXT.md` - Concise handoff document
3. `project-memory/CURRENT_STATUS.md` - Current state and stopping point
4. `project-memory/NEXT_TASKS.md` - Prioritized next actions
5. `project-memory/PROJECT_OVERVIEW.md` - Project fundamentals
6. `project-memory/TECHNICAL_DECISIONS.md` - Relevant technical decisions

### Step 2: Codebase Verification (Automatic)
- Checks Git status if repository initialized
- Compares file timestamps with memory records
- Verifies claimed completed tasks exist in source code
- Identifies discrepancies between saved state and actual code

### Step 3: Continuation Planning (Automatic)
- Lists immediate next task with full details
- Documents any blockers or prerequisites
- Provides commands needed for verification
- Outlines expected effort and dependencies

---

## Optional Arguments

- `[session-id]` - Specific session to resume from (defaults to most recent)
- `--brief` - Minimal output, just the next task
- `--full` - Comprehensive analysis including all memory files

---

## Expected Output

```markdown
## Project Recovery Report

### Current State Summary
- **Project Phase:** [Phase name]
- **Last Verified Task:** [Task ID and description]
- **Completion Status:** X% complete (Y of Z tasks verified)

### Memory vs Codebase Verification
✅ Saved state matches source code  
⚠️  Discrepancy: [description if any]

### Immediate Next Task
**[Task Name]** ([Priority])
- **Description:** [One-sentence summary]
- **Files to modify:** [List of files]
- **Dependencies:** [What must be complete first]
- **Estimated effort:** [Time estimate]

### Blockers & Prerequisites
1. [Blocker 1 or prerequisite]
2. [Blocker 2 or prerequisite]

### Commands to Verify State
```bash
[Command 1]
[Command 2]
```

### Ready to Proceed?
Reply with:
- `CONTINUE` - Begin work on next task
- `REVIEW` - See full memory analysis
- `PRIORITY` - Adjust task priorities
```

---

## Best Practices

- **Run at session start** - Before any implementation begins
- **Verify before proceeding** - Don't trust memory without code verification
- **Report discrepancies** - If memory differs from actual code, document why
- **Don't restart unnecessarily** - Only start new phases if work is actually complete

---

## Constraints

- NEVER assumes conversation history is source of truth
- Treats ACTUAL CODE as evidence over saved memory when they disagree
- NEVER repeats completed work unnecessarily
- Asks before making assumptions on missing architectural decisions
