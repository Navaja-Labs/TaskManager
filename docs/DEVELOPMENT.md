# Guía de desarrollo

## Estado actual

El núcleo consulta procesos y métricas globales. La capa de aplicación coordina la búsqueda y el ordenamiento, y la interfaz Iced presenta la información en una ventana de escritorio nativa.

## Requisitos

- Rust 2021 y Cargo.
- Rust 1.75 o posterior.
- Acceso a internet durante la primera compilación para descargar dependencias.
- En Linux, bibliotecas de desarrollo para X11/Wayland, XKB y ALSA requeridas por Iced/wgpu.

## Comandos

```bash
cargo check
cargo test
cargo run
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
```

## Organización

```text
src/
├── main.rs
├── lib.rs
├── formatting.rs
├── application/
│   ├── mod.rs
│   └── state.rs
├── gui/
│   ├── mod.rs
│   └── app.rs
├── process/
│   ├── mod.rs
│   ├── manager.rs
│   ├── model.rs
│   └── sorting.rs
└── system/
    ├── mod.rs
    └── model.rs

assets/
packaging/
tests/
```

## Criterios de desarrollo

- Mantener la interfaz fuera del núcleo.
- No convertir métricas no disponibles en ceros ficticios.
- Documentar unidades y significado de cada métrica.
- Evitar actualizaciones demasiado frecuentes.
- No finalizar procesos durante las pruebas.
- Separar las consultas de cualquier acción que modifique procesos.
- Mantener la interfaz y la documentación en español.

## Pruebas

La suite cubre búsqueda por nombre, PID, ejecutable y argumentos; ordenamiento; CPU no disponible; cálculo del porcentaje de memoria; y estado de aplicación. Aún faltan pruebas de permisos, procesos que desaparecen durante una operación, rendimiento y validación en otras plataformas.
