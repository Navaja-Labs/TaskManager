# Guía de desarrollo

## Estado actual

El núcleo de información incluye muestreo de procesos y métricas globales. La capa de aplicación coordina búsqueda y ordenamiento. La CLI es temporal; la interfaz gráfica todavía no tiene toolkit seleccionado.

## Requisitos

- Rust 2021 y Cargo.
- Rust 1.75 o posterior.
- Acceso a internet durante la primera compilación para descargar dependencias.

## Comandos

```bash
cargo check
cargo test
cargo run
cargo run -- firefox
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
```

La CLI toma dos muestras separadas por un segundo para mostrar CPU. No copies ese sleep a la futura GUI: el muestreo debe ejecutarse en una tarea de fondo y publicar snapshots.

## Organización

```text
src/
├── main.rs
├── lib.rs
├── formatting.rs
├── application/
│   ├── mod.rs
│   └── state.rs
├── process/
│   ├── mod.rs
│   ├── manager.rs
│   ├── model.rs
│   └── sorting.rs
└── system/
    ├── mod.rs
    └── model.rs

tests/
├── application_tests.rs
├── process_tests.rs
└── system_tests.rs
```

## Criterios

- Mantener la UI fuera del núcleo.
- No convertir métricas no disponibles en ceros ficticios.
- Documentar unidades y significado de cada métrica.
- Evitar actualizaciones demasiado frecuentes.
- No finalizar procesos durante pruebas.
- Separar consultas de acciones que modifican procesos.
- Mantener documentación en español e inglés.

## Pruebas

La suite cubre búsqueda por nombre, PID, ejecutable y argumentos; ordenamiento; CPU no disponible; cálculo de porcentaje de memoria; y estado de aplicación. Aún faltan pruebas de permisos, procesos que desaparecen durante una operación, rendimiento y validación en otras plataformas.

---

# Development Guide

The information core samples processes and system-wide metrics. The application layer coordinates search and sorting. The terminal program is temporary; no GUI toolkit has been selected.

Use cargo check, cargo test, cargo fmt --check, and cargo clippy --all-targets --all-features -- -D warnings. The CLI takes two samples one second apart to display CPU usage. Do not copy that blocking sleep into a GUI; background sampling must publish snapshots to the presentation layer.

Keep UI code out of the core, preserve unavailable metrics as unavailable, document units, avoid excessive refresh rates, and never terminate processes during tests. Platform permission handling, disappearing-process behavior, performance measurements, and cross-platform validation remain outstanding.
