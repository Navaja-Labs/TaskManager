# Hoja de ruta

Esta hoja de ruta describe objetivos, no funciones disponibles. Una casilla marcada representa trabajo completado; una casilla vacía representa trabajo pendiente.

## Fase 0 — Fundamentos
- [x] Crear el repositorio.
- [x] Definir el objetivo y el alcance inicial.
- [x] Documentar principios de seguridad y eficiencia.
- [x] Añadir documentación y plantillas bilingües.
- [ ] Elegir y justificar la biblioteca gráfica.
- [ ] Seleccionar la licencia.
- [ ] Definir política de versiones y lanzamientos.

## Fase 1 — Base para Linux
- [ ] Crear el proyecto Rust/Cargo.
- [ ] Configurar formato, análisis estático y pruebas.
- [ ] Configurar integración continua.
- [ ] Crear la ventana y estructura básica de la interfaz.
- [ ] Diseñar el modelo interno de procesos.
- [ ] Obtener y mostrar PID, nombre y metadatos disponibles.
- [ ] Gestionar procesos inaccesibles o que desaparezcan.

## Fase 2 — Lista y métricas
- [ ] Mostrar CPU y memoria por proceso.
- [ ] Diferenciar datos no disponibles de valores cero.
- [ ] Añadir ordenamiento por nombre, CPU y memoria.
- [ ] Añadir búsqueda y filtros.
- [ ] Mantener la interfaz receptiva durante las consultas.
- [ ] Medir consumo en reposo y bajo actividad.

## Fase 3 — Gestión de procesos
- [ ] Permitir seleccionar procesos.
- [ ] Implementar acciones de finalización compatibles con Linux.
- [ ] Confirmar acciones disruptivas.
- [ ] Mostrar resultados y errores de permisos.
- [ ] Evitar actuar sobre procesos que hayan cambiado o desaparecido.
- [ ] Garantizar que no existan finalizaciones automáticas.

## Fase 4 — Resumen y experiencia
- [ ] Añadir resumen compacto de CPU y memoria.
- [ ] Incorporar navegación por teclado.
- [ ] Mejorar accesibilidad y mensajes de estado.
- [ ] Añadir preferencias solo cuando exista una necesidad concreta.
- [ ] Revisar RAM, CPU y frecuencia de actualización.

## Fase 5 — Portabilidad y distribución
- [ ] Evaluar una implementación para Windows.
- [ ] Evaluar una implementación para macOS.
- [ ] Documentar diferencias entre plataformas.
- [ ] Configurar compilaciones y pruebas por plataforma.
- [ ] Preparar paquetes y lanzamientos.
- [ ] Publicar guías para usuarios y desarrolladores.

## Criterios para completar una fase

No basta con que la interfaz funcione. También deben revisarse pruebas, manejo de errores, documentación, accesibilidad y consumo de recursos.

**Prioridad general:** corrección, seguridad, bajo consumo y mantenibilidad antes que cantidad de funciones o efectos visuales.

---

# Roadmap

This roadmap describes goals, not available features. A checked box represents completed work; an unchecked box represents pending work.

## Phase 0 — Foundation
- [x] Create the repository.
- [x] Define the initial purpose and scope.
- [x] Document security and efficiency principles.
- [x] Add bilingual documentation and templates.
- [ ] Select and justify the GUI toolkit.
- [ ] Choose the license.
- [ ] Define versioning and release policy.

## Phase 1 — Linux foundation
- [ ] Create the Rust/Cargo project.
- [ ] Configure formatting, linting, and tests.
- [ ] Configure continuous integration.
- [ ] Create the window and basic UI.
- [ ] Design the internal process model.
- [ ] Retrieve and display PID, name, and available metadata.
- [ ] Handle inaccessible or disappearing processes.

## Phase 2 — Process list and metrics
- [ ] Display per-process CPU and memory.
- [ ] Distinguish unavailable data from zero.
- [ ] Add sorting by name, CPU, and memory.
- [ ] Add search and filtering.
- [ ] Keep the UI responsive during system queries.
- [ ] Measure idle and active resource use.

## Phase 3 — Process management
- [ ] Allow process selection.
- [ ] Implement Linux-compatible termination actions.
- [ ] Confirm disruptive actions.
- [ ] Display results and permission errors.
- [ ] Avoid acting on changed or vanished processes.
- [ ] Ensure processes are never terminated automatically.

## Phase 4 — Overview and experience
- [ ] Add a compact CPU and memory overview.
- [ ] Add keyboard navigation.
- [ ] Improve accessibility and status messages.
- [ ] Add preferences only when justified.
- [ ] Review RAM, CPU, and refresh frequency.

## Phase 5 — Portability and distribution
- [ ] Evaluate Windows and macOS implementations.
- [ ] Document platform differences.
- [ ] Configure per-platform builds and tests.
- [ ] Prepare packages and releases.
- [ ] Publish user and developer guides.

## Phase completion criteria

A working UI alone is not enough. Tests, error handling, documentation, accessibility, and resource usage must also be reviewed.

**Overall priority:** correctness, safety, low resource use, and maintainability before feature count or visual effects.
