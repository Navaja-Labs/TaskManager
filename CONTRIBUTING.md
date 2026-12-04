# Contributing to Navaja Task Manager

Thank you for considering a contribution.

## Before you start

- Read the [README](README.md), [roadmap](ROADMAP.md), and [architecture notes](docs/ARCHITECTURE.md).
- Check existing issues and pull requests before opening a new one.
- For substantial changes, open an issue first so the design can be discussed.
- Keep changes focused. Avoid bundling unrelated refactors.

## Development status

This repository is in its documentation and design phase. The application source code, build instructions, dependency policy, and supported-platform matrix have not been established yet. Do not assume that proposed technologies or roadmap items are already implemented.

## Contribution workflow

1. Fork the repository.
2. Create a branch with a descriptive name, such as `docs/improve-readme` or `feat/process-filtering`.
3. Make a focused change.
4. Add or update tests when executable code exists and behavior changes.
5. Update documentation when user-visible behavior, configuration, or architecture changes.
6. Run the checks documented by the project once they are available.
7. Open a pull request describing the motivation, implementation, testing, and any trade-offs.

## Code expectations

- Prefer clear, idiomatic Rust when Rust code is introduced.
- Handle errors explicitly; do not silently discard failures.
- Keep platform-specific code isolated behind well-defined interfaces.
- Avoid unnecessary background polling and expensive UI updates.
- Treat process-management operations as privileged and potentially disruptive.
- Never add credentials, personal data, or machine-specific configuration to commits.

## Commit messages

Use short, imperative messages. Examples:

- `docs: define initial project scope`
- `feat: add process list model`
- `fix: handle unavailable process metrics`

## Reporting issues

Use the repository issue templates where available. Include reproducible steps, expected behavior, actual behavior, and relevant environment information. Remove usernames, hostnames, tokens, and other private information from logs before sharing.

By participating, you agree to follow the project's [Code of Conduct](CODE_OF_CONDUCT.md).
