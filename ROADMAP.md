# Roadmap

This roadmap describes intentions, not completed features. Priorities may change as the design is validated.

## Phase 0 — Project foundation

- [x] Establish repository and initial documentation.
- [x] Define project goals and non-goals.
- [x] Record initial architecture and safety principles.
- [ ] Select and document the GUI toolkit.
- [ ] Define the license and release policy.

## Phase 1 — Linux prototype

- [ ] Create the Rust project and continuous-integration checks.
- [ ] Build a basic application shell.
- [ ] Read process metadata and display a process list.
- [ ] Show CPU and memory metrics where the operating system exposes them.
- [ ] Add sorting and text filtering.
- [ ] Handle disappearing or inaccessible processes gracefully.

## Phase 2 — Process actions and usability

- [ ] Add explicit process termination controls.
- [ ] Explain permission errors and signal outcomes.
- [ ] Add confirmation for disruptive actions.
- [ ] Add configurable refresh behavior with conservative defaults.
- [ ] Add accessible keyboard navigation and clear empty/error states.

## Phase 3 — System overview

- [ ] Add concise CPU and memory summaries.
- [ ] Evaluate additional metrics without turning the app into a full system monitor.
- [ ] Measure idle CPU use, memory footprint, and update overhead.

## Phase 4 — Portability and releases

- [ ] Evaluate Windows and macOS process backends.
- [ ] Define platform-specific feature differences.
- [ ] Add packaging and release automation.
- [ ] Publish user and developer documentation.

## Guiding rule

Correctness, safety, and low resource usage take priority over feature count and visual effects.
