# Cómo contribuir

¡Gracias por tu interés en contribuir a Navaja Task Manager! Queremos que los cambios sean claros, útiles y fáciles de revisar.

## Antes de empezar

1. Lee el [README](README.md), la [hoja de ruta](ROADMAP.md) y la [arquitectura](docs/ARCHITECTURE.md).
2. Busca issues y pull requests existentes para evitar duplicados.
3. Si el cambio afecta la arquitectura, incorpora una función importante o modifica varias plataformas, abre primero un issue para discutirlo.
4. Recuerda que el proyecto está en fase de planificación y documentación; todavía no existe una aplicación ejecutable.

## Flujo de trabajo

1. Haz un fork del repositorio.
2. Crea una rama descriptiva, por ejemplo: docs/mejorar-readme, feat/lista-procesos o fix/metricas.
3. Realiza cambios pequeños y enfocados.
4. Añade o actualiza pruebas cuando exista código y cambie su comportamiento.
5. Actualiza la documentación en español e inglés cuando corresponda.
6. Ejecuta las verificaciones disponibles y comprueba que no haya cambios ajenos.
7. Abre un pull request explicando el problema, la solución, las pruebas y las limitaciones.

## Criterios de calidad

- Escribe Rust idiomático, claro y mantenible.
- Gestiona los errores explícitamente.
- Separa la lógica principal del código específico de cada sistema operativo.
- Evita consultas periódicas y actualizaciones de interfaz innecesarias.
- Justifica las dependencias nuevas.
- No ejecutes acciones destructivas sobre procesos sin una solicitud explícita.
- No incluyas contraseñas, tokens, datos personales ni configuraciones privadas.

## Commits

Se recomiendan mensajes breves con prefijos como docs:, feat:, fix: y test:. Ejemplos: docs: mejorar la guía de desarrollo; feat: añadir modelo de procesos; fix: gestionar métricas no disponibles.

## Reportar problemas

Utiliza las plantillas de issues. Incluye pasos para reproducir el problema, resultado esperado y obtenido, y datos del entorno. Elimina nombres de usuario, rutas privadas, tokens y otros datos sensibles de registros y capturas.

## Pull requests

Cada pull request debe tener un propósito concreto. Explica qué cambió, por qué, cómo se comprobó y qué aspectos siguen pendientes. Si una verificación no pudo ejecutarse, indícalo; nunca afirmes que las pruebas pasaron si no se ejecutaron.

Al participar, aceptas respetar el [Código de conducta](CODE_OF_CONDUCT.md).

---

# Contributing

Thank you for your interest in contributing to Navaja Task Manager. We aim to keep changes clear, useful, and easy to review.

## Before you start

Read the README, roadmap, and architecture guide; check existing issues and pull requests; discuss architectural or cross-platform changes in an issue first. The project is still in its planning and documentation phase, with no executable application yet.

## Workflow

Fork the repository, create a descriptive branch, keep changes focused, add or update tests when behavior changes, update Spanish and English documentation where appropriate, run available checks, and open a pull request explaining the problem, solution, tests, and limitations.

## Quality standards

Write idiomatic and maintainable Rust, handle errors explicitly, isolate platform-specific code, avoid unnecessary polling and UI updates, justify new dependencies, require explicit user intent for destructive process actions, and never commit secrets or personal data.

## Commits, issues, and pull requests

Use concise commit prefixes such as docs:, feat:, fix:, and test:. Use issue templates and include reproduction steps, expected and actual results, and environment details. Remove private information from logs. Pull requests must explain what changed, why, how it was tested, and what remains incomplete. Never claim checks passed if they were not run.

By contributing, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
