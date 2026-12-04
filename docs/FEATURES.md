# Product Scope / Alcance del producto

## Intended core features / Funciones principales previstas

The following capabilities are planned, not implemented. / Las siguientes capacidades están planeadas, no implementadas.

### Process management / Gestión de procesos

- List running processes. / Listar procesos activos.
- Display process ID and name. / Mostrar PID y nombre.
- Display CPU and memory usage when available. / Mostrar uso de CPU y memoria cuando esté disponible.
- Sort by name, CPU, or memory. / Ordenar por nombre, CPU o memoria.
- Filter by name or PID. / Filtrar por nombre o PID.
- Request a supported termination action. / Solicitar una acción de finalización compatible.

### System overview / Resumen del sistema

- Provide a compact CPU and memory summary. / Mostrar un resumen compacto de CPU y memoria.
- Distinguish unavailable metrics from zero values. / Diferenciar métricas no disponibles de valores iguales a cero.
- Keep the overview focused on task management. / Mantener el resumen enfocado en la gestión de tareas.

### User experience / Experiencia de usuario

- Minimal and clear interface. / Interfaz minimalista y clara.
- Low idle CPU and memory overhead. / Bajo consumo de CPU y memoria en reposo.
- Keyboard-friendly navigation. / Navegación cómoda mediante teclado.
- Clear permission and error messages. / Mensajes claros de permisos y errores.
- Conservative refresh behavior. / Actualización conservadora.

## Non-goals / Fuera del alcance

The project is not intended to become: / El proyecto no pretende convertirse en:

- A full system-monitoring suite. / Una suite completa de monitorización.
- A service or startup-application manager. / Un administrador de servicios o aplicaciones de inicio.
- A process debugger or profiler. / Un depurador o perfilador de procesos.
- An automatic process killer or optimizer. / Un finalizador automático u optimizador de procesos.
- A tool that silently changes system settings. / Una herramienta que modifique ajustes del sistema sin avisar.

## Safety expectations / Principios de seguridad

Process termination can cause data loss or interrupt system services. The application must never terminate processes automatically. User-triggered actions must identify the selected process and explain the result. Elevated privileges should not be required globally just to display process information.

Finalizar procesos puede provocar pérdida de datos o interrumpir servicios del sistema. La aplicación nunca debe finalizar procesos automáticamente. Las acciones iniciadas por el usuario deben identificar el proceso seleccionado y explicar el resultado. No se deben solicitar privilegios elevados globales únicamente para mostrar información.
