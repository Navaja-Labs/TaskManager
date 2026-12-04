# Hoja de ruta

## Fase 1 — Núcleo
- [x] Modelo de procesos, búsqueda y ordenamiento.
- [x] Muestreo sucesivo de CPU.
- [x] Métricas globales y estado de aplicación.

## Fase 2 — Interfaz Iced
- [x] Seleccionar Iced como biblioteca gráfica.
- [x] Panel de CPU, RAM y tiempo activo.
- [x] Lista seleccionable de procesos.
- [x] Búsqueda y ordenamiento.
- [x] Panel de detalles.
- [x] Actualización periódica sin bloquear la vista.
- [x] Identidad visual de Navaja Labs.
- [x] Interfaz en español.
- [ ] Refinar accesibilidad y navegación por teclado.
- [ ] Medir consumo de RAM y CPU en reposo en equipos modestos.

## Fase 3 — Calidad y seguridad
- [ ] Ampliar pruebas de procesos que desaparecen durante una consulta.
- [ ] Medir rendimiento con una cantidad elevada de procesos.
- [ ] Validar permisos y diferencias entre sistemas operativos.
- [ ] Mantener el modo de consulta sin acciones destructivas.

## Fase 4 — Portabilidad y distribución
- [x] Configurar compilaciones para Linux x86_64, Windows x86_64 y macOS Apple Silicon.
- [x] Preparar paquetes portables y paquete DEB.
- [ ] Validar la instalación en varias distribuciones Linux.
- [ ] Validar Windows y macOS en equipos reales.
- [ ] Mejorar integración de iconos y firma de paquetes.

## Criterios para completar una fase

No basta con que la interfaz funcione. También deben revisarse pruebas, manejo de errores, documentación, accesibilidad y consumo de recursos.

**Prioridad general:** corrección, seguridad, bajo consumo y mantenibilidad antes que cantidad de funciones o efectos visuales.
