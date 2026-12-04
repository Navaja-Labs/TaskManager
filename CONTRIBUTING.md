# Contributing / Cómo contribuir

## English

Thank you for considering a contribution to Navaja Task Manager!

### Before you start

- Read the [README](README.md), [roadmap](ROADMAP.md), and [architecture notes](docs/ARCHITECTURE.md).
- Check existing issues and pull requests.
- For substantial changes, open an issue first to discuss the design.
- Keep changes focused and avoid unrelated refactors.

### Project status

This repository is in its documentation and design phase. Application source code, build instructions, dependencies, and supported-platform guarantees have not been established.

### Workflow

1. Fork the repository.
2. Create a descriptive branch, such as `docs/improve-readme` or `feat/process-filtering`.
3. Make a focused change.
4. Add or update tests when executable code exists and behavior changes.
5. Update documentation when behavior, configuration, or architecture changes.
6. Run the checks documented by the project once available.
7. Open a pull request explaining motivation, implementation, testing, and trade-offs.

### Code expectations

- Prefer clear, idiomatic Rust.
- Handle errors explicitly.
- Isolate platform-specific code behind clear interfaces.
- Avoid unnecessary background polling and expensive UI updates.
- Treat process-management operations as potentially disruptive.
- Never commit credentials, personal data, or machine-specific configuration.

### Commit messages

Use short, imperative messages, for example: `docs: improve architecture guide`, `feat: add process list model`, `fix: handle unavailable metrics`.

### Reporting issues

Use the issue templates when available. Include reproduction steps, expected and actual behavior, and relevant environment details. Remove private information from logs.

By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

---

## Español

¡Gracias por considerar contribuir a Navaja Task Manager!

### Antes de comenzar

- Lee el [README](README.md), la [hoja de ruta](ROADMAP.md) y la [documentación de arquitectura](docs/ARCHITECTURE.md).
- Revisa los issues y pull requests existentes.
- Para cambios importantes, abre primero un issue para conversar sobre el diseño.
- Mantén los cambios enfocados y evita refactorizaciones que no estén relacionadas.

### Estado del proyecto

Este repositorio está en la fase de documentación y diseño. Todavía no se han establecido el código de la aplicación, las instrucciones de compilación, las dependencias ni las garantías de plataformas compatibles.

### Flujo de contribución

1. Crea un fork del repositorio.
2. Crea una rama descriptiva, por ejemplo `docs/mejorar-readme` o `feat/filtro-procesos`.
3. Realiza un cambio concreto.
4. Añade o actualiza pruebas cuando exista código ejecutable y cambie su comportamiento.
5. Actualiza la documentación cuando cambien el comportamiento, la configuración o la arquitectura.
6. Ejecuta las verificaciones documentadas cuando estén disponibles.
7. Abre un pull request explicando la motivación, implementación, pruebas y compromisos técnicos.

### Expectativas de código

- Prefiere Rust claro e idiomático.
- Gestiona los errores explícitamente.
- Aísla el código específico de cada plataforma mediante interfaces claras.
- Evita consultas innecesarias en segundo plano y actualizaciones costosas de la interfaz.
- Trata las operaciones de gestión de procesos como acciones que pueden interrumpir el sistema.
- Nunca incluyas credenciales, datos personales ni configuraciones específicas de tu equipo.

### Mensajes de commit

Usa mensajes breves y en modo imperativo, por ejemplo: `docs: improve architecture guide`, `feat: add process list model`, `fix: handle unavailable metrics`.

### Reportar problemas

Utiliza las plantillas de issues cuando estén disponibles. Incluye pasos para reproducir el problema, comportamiento esperado y real, e información relevante del entorno. Elimina los datos privados de los registros.

Al participar, aceptas seguir el [Código de conducta](CODE_OF_CONDUCT.md).
