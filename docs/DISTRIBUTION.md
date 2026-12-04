# Distribución / Distribution

**Español**

Navaja Task Manager se distribuye como aplicación nativa. No requiere abrir Cargo ni una terminal para su uso cotidiano.

## Linux x86_64

Las versiones publicadas incluyen:

- **DEB:** instala el paquete con el gestor de paquetes de Debian/Ubuntu y derivados.
- **TAR.GZ:** contiene el ejecutable y el archivo de integración con el menú de aplicaciones. Extrae el archivo y ejecuta `navaja-task-manager/navaja-task-manager`.

El paquete DEB instala el ejecutable en `/usr/bin` y el acceso de escritorio en `/usr/share/applications`. Puede instalarse en CachyOS/Arch mediante herramientas compatibles con paquetes DEB, aunque el formato recomendado para Arch es el archivo TAR.GZ o un paquete nativo futuro.

## Windows x86_64

Descarga el ZIP, extráelo y ejecuta `navaja-task-manager.exe`.

## macOS Apple Silicon

Descarga el TAR.GZ, extráelo y abre `Navaja Task Manager.app`. Esta compilación inicial está dirigida a Apple Silicon.

## Compilaciones automáticas

- Cada etiqueta Git que comience por `v` genera paquetes para las plataformas configuradas y publica un GitHub Release.
- La ejecución manual del workflow genera artefactos de prueba, sin publicar una versión.
- Las compilaciones no están firmadas ni notarizadas en esta etapa. macOS puede mostrar advertencias de Gatekeeper y Windows puede mostrar una advertencia de editor desconocido.

---

**English**

Navaja Task Manager is distributed as a native desktop application. Cargo and a terminal are not needed for normal use.

- **Linux x86_64:** DEB package and TAR.GZ portable archive.
- **Windows x86_64:** ZIP containing the standalone executable.
- **macOS Apple Silicon:** TAR.GZ containing a native `.app` bundle.

Tagging a commit with a version such as `v0.1.0` triggers platform builds and creates a GitHub Release. Manually running the workflow creates test artifacts only. Initial builds are not code-signed or notarized.
