# Product Scope

## Intended core features

The following capabilities define the intended direction. They are planned, not implemented.

### Process management

- List running processes.
- Display process ID and process name.
- Display CPU and memory usage when available.
- Sort by process name, CPU use, or memory use.
- Filter processes by name or PID.
- Select a process and request a supported termination action.

### System overview

- Provide a compact CPU and memory summary.
- Distinguish unavailable metrics from zero values.
- Keep the overview focused on information useful for process management.

### User experience

- Minimal interface with clear hierarchy.
- Low idle CPU and memory overhead.
- Keyboard-friendly navigation.
- Clear permission and error messages.
- Conservative refresh behavior.

## Non-goals

The project is not intended to become:

- A full system monitoring suite with dozens of charts.
- A service manager or startup-application manager.
- A process debugger or profiler.
- An automatic process killer or optimizer.
- A tool that silently changes system settings.

## Safety expectations

Process termination can cause data loss or interrupt system services. The application should never terminate processes automatically. User-triggered actions must identify the selected process and explain the outcome. Elevated privileges should not be requested globally just to display process information.
