# Development Guide / Guía de desarrollo

## Current status / Estado actual
**English:** This repository currently contains documentation only. There is no Rust source tree or executable application, so build and run commands are not available.

**Español:** Este repositorio contiene actualmente solo documentación. No existe código Rust ni una aplicación ejecutable, por lo que todavía no hay comandos de compilación o ejecución.

## Planned setup / Entorno previsto
The implementation is expected to use Rust and Cargo. Once the project exists, this guide will document the toolchain, supported operating systems, dependencies, build/run commands, formatting, linting, tests, and packaging.

Se espera utilizar Rust y Cargo. Cuando exista el proyecto, esta guía documentará las herramientas necesarias, sistemas operativos, dependencias, comandos de compilación y ejecución, formato, análisis estático, pruebas y empaquetado.

## Proposed checks / Verificaciones propuestas
These commands are proposals and cannot run until a Cargo project exists. / Estos comandos son propuestas y no pueden ejecutarse hasta que exista un proyecto Cargo.

- `cargo fmt --check` — formatting / formato.
- `cargo clippy --all-targets --all-features -- -D warnings` — linting / análisis estático.
- `cargo test` — automated tests / pruebas automatizadas.

## Testing principles / Principios de pruebas
- Test filtering, sorting, and state transitions independently of the UI. / Probar filtros, ordenamiento y cambios de estado sin depender de la interfaz.
- Test missing metrics, permission restrictions, and processes that exit during refresh. / Probar métricas ausentes, restricciones de permisos y procesos que terminen durante una actualización.
- Isolate OS integration tests. / Aislar las pruebas de integración con el sistema operativo.
- Never terminate arbitrary real processes in tests. / Nunca finalizar procesos reales arbitrarios durante las pruebas.
