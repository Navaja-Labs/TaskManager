# Architecture / Arquitectura

## Status / Estado

**English:** This is a proposed architecture, not implemented code. The module layout and GUI toolkit will be decided before implementation.

**Español:** Esta es una arquitectura propuesta, no código implementado. La estructura de módulos y la biblioteca gráfica se decidirán antes de programar.

## High-level design / Diseño general

```text
┌──────────────────────────────┐
│ User Interface / Interfaz    │
│ process table · controls     │
└──────────────┬───────────────┘
               │
┌──────────────▼───────────────┐
│ Application Layer / Aplicación│
│ filtering · sorting · state  │
│ refresh coordination         │
└──────────────┬───────────────┘
               │
┌──────────────▼───────────────┐
│ System Information           │
│ Información del sistema      │
│ process snapshots · metrics │
└──────────────┬───────────────┘
               │
┌──────────────▼───────────────┐
│ Operating System / SO        │
└──────────────────────────────┘
```

## Design boundaries / Separación de responsabilidades

### System information layer / Capa de información del sistema

- Collect process IDs, names, resource metrics, and supported metadata. / Recopilar PID, nombres, métricas y metadatos disponibles.
- Normalize platform-specific data into application-owned types. / Normalizar los datos de cada plataforma en tipos propios.
- Treat missing, restricted, or stale metrics as normal conditions. / Tratar las métricas ausentes, restringidas o desactualizadas como situaciones normales.
- Keep destructive operations separate from passive inspection. / Separar las acciones destructivas de la consulta de información.

### Application layer / Capa de aplicación

- Own filtering, sorting, selection, and refresh state. / Gestionar filtros, ordenamiento, selección y actualización.
- Keep domain logic independent from GUI widgets. / Mantener la lógica independiente de los componentes gráficos.
- Handle processes that disappear between listing and an action. / Gestionar procesos que desaparezcan entre su listado y una acción.
- Coordinate slow system calls so they do not freeze the interface. / Coordinar llamadas lentas para que no bloqueen la interfaz.

### User interface / Interfaz de usuario

- Present a readable process list and essential controls. / Mostrar una lista legible de procesos y controles esenciales.
- Keep the default layout compact. / Mantener una distribución compacta.
- Avoid unnecessary animations and frequent redraws. / Evitar animaciones innecesarias y redibujados frecuentes.
- Communicate permissions and action results clearly. / Comunicar claramente los permisos y resultados.

## Resource efficiency / Eficiencia de recursos

- Prefer event-driven updates when practical. / Preferir actualizaciones por eventos cuando sea posible.
- Use a conservative configurable refresh interval when polling is needed. / Usar un intervalo de actualización configurable y conservador cuando sea necesario consultar periódicamente.
- Avoid one worker per process or per UI frame. / Evitar crear un hilo por proceso o por fotograma de la interfaz.
- Reuse system-information objects where supported. / Reutilizar objetos de información del sistema cuando la biblioteca lo permita.
- Measure actual resource use. / Medir el consumo real.

## Platform strategy / Estrategia de plataformas

**English:** Linux is the proposed first target. Windows and macOS are future portability goals, not current support guarantees.

**Español:** Linux es el primer objetivo propuesto. Windows y macOS son objetivos futuros de portabilidad, no plataformas con soporte garantizado actualmente.

## Technology decisions / Decisiones tecnológicas

Rust is the planned language. Iced is a GUI candidate, and sysinfo is being evaluated for process information. Neither dependency is final.

Rust es el lenguaje previsto. Iced es una alternativa para la interfaz y sysinfo está en evaluación para obtener información de procesos. Ninguna dependencia es definitiva.
