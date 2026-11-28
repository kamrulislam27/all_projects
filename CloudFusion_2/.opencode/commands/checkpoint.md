---
title: /checkpoint
description: Save complete project progress
usage: /checkpoint [message]
---

# /checkpoint - Save Complete Project Progress

**Purpose:** Save complete project progress to memory files and verify file system state.

**When to Use:** 
- Before ending a development session
- After completing any meaningful task
- When restarting after a break
- Manually whenever you want to ensure no work is lost

---

## What This Command Does

1. **Inspects actual source changes** - Checks Git status and file timestamps
2. **Reviews completed vs unfinished work** - Compares saved memory with current state
3. **Updates all relevant memory files:**
   - `project-memory/CURRENT_STATUS.md` - Current project stage and stopping point
   - `project-memory/COMPLETED_TASKS.md` - Verified completed tasks log
   - `project-memory/NEXT_TASKS.md` - Immediate next actions
   - `project-memory/DEVELOPMENT_LOG.md` - Session development record
   - `project-memory/RESUME_CONTEXT.md` - Concise handoff document
   - `project-memory/TECHNICAL_DECISIONS.md` - Any new technical decisions
   - `project-memory/KNOWN_ISSUES.md` - New or resolved issues
4. **Records exact next operation** - Clear description of what to do next
5. **Verifies files were saved** - Confirms all memory updates persisted

---

## Optional Arguments

- `[message]` - Custom message describing checkpoint purpose (e.g., `/checkpoint Before backend implementation`)

---

## Expected Output

Command will return:
1. **Status summary** - Current project phase and verified completion percentage
2. **Files changed this session** - List of files created, modified, deleted
3. **Git status** - Uncommitted changes summary (if repository initialized)
4. **Verified completed** - Tasks verified as complete with evidence
5. **Unfinished work** - Partially completed items still pending
6. **Next operation** - Clear instruction for continuation
7. **Memory sync confirmation** - All files updated successfully message

---

## Example Usage

```bash
# Standard checkpoint after completing a task
/checkpoint

# Checkpoint with descriptive message
/checkpoint After implementing health endpoint verification

# Quick checkpoint (minimal output)
/checkpoint --brief
```

---

## Best Practices

- **Run automatically** at end of each session, not just when requested
- **Include evidence** for completed tasks (file paths, test results)
- **Be specific** about what's complete vs in-progress
- **Don't claim automatic saving** unless files were actually updated
- **Keep messages concise** but informative

---

## Constraints

- Does NOT modify application code just to create checkpoint
- Does NOT commit to Git without explicit authorization
- Does NOT assume completion of unverified work
- Does NOT overwrite user changes manually made
