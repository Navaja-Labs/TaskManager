# Guía de desarrollo

## Estado actual

El repositorio ya contiene un proyecto Cargo funcional a nivel de estructura, un núcleo inicial de consulta de procesos y una herramienta temporal de terminal. La interfaz gráfica todavía no existe.

## Requisitos

- Rust y Cargo compatibles con Rust 2021.
- Acceso a internet durante la primera compilación para descargar las dependencias de Cargo.

La versión mínima declarada del lenguaje es Rust 1.75. La dependencia de consulta de procesos actual es sysinfo 0.33.

## Comandos

Desde la raíz del repositorio:

```bash
cargo check
cargo test
cargo run
```

- `cargo check`: comprueba tipos y dependencias sin generar el ejecutable final.
- `cargo test`: ejecuta las pruebas automatizadas.
- `cargo run`: muestra hasta 30 procesos en la terminal; es una herramienta temporal de desarrollo.

Verificaciones adicionales:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
```

## Organización del código

```text
src/
├── main.rs                 # Entrada temporal por terminal
├── lib.rs                  # Biblioteca principal
└── process/
    ├── mod.rs              # API pública del módulo
    ├── model.rs            # Modelo normalizado de proceso
    ├── manager.rs          # Consulta del sistema mediante sysinfo
    └── sorting.rs          # Búsqueda, filtros y ordenamiento

tests/
└── process_tests.rs        # Pruebas de búsqueda y ordenamiento
```

El núcleo no depende de una biblioteca gráfica. Esta separación permitirá incorporar una interfaz sin acoplar la lógica de procesos a sus componentes visuales.

## Criterios de implementación

- Mantener los modelos independientes de la interfaz y, cuando sea posible, del sistema operativo.
- Representar explícitamente los datos que no estén disponibles.
- Documentar unidades y significado de las métricas.
- Evitar actualizaciones demasiado frecuentes.
- No finalizar procesos reales arbitrarios durante las pruebas.
- Separar las consultas de las acciones que modifican procesos.
- Actualizar la documentación en español e inglés cuando cambie el comportamiento.

## Estrategia de pruebas

La primera suite cubre búsqueda por nombre sin distinguir mayúsculas, búsqueda por PID, consulta vacía, ordenamiento por nombre y memoria, y métricas de CPU ausentes.

Todavía faltan pruebas de integración por sistema operativo, manejo de permisos, procesos que desaparecen durante una operación y mediciones de rendimiento. No se debe afirmar compatibilidad multiplataforma completa hasta ejecutar esas pruebas.

## Revisión de cambios

Cada cambio debe cumplir su objetivo, incluir pruebas cuando sean aplicables, gestionar errores y casos límite, evitar dependencias innecesarias y explicar qué verificaciones se ejecutaron realmente.

---

# Development Guide

## Current status

The repository now contains a Cargo project, an initial process-inspection core, and a temporary terminal tool. The graphical interface has not been implemented.

## Requirements

- Rust and Cargo with Rust 2021 support.
- Internet access during the first build to download Cargo dependencies.

The declared minimum Rust version is 1.75. The current process-inspection dependency is sysinfo 0.33.

## Commands

Run these from the repository root:

```bash
cargo check
cargo test
cargo run
```

The run command prints up to 30 processes in the terminal. It is a temporary development utility, not the final application interface.

Additional checks:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
```

## Code layout

The core process model, system sampler, and sorting utilities are kept separate from the entry point and any future GUI. This keeps core behavior testable without a graphical environment.

## Testing strategy

The initial test suite covers case-insensitive name search, PID search, empty queries, name and memory sorting, and missing CPU metrics.

Platform integration, permission handling, disappearing processes, and performance measurements remain outstanding. Do not claim full cross-platform support until those checks have actually run.

## Change review

Changes should meet their stated goal, include applicable tests, handle errors and edge cases, avoid unnecessary dependencies, and state which checks were actually run.
