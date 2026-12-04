# Arquitectura

> **Estado:** diseño propuesto. Este documento describe la organización prevista; no representa código implementado.

## Objetivo

Separar la interfaz gráfica, la lógica de aplicación y la comunicación con el sistema operativo. Así será posible probar la lógica sin depender de la interfaz y facilitar la portabilidad futura.

## Diseño general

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

## Responsabilidades

### Interfaz gráfica
- Presentar procesos y datos disponibles.
- Permitir buscar, ordenar, seleccionar y solicitar acciones.
- Mostrar estados de carga, ausencia de datos y errores.
- No ejecutar directamente operaciones del sistema.
- Evitar redibujados y animaciones innecesarios.

### Capa de aplicación
- Mantener el estado de la vista y la selección.
- Aplicar filtros y ordenamiento.
- Coordinar actualizaciones sin bloquear la interfaz.
- Comprobar que una acción siga correspondiendo al proceso seleccionado.
- Traducir errores técnicos a mensajes comprensibles.

### Capa de información del sistema
- Consultar procesos y métricas disponibles.
- Normalizar los datos en modelos independientes de la plataforma.
- Gestionar permisos insuficientes y procesos que desaparezcan.
- Separar operaciones de consulta de acciones que modifican procesos.
- Proporcionar adaptadores específicos para cada sistema operativo.

## Modelo conceptual de proceso

| Campo | Descripción |
|---|---|
| PID | Identificador del proceso |
| Nombre | Nombre visible |
| CPU | Métrica de uso disponible |
| Memoria | Memoria atribuida según la métrica disponible |
| Estado | Estado del proceso, si está disponible |
| Usuario | Propietario, si está disponible y permitido |

Los campos opcionales deben representar explícitamente los datos no disponibles. Las métricas deberán documentar unidades, significado y limitaciones por plataforma.

## Actualización de información

La frecuencia de actualización será configurable y conservadora. Se evitará crear un hilo por proceso, consultar en cada fotograma, ejecutar actualizaciones simultáneas innecesarias o bloquear la interfaz durante consultas al sistema.

La estrategia definitiva se elegirá después de medir el coste real de las consultas.

## Seguridad y permisos

La consulta básica no debe requerir privilegios elevados globales. Las acciones de finalización estarán separadas de la lectura de procesos, requerirán una solicitud explícita y comunicarán los errores. Nunca se finalizarán procesos automáticamente.

## Portabilidad

Linux será la primera plataforma objetivo. El núcleo utilizará modelos independientes del sistema operativo y las operaciones específicas se implementarán mediante adaptadores. Windows y macOS solo se declararán compatibles cuando existan implementaciones y pruebas reales.

## Tecnologías en evaluación

Rust es el lenguaje previsto. Iced es candidato para la interfaz y sysinfo está en evaluación para consultar procesos. Antes de adoptar dependencias se revisarán licencia, mantenimiento, compatibilidad, API y coste en compilación y ejecución.

---

# Architecture

> **Status:** proposed design. This document describes the intended structure, not implemented code.

## Goal

Separate the graphical interface, application logic, and operating-system integration. This allows core logic to be tested independently and makes future portability easier.

## High-level design

```text
┌─────────────────────────────────────┐
│             User interface          │
│ List · search · controls            │
└──────────────────┬──────────────────┘
                   │ events and state
┌──────────────────▼──────────────────┐
│          Application layer          │
│ Selection · filters · sorting       │
│ Refresh coordination                │
└──────────────────┬──────────────────┘
                   │ models and interfaces
┌──────────────────▼──────────────────┐
│        OS information layer         │
│ Processes · metrics · permissions   │
│ Platform adapters                   │
└──────────────────┬──────────────────┘
                   │
┌──────────────────▼──────────────────┐
│          Operating system           │
└─────────────────────────────────────┘
```

## Responsibilities

The UI presents process data and requests actions but does not call system operations directly. The application layer owns view state, selection, filtering, sorting, refresh coordination, and user-friendly error translation. The system layer retrieves process data, normalizes platform-specific values, handles permission restrictions and disappearing processes, and isolates platform-specific operations.

## Conceptual process model

| Field | Description |
|---|---|
| PID | Process identifier |
| Name | Display name |
| CPU | Available CPU-use metric |
| Memory | Memory attributed according to the available metric |
| State | Process state, when available |
| User | Owner, when available and permitted |

Unavailable optional fields must be represented explicitly. Metric units, meaning, and platform limitations must be documented.

## Refresh strategy

Refresh frequency should be configurable and conservative. Avoid one thread per process, polling every UI frame, unnecessary concurrent refreshes, and blocking the UI during system queries. The final strategy will be chosen after measuring query cost.

## Security and permissions

Basic inspection should not require global elevated privileges. Termination actions must be separate from process listing, explicitly requested, and report errors. Processes must never be terminated automatically.

## Portability

Linux is the first target. Core models should remain platform-independent, while platform-specific operations live behind adapters. Windows and macOS will only be supported after real implementations and tests exist.

## Technologies under evaluation

Rust is planned. Iced is a GUI candidate and sysinfo is being evaluated for process access. Review dependency licenses, maintenance, compatibility, API, and build/runtime cost before adoption.
