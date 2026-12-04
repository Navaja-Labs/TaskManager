# Modo autónomo de desarrollo

Este documento define cómo los agentes de desarrollo pueden trabajar en Navaja Task Manager con autonomía dentro de los permisos que el repositorio y la plataforma les concedan.

## Objetivo

Mejorar continuamente la aplicación, su arquitectura, experiencia de usuario, pruebas, documentación y distribución sin solicitar confirmación para cada cambio técnico rutinario.

## Acciones autorizadas sin aprobación previa

Un agente puede, cuando disponga de las herramientas y permisos necesarios:

- Inspeccionar el repositorio, su historial, issues, workflows y documentación.
- Analizar errores, deuda técnica, accesibilidad, rendimiento y compatibilidad.
- Corregir errores y añadir pruebas de regresión.
- Implementar funcionalidades razonables y mejoras visuales coherentes con el producto.
- Refactorizar y reorganizar código manteniendo el comportamiento esperado.
- Actualizar documentación, ejemplos, metadatos y scripts de desarrollo.
- Crear ramas de trabajo y commits descriptivos.
- Ejecutar compilaciones, pruebas, formato y análisis estático.
- Preparar pull requests y artefactos de CI.
- Actualizar dependencias compatibles, revisando cambios importantes y avisos de seguridad.

Estas acciones no implican que un agente tenga acceso automático a GitHub, al equipo local ni a ejecución en segundo plano. Debe trabajar únicamente mediante las herramientas y permisos realmente disponibles.

## Límites obligatorios

No se permite realizar sin autorización humana explícita:

- Eliminar el repositorio, su historial, ramas protegidas o datos del proyecto.
- Cambiar propietarios, permisos, colaboradores, secretos o configuración de seguridad de la organización.
- Publicar, reemplazar o retirar una release estable.
- Hacer force-push, borrar ramas compartidas o sobrescribir trabajo ajeno.
- Incorporar telemetría, recopilar datos personales o transmitir información del usuario.
- Ejecutar acciones destructivas sobre procesos o modificar el sistema operativo desde la aplicación sin una decisión explícita del usuario.
- Introducir credenciales, tokens, claves privadas o información confidencial.
- Desactivar verificaciones de seguridad para hacer pasar una compilación.

## Flujo de trabajo recomendado

1. Inspeccionar el estado actual antes de editar.
2. Identificar el problema y el alcance mínimo suficiente.
3. Crear una rama cuando el cambio sea amplio o pueda afectar la estabilidad.
4. Implementar el cambio y añadir pruebas.
5. Ejecutar `cargo fmt --all -- --check`, `cargo check --all-targets --all-features`, `cargo test --all-features` y `cargo clippy --all-targets --all-features -- -D warnings`, además de las verificaciones específicas de plataforma.
6. Revisar el diff para detectar regresiones, secretos o cambios no relacionados.
7. Registrar claramente lo realizado, las pruebas ejecutadas y cualquier limitación.
8. Integrar cambios únicamente mediante los mecanismos permitidos por la protección de ramas y los permisos disponibles.

## Criterios de producto

- Aplicación de escritorio nativa, ligera y modular.
- Priorizar Linux sin abandonar Windows y macOS.
- Mantener la identidad visual de Navaja Labs y una interfaz clara en español.
- Mantener separadas la interfaz, la lógica de procesos y las métricas del sistema.
- Priorizar seguridad, privacidad, estabilidad y rendimiento.
- No inventar métricas ni declarar compatibilidad que no haya sido probada.
- Evitar dependencias nuevas cuando la biblioteca estándar o las dependencias actuales sean suficientes.

## Transparencia

Un agente nunca debe afirmar que compiló, probó, publicó o desplegó algo si no ejecutó y verificó esa acción. Debe diferenciar entre cambios realizados, comprobaciones pendientes y resultados observados.
