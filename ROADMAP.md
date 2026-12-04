# Roadmap / Hoja de ruta

This roadmap describes intentions, not completed features. / Esta hoja de ruta describe objetivos, no funciones ya implementadas.

## Phase 0 — Project foundation / Fase 0 — Fundamentos

- [x] Establish repository and initial documentation. / Crear el repositorio y la documentación inicial.
- [x] Define goals, scope, and safety principles. / Definir objetivos, alcance y principios de seguridad.
- [ ] Select and document the GUI toolkit. / Elegir y documentar la biblioteca gráfica.
- [ ] Define license and release policy. / Definir la licencia y la política de lanzamientos.

## Phase 1 — Linux prototype / Fase 1 — Prototipo para Linux

- [ ] Create Rust project and CI checks. / Crear el proyecto Rust y verificaciones de CI.
- [ ] Build the basic application shell. / Crear la estructura básica de la aplicación.
- [ ] Read and display process metadata. / Leer y mostrar información de procesos.
- [ ] Show CPU and memory metrics where available. / Mostrar métricas de CPU y memoria cuando estén disponibles.
- [ ] Add sorting and text filtering. / Añadir ordenamiento y filtros de texto.
- [ ] Handle inaccessible or disappearing processes. / Gestionar procesos inaccesibles o que desaparezcan.

## Phase 2 — Process actions / Fase 2 — Acciones sobre procesos

- [ ] Add explicit process termination controls. / Añadir controles explícitos para finalizar procesos.
- [ ] Explain permission errors and action results. / Explicar errores de permisos y resultados de las acciones.
- [ ] Confirm disruptive actions. / Confirmar las acciones que puedan interrumpir procesos.
- [ ] Add conservative refresh settings. / Añadir ajustes de actualización conservadores.
- [ ] Add keyboard navigation and accessible states. / Añadir navegación por teclado y estados accesibles.

## Phase 3 — System overview / Fase 3 — Resumen del sistema

- [ ] Add concise CPU and memory summaries. / Añadir resúmenes compactos de CPU y memoria.
- [ ] Evaluate additional metrics carefully. / Evaluar otras métricas con cuidado.
- [ ] Measure idle and active resource usage. / Medir el consumo en reposo y durante el uso.

## Phase 4 — Portability and releases / Fase 4 — Portabilidad y lanzamientos

- [ ] Evaluate Windows and macOS backends. / Evaluar implementaciones para Windows y macOS.
- [ ] Document platform-specific differences. / Documentar diferencias entre plataformas.
- [ ] Add packaging and release automation. / Añadir empaquetado y automatización de lanzamientos.
- [ ] Publish user and developer guides. / Publicar guías para usuarios y desarrolladores.

## Guiding principle / Principio rector

Correctness, safety, and low resource usage take priority over feature count and visual effects.

La corrección, la seguridad y el bajo consumo de recursos tienen prioridad sobre la cantidad de funciones y los efectos visuales.
