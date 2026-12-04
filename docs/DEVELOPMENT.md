# Development Guide

## Current status

The repository currently contains project documentation only. There is no Rust source tree or executable application yet, so build and run commands are not available.

## Planned development setup

The implementation is expected to use Rust and Cargo. Once the initial project is committed, this guide will be updated with:

- Required Rust toolchain version.
- Supported operating systems and system packages.
- Exact build, run, format, lint, and test commands.
- Debugging guidance.
- Packaging instructions.

## Proposed quality checks

The project intends to adopt these checks as appropriate:

- `cargo fmt --check` for formatting.
- `cargo clippy --all-targets --all-features -- -D warnings` for linting.
- `cargo test` for automated tests.
- CI builds for the supported target platforms.

These commands are proposals and cannot be run until a Cargo project exists.

## Testing principles

- Unit-test filtering, sorting, and state transitions independently of the UI.
- Test missing metrics, permission restrictions, and processes that exit during refresh.
- Keep operating-system integration tests isolated and clearly marked.
- Never use tests that terminate arbitrary real system processes.
