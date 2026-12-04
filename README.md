# Navaja Task Manager

**Español** | [English](#english)

Administrador de tareas de escritorio, ligero y modular, desarrollado en Rust. La primera interfaz gráfica utiliza Iced y está enfocada en consultar procesos y recursos del sistema con una actualización moderada.

> **Estado:** primera GUI funcional en desarrollo. Incluye panel de recursos, búsqueda, ordenamiento, selección y detalles de procesos. La gestión destructiva de procesos no está implementada.

## Funciones actuales

- Resumen global de CPU, RAM y tiempo activo.
- Tabla de procesos con PID, CPU, memoria y nombre.
- Búsqueda por nombre, PID, ruta ejecutable y argumentos.
- Ordenamiento por nombre, PID, CPU y memoria.
- Selección de procesos y panel de metadatos.
- Actualización automática cada dos segundos.
- Interfaz oscura y diseño adaptable a ventanas de escritorio.

## Tecnologías

- Rust 2021.
- Iced 0.12 para la interfaz.
- Tokio como runtime de temporizador de Iced.
- sysinfo 0.33 para información del sistema.

## Compilar y ejecutar

Se requiere Rust y Cargo. En Linux, instala las bibliotecas de desarrollo que Iced/wgpu requiera para tu distribución.

~~~bash
cargo check
cargo test
cargo run
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
~~~

## Arquitectura

- gui/: interfaz Iced y eventos.
- application/: estado y coordinación.
- process/: consulta, modelos, búsqueda y ordenamiento.
- system/: métricas globales.
- formatting.rs: formato de valores.

Consulta arquitectura (docs/ARCHITECTURE.md), funciones (docs/FEATURES.md), desarrollo (docs/DEVELOPMENT.md) y hoja de ruta (docs/ROADMAP.md).

## Seguridad y compatibilidad

La aplicación es de solo lectura. No finaliza procesos ni solicita privilegios elevados. Linux es la primera plataforma de validación; Windows y macOS necesitan pruebas específicas.

La licencia del proyecto sigue pendiente de decisión.

---

# English

A lightweight, modular desktop task manager written in Rust. Its first graphical interface uses Iced and focuses on inspecting processes and system resources with a conservative refresh cadence.

## Current features

- System-wide CPU, RAM, and uptime overview.
- Process list with PID, CPU, memory, and name.
- Search by name, PID, executable path, and command-line arguments.
- Sorting by name, PID, CPU, and memory.
- Process selection and metadata details panel.
- Automatic two-second refresh.
- Dark desktop interface.

## Technology

Rust 2021, Iced 0.12, Tokio timer runtime, and sysinfo 0.33.

## Build

~~~bash
cargo check
cargo test
cargo run
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
~~~

The application is read-only; process termination is not implemented. Linux is the first validation target. Windows and macOS require application-level testing. The project license remains undecided.
