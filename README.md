# Navaja Task Manager

**Español** | [English](#english)

Administrador de tareas de escritorio, ligero y diseñado para ofrecer una vista clara de los procesos y sus recursos, sin convertirse en una suite de monitorización pesada.

> [!IMPORTANT]
> **Estado: planificación y documentación.** El repositorio todavía no contiene una aplicación ejecutable ni código Rust. Todas las funciones descritas son objetivos, no características disponibles.

## Objetivo

Crear una herramienta rápida, clara y eficiente para consultar los procesos del sistema y gestionarlos de forma consciente. La prioridad es ofrecer lo esencial con bajo consumo de CPU y memoria, incluso cuando la aplicación permanece abierta en segundo plano.

## Principios

- **Ligero:** minimizar el consumo de RAM y CPU, especialmente en reposo.
- **Claro:** mostrar información útil sin saturar la interfaz.
- **Seguro:** ninguna acción destructiva se ejecutará automáticamente.
- **Nativo:** respetar las particularidades y permisos de cada sistema operativo.
- **Mantenible:** separar interfaz, lógica de aplicación y acceso al sistema.
- **Accesible:** navegación por teclado y mensajes de error comprensibles.

## Funciones previstas

| Área | Funcionalidad | Estado |
|---|---|---|
| Procesos | Lista con PID, nombre y metadatos disponibles | Planeada |
| Recursos | Uso de CPU y memoria por proceso | Planeada |
| Organización | Búsqueda, filtros y ordenamiento | Planeada |
| Gestión | Solicitar la finalización de un proceso seleccionado | Planeada |
| Resumen | Información general de CPU y memoria | Planeada |
| Experiencia | Interfaz compacta y navegación por teclado | Planeada |
| Plataformas | Linux primero; Windows y macOS después | Planeada |

Las métricas pueden variar según el sistema operativo y los permisos. Los datos no disponibles deberán identificarse como tales, nunca mostrarse como si fueran cero.

## Tecnologías en evaluación

- **Lenguaje:** Rust.
- **Interfaz gráfica:** Iced es una opción candidata; todavía no se ha decidido.
- **Información de procesos:** se evalúa sysinfo u otra alternativa adecuada.
- **Configuración:** se elegirá un formato sencillo cuando existan ajustes reales que guardar.

Ninguna dependencia será definitiva hasta documentar su función, licencia, compatibilidad, mantenimiento e impacto en el consumo.

## Rendimiento y eficiencia

El bajo consumo no se dará por hecho: se medirá. El diseño buscará evitar consultas demasiado frecuentes, reutilizar datos cuando sea posible, mantener acotado el trabajo en segundo plano, evitar bloqueos de la interfaz y medir CPU y memoria tanto en reposo como durante la actividad.

## Seguridad al gestionar procesos

Finalizar un proceso puede provocar pérdida de trabajo o interrumpir servicios. Por eso:
- La aplicación nunca finalizará procesos automáticamente.
- La acción identificará claramente el proceso seleccionado.
- Las acciones disruptivas requerirán confirmación.
- Se respetarán los permisos del usuario.
- No se solicitarán privilegios elevados para consultar información básica.
- Los errores se comunicarán claramente.

## Plataformas

**Primera etapa: Linux.** El diseño buscará facilitar la portabilidad, pero Windows y macOS no se considerarán compatibles hasta contar con implementaciones y pruebas reales.

## Documentación

- [Arquitectura](docs/ARCHITECTURE.md)
- [Funciones y alcance](docs/FEATURES.md)
- [Guía de desarrollo](docs/DEVELOPMENT.md)
- [Hoja de ruta](ROADMAP.md)
- [Cómo contribuir](CONTRIBUTING.md)
- [Código de conducta](CODE_OF_CONDUCT.md)
- [Política de seguridad](SECURITY.md)
- [Soporte](SUPPORT.md)

## Desarrollo

Todavía no existe un proyecto Cargo, por lo que no hay comandos válidos para compilar o ejecutar la aplicación. Las instrucciones se añadirán con la primera implementación.

## Contribuir

Se aceptan propuestas, revisiones de documentación y conversaciones sobre el diseño. Antes de enviar cambios, consulta [CONTRIBUTING.md](CONTRIBUTING.md).

## Licencia

La licencia está pendiente de decisión. Hasta que se incorpore un archivo de licencia, no debe asumirse que el proyecto puede reutilizarse, modificarse o redistribuirse bajo una licencia de código abierto.

---

# English

A lightweight desktop task manager planned in Rust. It aims to provide a clear view of running processes and resource usage without becoming a heavy monitoring suite.

> [!IMPORTANT]
> **Status: planning and documentation.** This repository does not yet contain an executable application or Rust source code. All features below are goals, not available functionality.

## Purpose

Build a fast, clear, resource-conscious tool for inspecting and deliberately managing system processes. The priority is essential functionality with low CPU and memory use, including while idle.

## Principles

- **Lightweight:** minimize RAM and CPU use, especially while idle.
- **Clear:** show useful information without clutter.
- **Safe:** destructive actions must never happen automatically.
- **Native:** respect operating-system behavior and permissions.
- **Maintainable:** separate the UI, application logic, and system access.
- **Accessible:** support keyboard navigation and understandable errors.

## Planned features

| Area | Capability | Status |
|---|---|---|
| Processes | List with PID, name, and available metadata | Planned |
| Resources | Per-process CPU and memory usage | Planned |
| Organization | Search, filtering, and sorting | Planned |
| Management | Request termination of a selected process | Planned |
| Overview | General CPU and memory information | Planned |
| Experience | Compact UI and keyboard navigation | Planned |
| Platforms | Linux first; Windows and macOS later | Planned |

Metrics may vary by operating system and permissions. Unavailable data must be identified as unavailable, never presented as zero.

## Technologies under evaluation

Rust is the planned language. Iced is a GUI candidate, while sysinfo or another suitable library is being evaluated for process information. A configuration format will be selected when persistent settings are needed. Dependencies will be reviewed for purpose, license, compatibility, maintenance, and resource impact before adoption.

## Performance and efficiency

Low resource usage will be measured, not assumed. The design will avoid excessive polling, reuse data where practical, bound background work, keep system calls from blocking the UI, and measure CPU and memory use while idle and active.

## Process-management safety

The application will never terminate processes automatically. It will identify the selected process, confirm disruptive actions, respect user permissions, avoid requiring elevated privileges for basic inspection, and clearly report errors.

## Platforms

**First target: Linux.** Windows and macOS will not be considered supported until real platform implementations and tests exist.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Features and scope](docs/FEATURES.md)
- [Development guide](docs/DEVELOPMENT.md)
- [Roadmap](ROADMAP.md)
- [Contributing](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)
- [Support](SUPPORT.md)

## Development

There is no Cargo project yet, so no valid build or run commands are available. Instructions will be added with the first implementation.

## Contributing

Design proposals, documentation improvements, and discussion are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md).

## License

The license has not yet been selected. Until a license file is added, do not assume the project may be reused, modified, or redistributed under an open-source license.
