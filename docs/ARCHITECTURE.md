# Arquitectura

> **Estado:** núcleo de información y primera interfaz Iced implementados.

## Capas

- **GUI (src/gui/):** presentación, eventos, búsqueda, selección y refresco periódico.
- **Aplicación (src/application/):** estado de procesos, filtros y ordenamiento, sin dependencia de GUI.
- **Procesos (src/process/):** modelos normalizados, muestreo y ordenamiento.
- **Sistema (src/system/):** snapshot global de CPU, memoria y tiempo activo.
- **Formato (src/formatting.rs):** presentación común de bytes y porcentajes.

## Interfaz Iced

La GUI usa Iced 0.12 y el runtime Tokio para programar un refresco cada dos segundos. La suscripción de tiempo envía eventos al ciclo de actualización de Iced; la vista no realiza consultas a sysinfo ni espera activamente. El muestreador se mantiene detrás de ApplicationState.

La primera pantalla incluye resumen de CPU/RAM/tiempo activo, búsqueda, ordenamiento por nombre/PID/CPU/memoria, lista seleccionable y panel de detalles. La interfaz permanece en modo de solo lectura: no finaliza procesos.

## Muestreo de CPU

Los porcentajes requieren muestras sucesivas. El primer refresco establece la línea base; el siguiente permite exponer valores medidos. La GUI actualiza cada dos segundos y no consulta métricas en cada fotograma.

## Seguridad

El núcleo solo consulta información. Cualquier futura acción de gestión requerirá intención explícita, confirmación, comprobación de permisos y manejo de errores. Nunca se finalizarán procesos automáticamente.

## Portabilidad

Linux es el primer objetivo de validación. Iced y sysinfo son multiplataforma, pero la compatibilidad de la aplicación debe verificarse en cada sistema operativo.

---

# Architecture

The application is split into a GUI layer (Iced), a GUI-independent application state, process inspection, system metrics, and formatting helpers. Iced 0.12 with Tokio schedules a two-second refresh subscription; the view itself does not query sysinfo or block.

The first screen provides CPU/RAM/uptime metrics, search, sorting by name/PID/CPU/memory, a selectable process list, and a details panel. The interface is read-only: process termination is not implemented.

CPU percentages require successive samples. Linux is the first validation target; other operating systems require real application-level testing before compatibility is claimed.
