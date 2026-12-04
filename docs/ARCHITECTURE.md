# Arquitectura

> **Estado:** núcleo de información y coordinación de aplicación implementados; GUI pendiente.

## Objetivo

Separar la interfaz gráfica, la lógica de aplicación y la comunicación con el sistema operativo. La lógica debe poder probarse sin escritorio gráfico y no debe ejecutar muestreos en el hilo visual.

## Arquitectura

```text
┌────────────────────────────────────────┐
│ Interfaz gráfica (pendiente de toolkit)│
│ Panel · tabla · búsqueda · selección   │
└────────────────────┬───────────────────┘
                     │ estado y eventos
┌────────────────────▼───────────────────┐
│ Capa de aplicación                     │
│ ApplicationState · filtros · orden     │
└────────────────────┬───────────────────┘
                     │ modelos
┌────────────────────▼───────────────────┐
│ Núcleo de información                  │
│ ProcessManager · SystemSnapshot        │
└────────────────────┬───────────────────┘
                     │
┌────────────────────▼───────────────────┐
│ Sistema operativo / sysinfo            │
└────────────────────────────────────────┘
```

## Módulos

- process/model.rs: modelo desconectado de los tipos internos de sysinfo.
- process/manager.rs: mantiene el muestreador, actualiza procesos y métricas globales.
- process/sorting.rs: búsqueda y ordenamiento deterministas.
- system/model.rs: snapshot global de CPU, memoria y tiempo activo.
- application/state.rs: coordina el estado de presentación sin depender de GUI.
- formatting.rs: formato común para bytes y porcentajes.
- main.rs: CLI temporal para inspección y pruebas manuales.

## Muestreo de CPU

Los porcentajes de CPU requieren muestras sucesivas. El primer refresco establece una línea base y marca las métricas como no disponibles; el siguiente refresco permite exponer valores medidos. La frecuencia la controla el llamador. La CLI espera un segundo entre muestras, pero una GUI deberá coordinar el trabajo fuera del hilo visual.

## Modelo de proceso

El modelo contiene PID, nombre, ruta ejecutable opcional, línea de comandos opcional, PID padre, tiempo de inicio, CPU opcional, memoria en bytes y estado opcional. Algunos campos pueden no estar disponibles por permisos o limitaciones del sistema.

La memoria refleja la métrica que expone sysinfo y no debe interpretarse como memoria privada o residente equivalente en todos los sistemas.

## Seguridad

El núcleo actual solo consulta información. No incluye finalización ni modificación de procesos. Las futuras acciones deberán estar separadas de la lectura, requerir solicitud explícita y confirmación, respetar permisos y comunicar errores. Nunca se finalizarán procesos automáticamente.

## Portabilidad

Linux es el primer objetivo de validación. Windows y macOS requerirán pruebas específicas antes de declarar soporte completo.

## GUI

No se ha incorporado un toolkit. Iced permanece como candidato, no como decisión tomada. La GUI consumirá ApplicationState y no consultará sysinfo directamente desde sus componentes.

---

# Architecture

> **Status:** information core and application coordination implemented; GUI pending.

The design separates presentation, application state, and operating-system inspection. The process model is detached from sysinfo types. The persistent process manager samples process and system metrics; the application state coordinates search and sorting; formatting helpers keep display conventions consistent.

CPU percentages require successive samples. The first refresh establishes a baseline, and the next refresh exposes measured values. The caller controls cadence. The temporary CLI waits one second between samples; a GUI must perform sampling outside its visual thread.

The process model includes PID, name, optional executable path and command line, parent PID, start time, optional CPU, memory bytes, and optional status. Some fields may be unavailable because of permissions or platform limitations.

The current core only inspects processes. Process termination is not implemented and must require explicit user intent and confirmation if introduced later. Linux is the first validation target. Iced remains a candidate GUI toolkit and has not been selected.
