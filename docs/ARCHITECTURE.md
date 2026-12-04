# Arquitectura

> **Estado:** núcleo inicial implementado; interfaz y varias capas siguen pendientes.

## Objetivo

Separar la interfaz gráfica, la lógica de aplicación y la comunicación con el sistema operativo. Así será posible probar la lógica sin depender de la interfaz y facilitar la portabilidad futura.

## Arquitectura objetivo

```text
┌─────────────────────────────────────┐
│             Interfaz                │
│ Lista · búsqueda · controles        │
└──────────────────┬──────────────────┘
                   │ eventos y estado
┌──────────────────▼──────────────────┐
│          Capa de aplicación         │
│ Selección · filtros · ordenamiento  │
│ Coordinación de actualizaciones     │
└──────────────────┬──────────────────┘
                   │ modelos e interfaces
┌──────────────────▼──────────────────┐
│       Capa de información del SO    │
│ Procesos · métricas · permisos      │
│ Adaptadores de plataforma           │
└──────────────────┬──────────────────┘
                   │
┌──────────────────▼──────────────────┐
│          Sistema operativo          │
└─────────────────────────────────────┘
```

## Implementación actual

La primera entrega contiene un núcleo Rust independiente de cualquier toolkit gráfico:

- `ProcessInfo`: modelo normalizado con PID, nombre, CPU, memoria y estado.
- `ProcessManager`: conserva una instancia de `sysinfo::System` para refrescar las métricas.
- `filter_processes`: búsqueda por nombre o PID.
- `sort_processes`: ordenamiento por nombre, PID, CPU o memoria.
- `main.rs`: listado temporal por terminal para inspección manual.

## Modelo de proceso

| Campo | Representación | Significado |
|---|---|---|
| PID | `u32` | Identificador del proceso |
| Nombre | `String` | Nombre visible normalizado |
| CPU | `Option<f32>` | Porcentaje informado por sysinfo |
| Memoria | `u64` | Bytes informados por sysinfo |
| Estado | `Option<String>` | Estado disponible convertido a texto |

Los valores de CPU dependen de las mediciones y del intervalo entre actualizaciones. La memoria representa la métrica que expone la biblioteca y el sistema; no debe confundirse automáticamente con memoria privada o memoria residente equivalente entre plataformas.

## Actualización

El llamador controla cuándo se refrescan los procesos. No debe invocarse el muestreo en cada fotograma de la interfaz. La futura capa de aplicación deberá coordinar una frecuencia conservadora, evitar consultas simultáneas y mantener la interfaz receptiva.

## Seguridad y permisos

La implementación actual solo consulta procesos; no incluye operaciones de finalización. Cuando se agreguen, deberán estar separadas de la lectura, requerir una solicitud explícita y confirmación, respetar permisos y comunicar errores. Nunca se finalizarán procesos automáticamente.

## Portabilidad

sysinfo proporciona una abstracción multiplataforma para recopilar información, pero la presencia de esa dependencia no demuestra que la aplicación completa esté validada en todos los sistemas. Linux será la primera plataforma de prueba. Windows y macOS necesitarán pruebas específicas.

## Interfaz gráfica

Iced continúa como candidato, pero no se ha incorporado ni elegido definitivamente. La interfaz deberá consumir los modelos y operaciones del núcleo sin realizar consultas directas al sistema desde los componentes visuales.

---

# Architecture

> **Status:** initial core implemented; the UI and several layers remain pending.

## Goal

Separate the graphical interface, application logic, and operating-system integration so core behavior can be tested without a GUI and future portability remains practical.

## Target architecture

The intended design has three main layers: a UI for presentation and user input, an application layer for view state and coordination, and a system-information layer for process inspection and platform-specific operations.

## Current implementation

The initial Rust core is independent from any GUI toolkit. It includes a normalized `ProcessInfo` model, a persistent `sysinfo::System` sampler in `ProcessManager`, search by process name or PID, sorting by name/PID/CPU/memory, and a temporary terminal listing.

## Process model and metrics

PID is represented as `u32`, the process name as `String`, CPU as an optional percentage, memory as bytes, and status as optional text. CPU values depend on sampling and refresh intervals. Memory is the metric exposed by the library and operating system; it must not be assumed to mean the same thing as private or resident memory on every platform.

## Refresh and safety

The caller controls refresh timing; the sampler must not run on every UI frame. The current implementation only inspects processes and does not terminate them. Any future process-management operation must require explicit user intent and confirmation.

## Portability and UI

Linux is the first testing target. Windows and macOS require platform-specific validation. Iced remains a candidate GUI toolkit and has not been adopted.
