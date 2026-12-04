# Navaja Task Manager

**Español** | [English](#english)

Administrador de tareas de escritorio, ligero y diseñado para ofrecer una vista clara de los procesos y sus recursos, sin convertirse en una suite de monitorización pesada.

> [!IMPORTANT]
> **Estado: núcleo de información y capa de aplicación implementados.** Ya existe muestreo sucesivo de CPU, métricas globales de CPU/RAM/tiempo activo, detalles de procesos, búsqueda y ordenamiento. La GUI sigue pendiente de seleccionar toolkit.

## Objetivo

Crear una herramienta rápida, clara y eficiente para consultar los procesos del sistema y gestionarlos de forma consciente. La prioridad es ofrecer lo esencial con bajo consumo de CPU y memoria, incluso cuando la aplicación permanece abierta en segundo plano.

## Estado de implementación

| Componente | Estado |
|---|---|
| Proyecto Rust y estructura modular | Implementado |
| Captura y detalles de procesos | Implementado inicialmente |
| CPU por proceso con muestras sucesivas | Implementado |
| Resumen global de CPU, RAM y tiempo activo | Implementado |
| Búsqueda por nombre, PID, ejecutable y argumentos | Implementado |
| Ordenamiento por nombre, PID, CPU y memoria | Implementado |
| Capa de estado de aplicación independiente de GUI | Implementado |
| CLI temporal con resumen del sistema | Implementado |
| Interfaz gráfica | Toolkit pendiente de decisión |
| Gestión segura de procesos | Pendiente |
| Validación en Windows/macOS | Pendiente |

## Principios

- **Ligero:** minimizar RAM y CPU, especialmente en reposo.
- **Claro:** mostrar información útil sin saturar la interfaz.
- **Seguro:** ninguna acción destructiva se ejecutará automáticamente.
- **Nativo:** respetar particularidades y permisos de cada sistema operativo.
- **Mantenible:** separar interfaz, aplicación y acceso al sistema.
- **Accesible:** navegación por teclado y mensajes comprensibles.

## Tecnologías actuales

- Rust 2021 y Cargo.
- sysinfo 0.33 para procesos y métricas del sistema.
- Núcleo independiente de cualquier toolkit gráfico.

La biblioteca gráfica aún no se ha elegido. Iced y otras alternativas deben compararse por consumo, accesibilidad, madurez y soporte multiplataforma antes de incorporarse.

## Muestreo y rendimiento

El primer muestreo establece la línea base de CPU; las muestras posteriores permiten calcular porcentajes. Por eso la CPU aparece como no disponible (—) hasta contar con una segunda muestra. La CLI espera un segundo entre ambas muestras únicamente para facilitar la inspección manual.

La futura GUI deberá ejecutar el muestreo fuera del hilo visual, usar un intervalo conservador y evitar consultas en cada fotograma. El rendimiento deberá medirse, no suponerse.

## Seguridad

La versión actual solo consulta información. No finaliza procesos ni solicita privilegios elevados. Cualquier futura acción de gestión requerirá intención explícita, identificación clara del proceso, confirmación y manejo de permisos. Nunca se finalizarán procesos automáticamente.

## Plataformas

Linux es la primera plataforma de desarrollo y validación. La dependencia sysinfo es multiplataforma, pero eso no demuestra compatibilidad completa de la aplicación. Windows y macOS necesitarán pruebas reales.

## Documentación

- [Arquitectura](docs/ARCHITECTURE.md)
- [Funciones y alcance](docs/FEATURES.md)
- [Guía de desarrollo](docs/DEVELOPMENT.md)
- [Hoja de ruta](docs/ROADMAP.md)

## Compilar y ejecutar

```bash
cargo check
cargo test
cargo run
cargo run -- firefox
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
```

La CLI toma dos muestras separadas por un segundo para mostrar CPU. Es una herramienta temporal, no la interfaz final.

## Licencia

La licencia sigue pendiente de decisión. Hasta que se incorpore un archivo de licencia, no debe asumirse que el proyecto puede reutilizarse, modificarse o redistribuirse bajo una licencia de código abierto.

---

# English

A lightweight desktop task manager designed to provide a clear view of running processes and resource usage without becoming a heavy monitoring suite.

> [!IMPORTANT]
> **Status: information core and application-state layer implemented.** The project now samples CPU across successive refreshes, reports system-wide CPU/RAM/uptime, exposes process details, and supports search and sorting. The GUI toolkit has not been selected.

## Implementation status

| Component | Status |
|---|---|
| Rust project and modular structure | Implemented |
| Process collection and details | Initial implementation |
| Per-process CPU sampling | Implemented |
| System-wide CPU, RAM, and uptime | Implemented |
| Search by name, PID, executable, and arguments | Implemented |
| Sorting by name, PID, CPU, and memory | Implemented |
| GUI-independent application state | Implemented |
| Temporary CLI system overview | Implemented |
| Graphical interface | Toolkit selection pending |
| Safe process management | Pending |
| Windows/macOS validation | Pending |

## Design and performance

The first CPU sample establishes a baseline; subsequent samples provide meaningful percentages. CPU is therefore unavailable until the second sample. The temporary CLI waits one second between samples for manual inspection. A future GUI must sample outside its visual thread at a conservative interval.

Linux is the first development target. A cross-platform dependency does not establish full application compatibility; Windows and macOS require real testing. Process termination is not implemented and must never happen automatically.

## Build and run

```bash
cargo check
cargo test
cargo run
cargo run -- firefox
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

The GUI toolkit and project license remain undecided.
