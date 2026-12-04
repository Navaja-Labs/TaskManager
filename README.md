# Navaja Task Manager

Administrador de tareas de escritorio, ligero y modular, desarrollado en Rust. Utiliza Iced para dibujar una interfaz nativa y `sysinfo` para consultar procesos y recursos del sistema.

## Funciones disponibles

- Resumen global de CPU, memoria RAM y tiempo activo.
- Lista de procesos con nombre, PID, consumo de CPU y memoria.
- Búsqueda por nombre, PID, ruta del ejecutable y argumentos.
- Ordenamiento por nombre, PID, CPU y memoria.
- Selección de procesos y panel de detalles.
- Actualización automática cada dos segundos.
- Interfaz oscura en español con identidad visual de Navaja Labs.
- Modo de solo lectura: no finaliza procesos ni solicita privilegios elevados.

## Tecnologías

- Rust 2021.
- Iced 0.12 para la interfaz gráfica.
- Tokio para el temporizador de actualización.
- sysinfo 0.33 para consultar el sistema.

## Descargas y distribución

El repositorio incluye compilaciones automatizadas para:

- Linux x86_64: paquete DEB y archivo TAR.GZ portable.
- Windows x86_64: ZIP con el ejecutable.
- macOS Apple Silicon: aplicación `.app` dentro de un TAR.GZ.

Las versiones se publican en [GitHub Releases](https://github.com/Navaja-Labs/TaskManager/releases). El flujo de publicación se activa con etiquetas Git que comiencen por `v`. Las compilaciones iniciales no están firmadas ni notarizadas.

Consulta [Distribución e instalación](docs/DISTRIBUTION.md) para conocer los formatos disponibles.

## Compilar y ejecutar

Se requiere Rust y Cargo. En Linux también se necesitan las bibliotecas de desarrollo que utiliza Iced/wgpu.

```bash
cargo check
cargo test
cargo run
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
```

## Estructura

- `src/gui/`: interfaz Iced, eventos y presentación.
- `src/application/`: estado de la aplicación y coordinación.
- `src/process/`: modelos, consulta, búsqueda y ordenamiento de procesos.
- `src/system/`: métricas globales del sistema.
- `assets/`: recursos visuales de Navaja Labs.
- `packaging/`: integración con el escritorio de Linux.
- `docs/`: arquitectura, desarrollo, funciones y distribución.

## Seguridad y compatibilidad

La aplicación es de solo lectura. No termina procesos ni modifica configuraciones del sistema. Linux es la primera plataforma de validación; Windows y macOS requieren pruebas específicas antes de declarar compatibilidad completa.

La licencia del proyecto sigue pendiente de decisión.

## Desarrollo autónomo asistido

El repositorio incluye [AGENTS.md](AGENTS.md) y [AUTONOMOUS_MODE.md](AUTONOMOUS_MODE.md), que establecen las instrucciones y límites para agentes de programación. Los agentes pueden realizar tareas técnicas rutinarias —analizar, corregir, implementar, refactorizar, probar y documentar— dentro de los permisos disponibles. Las acciones irreversibles, los cambios de permisos y la publicación o retirada de releases estables requieren autorización humana.

Para solicitar trabajo a un agente compatible, utiliza la frase **MODO AUTÓNOMO** y describe el objetivo. El agente debe inspeccionar el estado actual, implementar lo que pueda, ejecutar las comprobaciones disponibles y comunicar los resultados reales. Esta frase es una convención de instrucciones; no inicia por sí sola procesos en segundo plano ni concede permisos adicionales.
