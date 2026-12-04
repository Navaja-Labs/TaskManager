# Architecture

## Status

This is a proposed architecture for the initial design. It is not a description of implemented code. The exact module layout and GUI toolkit will be decided before implementation.

## High-level design

The application should separate operating-system access, application state, and presentation:

```text
┌──────────────────────────────┐
│          User Interface      │
│ process table · controls     │
└──────────────┬───────────────┘
               │ actions / view state
┌──────────────▼───────────────┐
│       Application Layer      │
│ filtering · sorting · state  │
│ refresh coordination        │
└──────────────┬───────────────┘
               │ domain interfaces
┌──────────────▼───────────────┐
│       System Information     │
│ process snapshots · metrics │
│ platform-specific actions   │
└──────────────┬───────────────┘
               │
┌──────────────▼───────────────┐
│      Operating System       │
└──────────────────────────────┘
```

## Design boundaries

### System information layer

- Collect process identifiers, names, resource metrics, and supported metadata.
- Normalize platform-specific data into application-owned types.
- Treat missing, restricted, or stale metrics as normal conditions.
- Keep destructive operations explicit and separate from passive inspection.

### Application layer

- Own filtering, sorting, selection, and refresh state.
- Avoid coupling domain logic to GUI widgets.
- Ensure that a process disappearing between listing and an action is handled safely.
- Coordinate refreshes so slow system calls do not freeze the interface.

### User interface

- Present a readable process list and essential controls.
- Keep the default layout compact and restrained.
- Avoid unnecessary animations and frequent redraws.
- Clearly communicate permissions and action results.

## Resource-efficiency principles

- Prefer event-driven updates when practical.
- Use a configurable, conservative refresh interval when polling is necessary.
- Avoid spawning a worker per process or per UI frame.
- Reuse system-information objects where supported by the chosen library.
- Measure idle and active resource usage rather than assuming the app is lightweight.

## Platform strategy

Linux is the proposed first implementation target. Windows and macOS are longer-term portability goals, not current support guarantees. Platform-specific code should be isolated so it does not leak into the core application model.

## Technology decisions

Rust is the planned implementation language. A Rust GUI toolkit (Iced is one candidate) and a process-information library (such as sysinfo) remain subject to evaluation. No dependency should be considered final until the implementation phase documents the decision and its rationale.
