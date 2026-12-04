# Navaja Task Manager

**Español** | [English](#english)

Administrador de tareas de escritorio, ligero y diseñado para ofrecer una vista clara de los procesos y sus recursos, sin convertirse en una suite de monitorización pesada.

> [!IMPORTANT]
> **Estado: primera base del núcleo implementada.** El repositorio ya contiene un proyecto Rust inicial, un listado de procesos por terminal y pruebas para el filtrado y el ordenamiento. La interfaz gráfica todavía no está implementada.

## Objetivo

Crear una herramienta rápida, clara y eficiente para consultar los procesos del sistema y gestionarlos de forma consciente. La prioridad es ofrecer lo esencial con bajo consumo de CPU y memoria, incluso cuando la aplicación permanece abierta en segundo plano.

## Estado de implementación

| Componente | Estado |
|---|---|
| Proyecto Cargo y estructura Rust | Implementado |
| Captura de procesos mediante sysinfo | Implementación inicial |
| Modelo normalizado de proceso | Implementado |
| Búsqueda por nombre y PID | Implementado y probado |
| Ordenamiento por nombre, PID, CPU y memoria | Implementado y probado |
| Listado inicial por terminal | Implementado como herramienta temporal |
| Interfaz gráfica | Pendiente |
| Resumen general de CPU y memoria | Pendiente |
| Acciones de finalización de procesos | Pendiente |
| Pruebas en Windows y macOS | Pendiente |

## Principios

- **Ligero:** minimizar el uso de RAM y CPU, especialmente en reposo.
- **Claro:** mostrar información útil sin saturar la interfaz.
- **Seguro:** ninguna acción destructiva se ejecutará automáticamente.
- **Nativo:** respetar las particularidades y permisos de cada sistema operativo.
- **Mantenible:** separar interfaz, lógica de aplicación y acceso al sistema.
- **Accesible:** navegación por teclado y mensajes de error comprensibles.

## Tecnologías actuales

- **Rust:** lenguaje principal.
- **Cargo:** gestión del proyecto y dependencias.
- **sysinfo 0.33:** consulta inicial de procesos y métricas.
- **Interfaz gráfica:** todavía por decidir. Iced continúa siendo una opción candidata, no una decisión definitiva.

Las dependencias se mantendrán bajo revisión de licencia, mantenimiento, compatibilidad e impacto en el consumo.

## Rendimiento y eficiencia

El bajo consumo no se dará por hecho: se medirá. El diseño buscará evitar consultas demasiado frecuentes, reutilizar datos cuando sea posible, mantener acotado el trabajo en segundo plano y medir CPU y memoria tanto en reposo como durante la actividad.

La primera implementación deja el intervalo de actualización bajo control del llamador. La futura interfaz deberá usar una frecuencia conservadora y no consultar procesos en cada fotograma.

## Seguridad al gestionar procesos

Finalizar un proceso puede provocar pérdida de trabajo o interrumpir servicios. Por eso:
- La aplicación nunca finalizará procesos automáticamente.
- La acción identificará claramente el proceso seleccionado.
- Las acciones disruptivas requerirán confirmación.
- Se respetarán los permisos del usuario.
- No se solicitarán privilegios elevados para consultar información básica.
- Los errores se comunicarán claramente.

La finalización de procesos todavía no está implementada.

## Plataformas

**Primera etapa: Linux.** La biblioteca de consulta usa una dependencia multiplataforma, pero eso por sí solo no acredita compatibilidad completa. Windows y macOS se declararán compatibles cuando existan pruebas reales en esas plataformas.

## Documentación

- [Arquitectura](docs/ARCHITECTURE.md)
- [Funciones y alcance](docs/FEATURES.md)
- [Guía de desarrollo](docs/DEVELOPMENT.md)
- [Hoja de ruta](ROADMAP.md)
- [Cómo contribuir](CONTRIBUTING.md)
- [Código de conducta](CODE_OF_CONDUCT.md)
- [Política de seguridad](SECURITY.md)
- [Soporte](SUPPORT.md)

## Compilar y ejecutar

Se requiere una instalación de Rust y Cargo.

```bash
cargo check
cargo test
cargo run
```

El comando `cargo run` muestra hasta 30 procesos en la terminal. Es una herramienta temporal de desarrollo; no es la interfaz final.

Para comprobar formato y advertencias:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

## Contribuir

Se aceptan propuestas, revisiones y contribuciones. Antes de enviar cambios, consulta [CONTRIBUTING.md](CONTRIBUTING.md).

## Licencia

La licencia está pendiente de decisión. Hasta que se incorpore un archivo de licencia, no debe asumirse que el proyecto puede reutilizarse, modificarse o redistribuirse bajo una licencia de código abierto.

---

# English

A lightweight desktop task manager designed to provide a clear view of running processes and resource usage without becoming a heavy monitoring suite.

> [!IMPORTANT]
> **Status: initial core foundation implemented.** The repository now contains a Rust project, a terminal-based process listing, and tests for filtering and sorting. The graphical interface has not been implemented yet.

## Purpose

Build a fast, clear, resource-conscious tool for inspecting and deliberately managing system processes. The priority is essential functionality with low CPU and memory use, including while idle.

## Implementation status

| Component | Status |
|---|---|
| Cargo project and Rust structure | Implemented |
| Process collection through sysinfo | Initial implementation |
| Normalized process model | Implemented |
| Search by name and PID | Implemented and tested |
| Sorting by name, PID, CPU, and memory | Implemented and tested |
| Initial terminal listing | Implemented as a temporary development tool |
| Graphical interface | Pending |
| System-wide CPU and memory overview | Pending |
| Process termination actions | Pending |
| Windows and macOS testing | Pending |

## Principles

- **Lightweight:** minimize RAM and CPU use, especially while idle.
- **Clear:** show useful information without clutter.
- **Safe:** destructive actions must never happen automatically.
- **Native:** respect each operating system's behavior and permissions.
- **Maintainable:** separate the UI, application logic, and system integration.
- **Accessible:** support keyboard navigation and understandable errors.

## Current technology

- **Rust:** primary language.
- **Cargo:** project and dependency management.
- **sysinfo 0.33:** initial process and metric collection.
- **Graphical interface:** not selected yet. Iced remains a candidate, not a final decision.

Dependencies will be reviewed for licensing, maintenance, compatibility, and resource impact.

## Build and run

Install Rust and Cargo, then run:

```bash
cargo check
cargo test
cargo run
```

The `cargo run` command prints up to 30 processes in the terminal. This is a temporary development tool, not the final UI.

Run formatting and lint checks with:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

## Safety and platforms

Process termination is not implemented. When added, it must require an explicit user request and confirmation. Linux is the first target. A cross-platform dependency alone does not establish full platform support; Windows and macOS require real testing.

## License

The license is still undecided. Until a license file is added, no open-source reuse, modification, or redistribution rights should be assumed.
