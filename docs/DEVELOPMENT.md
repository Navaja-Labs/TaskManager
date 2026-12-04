# Guía de desarrollo

## Estado actual

El repositorio está en fase de documentación y diseño. **Todavía no existe un proyecto Cargo ni código ejecutable**, por lo que no hay comandos válidos para compilar, ejecutar o probar la aplicación.

## Entorno previsto

Se utilizarán Rust y Cargo. Cuando se incorpore la primera implementación, esta guía documentará la versión mínima de Rust, sistemas y arquitecturas objetivo, dependencias del sistema, bibliotecas utilizadas e instrucciones reproducibles de compilación y ejecución.

No instales dependencias basándote en propuestas: espera a que se publique la configuración real del proyecto.

## Verificaciones previstas

Cuando exista un proyecto Cargo se evaluará incorporar:

| Comando | Propósito |
|---|---|
| cargo fmt --check | Comprobar formato |
| cargo clippy --all-targets --all-features -- -D warnings | Detectar problemas y advertencias |
| cargo test | Ejecutar pruebas automatizadas |
| cargo build --release | Comprobar compilación optimizada |

Estos comandos son propuestas y todavía no pueden ejecutarse en este repositorio.

## Estrategia de pruebas

- Probar filtros y ordenamiento sin depender de la interfaz.
- Probar métricas ausentes, permisos restringidos y errores del sistema.
- Simular procesos que desaparecen entre la consulta y una acción.
- Mantener separadas las pruebas específicas de cada sistema operativo.
- No finalizar procesos reales arbitrarios durante las pruebas.
- Verificar que las acciones de gestión requieren una solicitud explícita.

## Criterios para revisar cambios

Un cambio debe cumplir su objetivo, incluir pruebas cuando sean aplicables, gestionar errores y casos límite, actualizar la documentación en español e inglés, evitar dependencias innecesarias y explicar las verificaciones que no pudieron ejecutarse.

---

# Development Guide

## Current status

This repository is in its planning and documentation phase. **There is no Cargo project or executable source code yet**, so valid build, run, and test commands are not available.

## Planned environment

Rust and Cargo are planned. When the first implementation is added, this guide will document the minimum Rust version, target systems and architectures, system dependencies, libraries, and reproducible build/run instructions.

Do not install dependencies based on proposals; wait until the actual project configuration is published.

## Proposed checks

Once a Cargo project exists, the project will consider formatting, linting, tests, and release-build checks using cargo fmt, cargo clippy, cargo test, and cargo build --release. These commands are proposals and cannot yet be run in this repository.

## Testing strategy

Test filtering and sorting independently from the UI; missing metrics, restricted permissions, and system errors; processes disappearing between inspection and an action; and platform-specific behavior in isolated tests. Never terminate arbitrary real processes during tests. Verify that process-management actions require explicit user intent.

## Change review criteria

Changes should meet their stated goal, include applicable tests, handle errors and edge cases, update Spanish and English documentation, avoid unnecessary dependencies, and explain checks that could not be run.
