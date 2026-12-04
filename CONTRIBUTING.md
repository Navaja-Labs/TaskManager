# Contributing / Cómo contribuir

## English
Thank you for considering a contribution! Before starting, read the [README](README.md), [roadmap](ROADMAP.md), and [architecture](docs/ARCHITECTURE.md). Check existing issues and pull requests; discuss substantial changes in an issue first.

### Current status
This repository is in the documentation and design phase. There is no application source code or established build process yet.

### Workflow
1. Fork the repository and create a descriptive branch.
2. Make a focused change; avoid unrelated refactors.
3. Add or update tests when executable code exists and behavior changes.
4. Update documentation when behavior or architecture changes.
5. Run available project checks and open a pull request explaining motivation, changes, and testing.

### Expectations
Write clear, idiomatic Rust; handle errors explicitly; isolate platform-specific code; avoid unnecessary polling; never commit credentials, personal data, or machine-specific configuration. Process-management actions must be treated as potentially disruptive.

Use concise commit messages, e.g. `docs: improve architecture guide`. Report issues with reproduction steps, expected and actual behavior, and environment details. Remove private information from logs.

By contributing, you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).

---

## Español
¡Gracias por considerar contribuir! Antes de comenzar, lee el [README](README.md), la [hoja de ruta](ROADMAP.md) y la [arquitectura](docs/ARCHITECTURE.md). Revisa los issues y pull requests existentes; conversa primero en un issue sobre los cambios importantes.

### Estado actual
Este repositorio está en la fase de documentación y diseño. Todavía no existe código de la aplicación ni un proceso de compilación establecido.

### Flujo de trabajo
1. Crea un fork y una rama con un nombre descriptivo.
2. Realiza un cambio concreto; evita refactorizaciones no relacionadas.
3. Añade o actualiza pruebas cuando exista código ejecutable y cambie su comportamiento.
4. Actualiza la documentación cuando cambie el comportamiento o la arquitectura.
5. Ejecuta las verificaciones disponibles y abre un pull request explicando la motivación, los cambios y las pruebas.

### Expectativas
Escribe Rust claro e idiomático; gestiona los errores explícitamente; aísla el código específico de cada plataforma; evita consultas innecesarias; nunca incluyas credenciales, datos personales ni configuraciones específicas de tu equipo. Las acciones sobre procesos deben tratarse como potencialmente disruptivas.

Usa mensajes de commit concisos, por ejemplo: `docs: improve architecture guide`. Reporta problemas con pasos para reproducirlos, comportamiento esperado y real, e información del entorno. Elimina datos privados de los registros.

Al contribuir, aceptas el [Código de conducta](CODE_OF_CONDUCT.md).
