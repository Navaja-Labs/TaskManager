# Funciones y alcance

> **Estado:** todas las funciones de este documento son propuestas. Ninguna se considera implementada hasta contar con código, pruebas y documentación de uso.

## Funciones principales

### 1. Lista de procesos
La vista principal mostrará procesos activos con la información que el sistema permita consultar:
- PID y nombre.
- Uso de CPU, si está disponible.
- Uso de memoria, indicando qué métrica se utiliza.
- Estado y usuario propietario, cuando estén disponibles.

### 2. Búsqueda, filtros y ordenamiento
- Buscar por nombre o PID.
- Ordenar por nombre, CPU o memoria.
- Mostrar el criterio de ordenamiento activo.
- Actualizar resultados sin bloquear la interfaz.
- Gestionar procesos que aparezcan o desaparezcan durante una consulta.

### 3. Gestión de procesos
- Seleccionar un proceso.
- Solicitar una acción de finalización compatible con el sistema.
- Confirmar las acciones disruptivas.
- Informar si la acción se completó o falló por permisos, estado del proceso u otra causa.

La aplicación no finalizará procesos automáticamente ni ocultará el efecto de una acción.

### 4. Resumen del sistema
Se contempla un resumen compacto de CPU y memoria. Se priorizará información útil para interpretar la lista de procesos, no una colección extensa de gráficas.

### 5. Experiencia de usuario
- Interfaz compacta, clara y consistente.
- Navegación mediante teclado.
- Estados vacíos, errores y datos no disponibles claramente identificados.
- Actualizaciones visuales sin animaciones innecesarias.
- Preferencias sencillas cuando exista una necesidad real.

## Fuera del alcance inicial

El proyecto no busca convertirse en una suite completa de monitorización, administrador de servicios o aplicaciones de inicio, depurador, perfilador, optimizador automático ni herramienta que cambie configuraciones sin autorización.

## Seguridad

Finalizar procesos puede causar pérdida de datos o interrumpir servicios. Las acciones deben ser explícitas, dirigirse al proceso correcto, respetar permisos y mostrar resultados. La consulta básica no debe exigir privilegios de administrador.

## Rendimiento

Se medirá el consumo real, incluyendo memoria y CPU en reposo, consumo durante actualizaciones, comportamiento con muchos procesos y respuesta de la interfaz. No se fijarán objetivos numéricos arbitrarios antes de contar con una versión medible.

---

# Features and Scope

> **Status:** all features in this document are proposals. None is considered implemented until code, tests, and usage documentation exist.

## Core features

The planned process list will show PID, name, available CPU and memory metrics, and optional state or owner information. Users should be able to search by name or PID, sort by name/CPU/memory, see the active sort order, and get responsive updates as processes appear or disappear.

Process management will allow users to select a process and request a supported termination action. Disruptive actions require confirmation, and the application must report success or failure. Processes will never be terminated automatically.

A compact CPU and memory overview is planned, along with keyboard navigation, clear empty/error/unavailable states, and a restrained interface.

## Initial non-goals

The project is not intended to become a full monitoring suite, service or startup manager, debugger, profiler, automatic optimizer, or tool that changes system settings without permission.

## Safety

Process termination can cause data loss or interrupt services. Actions must be explicit, target the correct process, respect permissions, and report outcomes. Basic inspection must not require administrator privileges.

## Performance

Measure actual idle CPU and memory use, refresh overhead, behavior with many processes, and UI responsiveness. Do not set arbitrary numerical targets before a measurable build exists.
