# Product Scope / Alcance del producto

The following capabilities are planned, not implemented. / Las siguientes capacidades están planeadas, no implementadas.

## Core features / Funciones principales

### Process management / Gestión de procesos
- List running processes. / Listar procesos activos.
- Display process ID and name. / Mostrar PID y nombre.
- Show CPU and memory usage when available. / Mostrar uso de CPU y memoria cuando esté disponible.
- Sort by name, CPU, or memory. / Ordenar por nombre, CPU o memoria.
- Filter by name or PID. / Filtrar por nombre o PID.
- Request supported process termination. / Solicitar la finalización de procesos compatibles.

### System overview / Resumen del sistema
- Compact CPU and memory summary. / Resumen compacto de CPU y memoria.
- Distinguish unavailable metrics from zero. / Diferenciar métricas no disponibles de valores cero.
- Keep the overview focused on task management. / Mantener el resumen enfocado en la gestión de tareas.

### User experience / Experiencia de usuario
- Minimal, readable interface. / Interfaz minimalista y legible.
- Low idle CPU and memory use. / Bajo consumo de CPU y memoria en reposo.
- Keyboard-friendly navigation. / Navegación cómoda mediante teclado.
- Clear permission and error messages. / Mensajes claros de permisos y errores.
- Conservative refresh behavior. / Actualización conservadora.

## Non-goals / Fuera del alcance
This is not intended to be a full monitoring suite, service manager, startup manager, debugger, profiler, automatic process killer, or tool that silently changes system settings.

No pretende ser una suite completa de monitorización, administrador de servicios o aplicaciones de inicio, depurador, perfilador, finalizador automático de procesos ni herramienta que modifique ajustes del sistema sin avisar.

## Safety / Seguridad
Process termination may cause data loss or interrupt system services. The app must never terminate processes automatically. User-triggered actions must identify the selected process and explain the result. Global elevated privileges must not be required merely to display process information.

Finalizar procesos puede causar pérdida de datos o interrumpir servicios. La aplicación nunca debe hacerlo automáticamente. Las acciones iniciadas por el usuario deben identificar el proceso y explicar el resultado. No se deben exigir privilegios elevados globales solo para mostrar información.
