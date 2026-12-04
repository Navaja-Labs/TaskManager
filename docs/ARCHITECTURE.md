# Arquitectura

> **Estado:** núcleo de información e interfaz gráfica Iced implementados.

## Capas

- **Interfaz (`src/gui/`):** presentación, eventos, búsqueda, selección y actualización periódica.
- **Aplicación (`src/application/`):** estado de procesos, filtros y ordenamiento, sin dependencia de la interfaz.
- **Procesos (`src/process/`):** modelos normalizados, muestreo y ordenamiento.
- **Sistema (`src/system/`):** datos globales de CPU, memoria y tiempo activo.
- **Formato (`src/formatting.rs`):** presentación común de bytes y porcentajes.

## Interfaz gráfica

La interfaz utiliza Iced 0.12 y el runtime Tokio para programar una actualización cada dos segundos. La suscripción de tiempo envía eventos al ciclo de actualización de Iced; la vista no realiza consultas a sysinfo ni espera activamente. El muestreador se mantiene detrás de `ApplicationState`.

La pantalla principal incluye resumen de CPU, RAM y tiempo activo; búsqueda; ordenamiento por nombre, PID, CPU y memoria; lista seleccionable; y panel de detalles. El logotipo de Navaja Labs se integra como recurso SVG local.

La interfaz permanece en modo de solo lectura: no finaliza procesos.

## Muestreo de CPU

Los porcentajes requieren muestras sucesivas. La primera actualización establece la línea base; la siguiente permite exponer valores medidos. La interfaz se actualiza cada dos segundos y no consulta métricas en cada fotograma.

## Seguridad

El núcleo solo consulta información. Cualquier futura acción de gestión requerirá intención explícita, confirmación, comprobación de permisos y manejo de errores. Nunca se finalizarán procesos automáticamente.

## Portabilidad

Linux es el primer objetivo de validación. Iced y sysinfo son multiplataforma, pero la compatibilidad de la aplicación debe verificarse en cada sistema operativo.
