---
title: /plan
description: Plan next development task
usage: /plan [task-name] | /plan --new [feature]
---

# /plan - Plan Next Development Task

**Purpose:** Create detailed implementation plan for upcoming work before starting development.

**When to Use:**
- Before beginning any significant task
- When proposing new features or changes
- Before committing to effort estimates
- When multiple approaches are possible

---

## What This Command Does

Creates a structured planning document containing:

1. **Objective** - Clear statement of what this work accomplishes
2. **Required files** - All files to be created, modified, deleted
3. **Implementation steps** - Step-by-step execution plan
4. **Dependencies** - Prerequisites that must be complete first
5. **Risks** - Potential problems and mitigation strategies
6. **Testing strategy** - How to verify the work is correct
7. **Expected result** - Definition of "done" for this plan

---

## Example Output Format

```markdown
## Plan: [Task Name]

### Objective
[Clear one-sentence description of what this work achieves]

### Scope
✅ **In scope:**
- [ ] Subtask 1
- [ ] Subtask 2
- [ ] Subtask 3

❌ **Out of scope:**
- [ ] Item explicitly excluded from this plan

### Required Files
| Action | File Path | Purpose |
|--------|-----------|---------|
| Create | `backend/src/routes/files.rs` | New file routes module |
| Modify | `backend/Cargo.toml` | Add dependency xyz |
| Create | `docs/api/files-endpoints.md` | Document new API surface |

### Implementation Steps

#### Step 1: [Preparation] (5 min)
- [Action 1]
- [Action 2]
- Verification: `command to run`

#### Step 2: [Core implementation] (30 min)
- [Implementation detail 1]
- [Implementation detail 2]
- Verification: cargo check passes

#### Step 3: [Testing] (15 min)
- [Test case 1]
- [Test case 2]
- Expected result: all tests pass

### Dependencies
| Dependency | Status | Required By |
|------------|--------|-------------|
| Backend scaffolding | ✅ Complete | This task |
| Database migrations | ⏳ Pending | Subtask 2.3 |
| Owner approval | ⏳ Waiting | All steps |

### Risks & Mitigations
| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| [Risk description] | Medium | High | [Mitigation strategy] |

### Testing Strategy
**Unit tests:**
- `cargo test --package backend --lib routes::files`

**Integration tests:**
- Manual verification: `curl http://localhost:3000/api/v1/files/test`

**Success criteria:**
- All tests pass ✓
- No compilation warnings ✓
- API responds correctly ✓

### Expected Result (Definition of Done)
- [ ] Files created/modified as specified
- [ ] Compiles without errors
- [ ] Tests passing
- [ ] Documentation updated
- [ ] Memory files synchronized
- [ ] Owner approval obtained

---

**Plan created:** [Timestamp]  
**Estimated total effort:** 50 minutes  
**Approve?** Reply `APPROVED` to proceed, `MODIFY` for changes, or ask questions.
```

---

## Example Usage

```bash
# Plan specific task by name
/plan Implement file listing endpoint

# Create new feature plan from scratch
/plan --new virtual drive cache system

# Review existing plan for task
/plan Task 3: Cloud accounts vertical slice
```

---

## Planning Principles

1. **Always plan before implementing** - Never start work without written plan
2. **Be specific about file changes** - List every file created, modified, deleted
3. **Include verification steps** - Commands to run at each milestone
4. **Document risks explicitly** - Don't assume they're obvious
5. **Define "done" clearly** - No ambiguity about completion criteria

---

## Constraints

- Does NOT implement code during planning phase
- Does NOT commit to effort without analysis
- Requests approval before starting implementation
- Never assumes requirements; asks clarification questions when needed
