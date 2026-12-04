# AGENTS.md — Navaja Task Manager

Antes de trabajar, lee `AUTONOMOUS_MODE.md`, `README.md`, `ROADMAP.md` y la documentación de `docs/` relacionada con el área que modificarás.

## Reglas de trabajo

- Puedes realizar cambios técnicos rutinarios sin pedir confirmación por cada archivo: bugs, tests, refactors, UI, documentación y mejoras de rendimiento.
- Inspecciona el código y el estado de Git antes de editar. No presupongas que la documentación está actualizada.
- Mantén Rust idiomático, módulos enfocados y errores explícitos.
- Añade pruebas para cambios de comportamiento y pruebas de regresión para bugs.
- Mantén el soporte multiplataforma; aísla las diferencias de Linux, Windows y macOS.
- No afirmes que una plataforma está validada si no se ejecutó su CI.
- Ejecuta formato, check, tests y Clippy antes de considerar terminado un cambio.
- Revisa el diff y evita cambios ajenos al objetivo.
- No añadas secretos, telemetría invasiva ni dependencias sin justificación.

## Límites que requieren autorización humana

No elimines repositorios, historial o ramas compartidas; no hagas force-push; no cambies permisos, propietarios o secretos; no publiques ni retires releases estables; no desactives controles de seguridad; no realices acciones destructivas sobre procesos o el sistema operativo.

## Comunicación

Resume los cambios, commits, pruebas realmente ejecutadas y limitaciones. Si una herramienta no está disponible o una acción requiere permisos que no tienes, dilo claramente y continúa con las tareas seguras que sí puedas completar.
