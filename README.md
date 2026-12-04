# Navaja Task Manager

A lightweight, open-source task manager planned in Rust, focused on process visibility, essential system metrics, and careful resource usage.

> **Project status: planning / documentation phase.** The repository does not yet contain an application implementation. Features and technologies described here are goals or candidates, not working functionality.

## Vision

Build a clean, responsive task manager that makes it easy to understand what is running and manage processes without the overhead of a large monitoring suite.

## Goals

- Show running processes with useful resource information.
- Sort and filter processes quickly.
- Provide explicit, understandable process-management actions.
- Keep CPU and memory overhead low, including while idle.
- Start with Linux and keep the design portable to other desktop platforms.
- Keep the interface simple, readable, and keyboard-friendly.

## Planned features

| Area | Planned capability | Status |
|---|---|---|
| Processes | Process list with PID and name | Planned |
| Metrics | Per-process CPU and memory usage | Planned |
| Navigation | Sorting and filtering | Planned |
| Actions | User-triggered process termination | Planned |
| Overview | Compact CPU and memory summary | Planned |
| Platforms | Linux first; Windows/macOS evaluated later | Planned |

See the [feature scope](docs/FEATURES.md) and [roadmap](ROADMAP.md) for details.

## Technology direction

- **Language:** Rust.
- **GUI:** Iced is being considered; the toolkit has not been finalized.
- **Process information:** a library such as `sysinfo` is being evaluated.
- **Configuration:** a simple, human-readable format may be introduced when configuration needs are clear.

Final dependency and architecture decisions will be documented before implementation.

## Resource-efficiency principles

- Avoid unnecessarily frequent polling.
- Keep background work bounded.
- Update the interface only when useful data changes.
- Prefer a compact interface over decorative effects.
- Measure real idle and active resource use.

## Platform strategy

Linux is the proposed first target. Windows and macOS are portability goals for later evaluation. Until platform backends and CI builds exist, no cross-platform compatibility is guaranteed.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Feature scope](docs/FEATURES.md)
- [Development guide](docs/DEVELOPMENT.md)
- [Roadmap](ROADMAP.md)
- [Contributing](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)
- [Support](SUPPORT.md)

## Development

There is no executable code or Cargo project yet. Build and run instructions will be added when the first implementation is committed. See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Contributing

Contributions to documentation, design discussion, and issue reports are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md) first.

## License

A license has not yet been selected for this repository. Until a license is added, do not assume that the source or documentation may be redistributed or modified under an open-source license.
