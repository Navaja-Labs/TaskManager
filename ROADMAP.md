# Hoja de ruta

Esta hoja de ruta describe objetivos, no funciones disponibles. Una casilla marcada representa trabajo completado; una casilla vacía representa trabajo pendiente.

## Fase 0 — Fundamentos
- [x] Crear el repositorio.
- [x] Definir el objetivo y el alcance inicial.
- [x] Documentar principios de seguridad y eficiencia.
- [x] Añadir documentación y plantillas.
- [x] Elegir Rust, Iced y sysinfo para la primera versión.
- [ ] Seleccionar la licencia.
- [ ] Definir política de versiones y lanzamientos.

## Fase 1 — Base y consulta de procesos
- [x] Crear el proyecto Rust/Cargo.
- [x] Configurar formato, análisis estático y pruebas.
- [x] Configurar integración continua.
- [x] Diseñar el modelo interno de procesos.
- [x] Obtener y mostrar PID, nombre y metadatos disponibles.
- [x] Gestionar datos no disponibles.

## Fase 2 — Lista y métricas
- [x] Mostrar CPU y memoria por proceso.
- [x] Diferenciar datos no disponibles de valores cero.
- [x] Añadir ordenamiento por nombre, PID, CPU y memoria.
- [x] Añadir búsqueda.
- [x] Mantener la interfaz receptiva durante las consultas.
- [ ] Medir consumo en reposo y bajo actividad.

## Fase 3 — Interfaz gráfica
- [x] Crear ventana nativa con Iced.
- [x] Mostrar resumen compacto de CPU, RAM y tiempo activo.
- [x] Permitir seleccionar procesos y consultar sus detalles.
- [x] Incorporar identidad visual de Navaja Labs.
- [x] Traducir la interfaz al español.
- [ ] Mejorar navegación por teclado y accesibilidad.

## Fase 4 — Seguridad y calidad
- [x] Mantener la aplicación en modo de solo lectura.
- [ ] Ampliar pruebas de errores y procesos que desaparecen.
- [ ] Medir consumo de recursos con cargas distintas.
- [ ] Validar comportamiento en varias plataformas.

## Fase 5 — Portabilidad y distribución
- [x] Configurar compilaciones multiplataforma.
- [x] Preparar paquetes Linux, Windows y macOS.
- [ ] Validar los paquetes en sistemas reales.
- [ ] Seleccionar y aplicar una licencia.
- [ ] Publicar versiones estables después de validar las compilaciones.

## Criterios para completar una fase

No basta con que la interfaz funcione. También deben revisarse pruebas, manejo de errores, documentación, accesibilidad y consumo de recursos.

**Prioridad general:** corrección, seguridad, bajo consumo y mantenibilidad antes que cantidad de funciones o efectos visuales.
