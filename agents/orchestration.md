# Orchestration

This file defines the workflow rules for building the Agentic Work Visualizer.

## Workflow Pattern

**Pattern**: Hybrid with Checkpoints

```
Architect → ★ User Review → [Backend Dev ∥ Frontend Dev] → Tester → Code Reviewer → Done
                                      ↑                        │
                                      └────── (if issues) ─────┘
```

## Phases

| Phase | Agent | Checkpoint | Description |
|-------|-------|------------|-------------|
| 1. Design | Architect | Yes | Design APIs, data models, component structure |
| 2. Backend | Backend Developer | No | Implement Rust/Axum server |
| 3. Frontend | Frontend Developer | No | Implement React dashboard (parallel with backend) |
| 4. Testing | Tester | No | Write and run tests |
| 5. Review | Code Reviewer | Yes | Review code quality before merge |

## Handoff Protocol

### Architect → Backend Developer
```json
{
  "handoff": "architecture_to_backend",
  "artifacts": [
    "API endpoint specifications",
    "Data models (Rust structs)",
    "Database schema",
    "WebSocket message formats"
  ]
}
```

### Architect → Frontend Developer
```json
{
  "handoff": "architecture_to_frontend",
  "artifacts": [
    "Component hierarchy",
    "State management approach",
    "API integration points",
    "React Flow node/edge specifications"
  ]
}
```

### Backend/Frontend → Tester
```json
{
  "handoff": "implementation_to_testing",
  "artifacts": [
    "List of implemented features",
    "API documentation",
    "Known limitations"
  ]
}
```

### Tester → Code Reviewer
```json
{
  "handoff": "testing_to_review",
  "artifacts": [
    "Test results",
    "Coverage report",
    "Issues found (if any)"
  ]
}
```

## Decision Rules

### When to escalate to user:
- Architectural decisions with multiple valid approaches
- Breaking changes to the status protocol
- Adding new dependencies
- Scope changes

### When to loop back:
- Test failures → Back to relevant developer
- Code review rejection → Back to developer with feedback
- Max iterations: 3 before escalating

### Parallel execution rules:
- Backend and Frontend can run in parallel after architecture approval
- Testing waits for both backend and frontend to complete
- Review happens after all tests pass

## Quality Gates

### Before leaving Design phase:
- [ ] API endpoints defined
- [ ] Data models specified
- [ ] Component structure documented
- [ ] User approved architecture

### Before leaving Implementation phase:
- [ ] Code compiles without errors
- [ ] Basic functionality works
- [ ] No hardcoded secrets or credentials

### Before leaving Testing phase:
- [ ] All tests pass
- [ ] No critical bugs
- [ ] Coverage meets minimum threshold

### Before merge:
- [ ] Code review approved
- [ ] No unresolved comments
- [ ] Documentation updated

## Communication Protocol

Agents communicate status updates in this format:

```json
{
  "from": "agent-name",
  "to": "orchestrator",
  "type": "status_update | handoff | escalation | question",
  "payload": {
    "status": "in_progress | completed | blocked | needs_review",
    "message": "Human readable status",
    "artifacts": []
  }
}
```
