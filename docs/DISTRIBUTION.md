# Distribución e instalación

Navaja Task Manager se distribuye como una aplicación de escritorio nativa. Para el uso cotidiano no se necesita Cargo ni una terminal.

## Linux x86_64

Las versiones incluyen dos formatos:

- **DEB:** instala el ejecutable, el acceso al menú de aplicaciones y el icono de Navaja Labs. Está dirigido a Debian, Ubuntu y distribuciones compatibles.
- **TAR.GZ:** contiene el ejecutable y los recursos de integración con el escritorio. Extrae el archivo y ejecuta `navaja-task-manager/navaja-task-manager`.

En CachyOS/Arch se recomienda utilizar el archivo TAR.GZ; el paquete DEB no es el formato nativo de esas distribuciones.

## Windows x86_64

Descarga el ZIP, extráelo y ejecuta `navaja-task-manager.exe`.

## macOS Apple Silicon

Descarga el TAR.GZ, extráelo y abre `Navaja Task Manager.app`. Esta compilación está dirigida a equipos Apple Silicon.

## Compilaciones automáticas

- Cada etiqueta Git que comience por `v` inicia compilaciones para las plataformas configuradas y publica un GitHub Release.
- La ejecución manual del flujo de trabajo genera artefactos de prueba, sin publicar una versión.
- Las compilaciones iniciales no están firmadas ni notarizadas. macOS puede mostrar advertencias de Gatekeeper y Windows puede mostrar una advertencia de editor desconocido.

## Compilar desde el código fuente

Consulta los requisitos de desarrollo en [Guía de desarrollo](DEVELOPMENT.md). En general:

```bash
cargo check
cargo test
cargo build --release
```
