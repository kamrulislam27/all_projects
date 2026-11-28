---
title: /status
description: Report current project state
usage: /status [detailed|brief]
---

# /status - Report Current Project State

**Purpose:** Generate comprehensive status report of project progress, completed work, and blockers.

**When to Use:**
- Mid-session progress check
- Before making architectural decisions
- When reporting to stakeholders
- Quick overview of current state

---

## What This Command Does

Displays:
1. **Current phase** - Project development stage and completion percentage
2. **Completed work** - Verified tasks with evidence
3. **Active work** - Currently in-progress items
4. **Remaining work** - Pending tasks organized by priority
5. **Current blockers** - Issues preventing progress
6. **Next milestone** - Upcoming major deliverable

---

## Output Format

### Standard Output (Default)
```markdown
## CloudFusion Status Report

### 📊 Current Phase
**Phase:** [Name]  
**Progress:** [XX]% complete  
**Last Updated:** [Date]

### ✅ Completed (Verified)
- [ ] Task 1 - Description ✓
- [ ] Task 2 - Description ✓

### 🚧 In Progress
- [ ] Task 3 - Description (estimated: X hours remaining)

### 📋 Pending
#### High Priority
- [ ] Task 4 - Description (blocks: Y, Z)

#### Medium Priority
- [ ] Task 5 - Description

### 🔴 Blockers
1. **Issue ID:** Description
   - Impact: What's blocked
   - Workaround: Temporary mitigation

### 🎯 Next Milestone
**[Milestone Name]** due at:
- Completion of: X tasks
- Estimated effort: Y hours
- Dependencies: Z prerequisites

### 📈 Metrics
| Category | Complete | Pending | % Done |
|----------|----------|---------|--------|
| Backend  | X/Y      | A/B     | ZZ%    |
| Frontend | a/b      | c/d     | WW%    |
| Tests    | x/y      | a/b     | VV%    |
```

### Brief Output (`/status brief`)
```markdown
**Phase:** [Name] ([XX]%)  
**Next Task:** [Task name, priority]  
**Blockers:** N identified (see KNOWN_ISSUES.md)
```

---

## Example Usage

```bash
# Full status report (default)
/status

# Brief summary only
/status brief

# Detailed analysis with all metrics
/status detailed
```

---

## When to Use This Command

- **Before implementing changes** - Understand current state first
- **After completing tasks** - Update and verify progress
- **When stuck** - Check if blocked by known issues
- **Stakeholder updates** - Quick overview without memory file review

---

## Constraints

- Does NOT modify application code
- Reports ONLY verified completed work (no assumptions)
- Distinguishes between "implemented" vs "verified working"
- Shows blockers with their impact clearly
