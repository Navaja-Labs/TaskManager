# Navaja Task Manager

**English** | [Español](#español)

A lightweight, open-source task manager planned in Rust, focused on process visibility, essential system metrics, and careful resource usage.

> **Project status: planning / documentation phase.** No application implementation exists yet. Features and technologies described here are goals or candidates, not working functionality.

## Vision

Build a clean, responsive task manager that makes it easy to understand what is running and manage processes without the overhead of a large monitoring suite.

## Goals

- Show running processes and useful resource information.
- Sort and filter processes quickly.
- Provide explicit, understandable process-management actions.
- Keep CPU and memory overhead low, including while idle.
- Start with Linux and keep the design portable.
- Keep the interface simple, readable, and keyboard-friendly.

## Planned features

| Area | Planned capability | Status |
|---|---|---|
| Processes | Process list with PID and name | Planned |
| Metrics | Per-process CPU and memory usage | Planned |
| Navigation | Sorting and filtering | Planned |
| Actions | User-triggered process termination | Planned |
| Overview | Compact CPU and memory summary | Planned |
| Platforms | Linux first; Windows/macOS evaluated later | Planned |

## Technology direction

- **Language:** Rust.
- **GUI:** Iced is being considered; not finalized.
- **Process information:** a library such as `sysinfo` is being evaluated.
- **Configuration:** a human-readable format may be introduced when needed.

Final dependency and architecture decisions will be documented before implementation.

## Resource-efficiency principles

- Avoid unnecessarily frequent polling.
- Keep background work bounded.
- Update the interface only when useful data changes.
- Prefer a compact interface over decorative effects.
- Measure real idle and active resource use.

## Platform strategy

Linux is the proposed first target. Windows and macOS are future portability goals. Cross-platform compatibility is not guaranteed until platform backends and CI builds exist.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Feature scope](docs/FEATURES.md)
- [Development guide](docs/DEVELOPMENT.md)
- [Roadmap](ROADMAP.md)
- [Contributing](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)
- [Support](SUPPORT.md)

## Development

There is no executable code or Cargo project yet. Build and run instructions will be added with the first implementation.

## Contributing

Documentation, design discussions, and issue reports are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md).

## License

A license has not yet been selected. Until one is added, do not assume that the source or documentation may be redistributed or modified under an open-source license.

---

# Español

Un administrador de tareas ligero, planeado en Rust, centrado en visualizar procesos, consultar métricas esenciales del sistema y utilizar los recursos con cuidado.

> **Estado del proyecto: planificación y documentación.** Todavía no existe una implementación de la aplicación. Las funciones y tecnologías descritas son objetivos o alternativas, no funcionalidades disponibles.

## Visión

Crear un administrador de tareas limpio y ágil que permita entender qué se está ejecutando y gestionar procesos sin la sobrecarga de una suite completa de monitorización.

## Objetivos

- Mostrar los procesos activos y su información de recursos.
- Ordenar y filtrar procesos rápidamente.
- Ofrecer acciones explícitas y comprensibles para gestionar procesos.
- Mantener bajo el consumo de CPU y memoria, incluso en reposo.
- Comenzar con Linux y diseñar pensando en la portabilidad.
- Mantener una interfaz sencilla, legible y compatible con el teclado.

## Funciones previstas

| Área | Funcionalidad prevista | Estado |
|---|---|---|
| Procesos | Lista con PID y nombre | Planeada |
| Métricas | Uso de CPU y memoria por proceso | Planeada |
| Navegación | Ordenamiento y filtrado | Planeados |
| Acciones | Finalización de procesos iniciada por el usuario | Planeada |
| Resumen | Resumen compacto de CPU y memoria | Planeado |
| Plataformas | Linux primero; Windows/macOS después | Planeado |

## Tecnologías previstas

- **Lenguaje:** Rust.
- **Interfaz gráfica:** Iced está en evaluación; aún no se ha elegido.
- **Información de procesos:** se está evaluando una biblioteca como `sysinfo`.
- **Configuración:** se podría incorporar un formato legible cuando sea necesario.

Las decisiones definitivas sobre dependencias y arquitectura se documentarán antes de implementar.

## Principios de eficiencia

- Evitar consultas repetitivas innecesarias.
- Mantener limitado el trabajo en segundo plano.
- Actualizar la interfaz cuando existan datos útiles nuevos.
- Preferir una interfaz compacta frente a efectos decorativos.
- Medir el consumo real en reposo y durante el uso.

## Estrategia de plataformas

Linux es el primer objetivo propuesto. Windows y macOS son objetivos futuros de portabilidad. No se garantiza compatibilidad multiplataforma hasta contar con implementaciones específicas y compilaciones de CI.

## Documentación

- [Arquitectura](docs/ARCHITECTURE.md)
- [Alcance de funciones](docs/FEATURES.md)
- [Guía de desarrollo](docs/DEVELOPMENT.md)
- [Hoja de ruta](ROADMAP.md)
- [Cómo contribuir](CONTRIBUTING.md)
- [Código de conducta](CODE_OF_CONDUCT.md)
- [Política de seguridad](SECURITY.md)
- [Soporte](SUPPORT.md)

## Desarrollo

Todavía no hay código ejecutable ni proyecto Cargo. Las instrucciones para compilar y ejecutar se añadirán con la primera implementación.

## Contribuciones

Son bienvenidas las contribuciones a la documentación, las propuestas de diseño y los reportes de problemas. Lee primero [CONTRIBUTING.md](CONTRIBUTING.md).

## Licencia

Todavía no se ha elegido una licencia. Hasta que se añada una, no debe asumirse que el código o la documentación pueden redistribuirse o modificarse bajo una licencia de código abierto.
