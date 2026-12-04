# Architecture / Arquitectura

## Status / Estado
**English:** Proposed design only; this is not implemented code. The GUI toolkit and module layout remain undecided.
**Español:** Diseño propuesto; no es código implementado. La biblioteca gráfica y la estructura de módulos siguen pendientes de decisión.

## High-level design / Diseño general
```text
┌──────────────────────────────┐
│ User Interface / Interfaz    │
│ process table · controls     │
└──────────────┬───────────────┘
               │
┌──────────────▼───────────────┐
│ Application / Aplicación     │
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

## Responsibilities / Responsabilidades

### System information / Información del sistema
- Collect process IDs, names, metrics, and available metadata. / Recopilar PID, nombres, métricas y metadatos disponibles.
- Normalize platform-specific data into application-owned types. / Normalizar datos específicos de cada plataforma.
- Treat missing, restricted, and stale metrics as normal conditions. / Tratar métricas ausentes, restringidas o desactualizadas como situaciones normales.
- Keep destructive actions separate from passive inspection. / Separar las acciones destructivas de la consulta de información.

### Application layer / Capa de aplicación
- Own filtering, sorting, selection, and refresh state. / Gestionar filtros, ordenamiento, selección y estado de actualización.
- Keep domain logic independent of GUI widgets. / Mantener la lógica independiente de los componentes gráficos.
- Handle processes that disappear between listing and an action. / Gestionar procesos que desaparezcan antes de ejecutar una acción.
- Prevent slow system calls from freezing the interface. / Evitar que llamadas lentas bloqueen la interfaz.

### User interface / Interfaz de usuario
- Show a readable process list and essential controls. / Mostrar una lista legible y controles esenciales.
- Keep the layout compact and keyboard-friendly. / Mantener una distribución compacta y cómoda para teclado.
- Avoid unnecessary animations and redraws. / Evitar animaciones y redibujados innecesarios.
- Explain permissions and action results clearly. / Explicar claramente permisos y resultados.

## Resource efficiency / Eficiencia de recursos
Prefer event-driven updates when practical; otherwise use a conservative configurable refresh interval. Avoid one worker per process or per UI frame. Reuse system-information objects when supported and measure actual resource use.

Preferir actualizaciones por eventos cuando sea posible; de lo contrario, usar un intervalo configurable y conservador. Evitar un hilo por proceso o por fotograma. Reutilizar objetos de información del sistema cuando sea posible y medir el consumo real.

## Platform strategy / Estrategia de plataformas
Linux is the proposed first target. Windows and macOS are future portability goals, not current support guarantees.

Linux es el primer objetivo propuesto. Windows y macOS son objetivos futuros de portabilidad, no plataformas con soporte garantizado actualmente.

## Technology decisions / Decisiones tecnológicas
Rust is planned. Iced is a GUI candidate and sysinfo is being evaluated for process information; neither dependency is final.

Rust es el lenguaje previsto. Iced es una alternativa para la interfaz y sysinfo está en evaluación para obtener información de procesos; ninguna dependencia es definitiva.
