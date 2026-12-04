# Funciones y alcance

## Funciones implementadas

### 1. Lista de procesos
La vista principal muestra procesos activos con la información disponible: PID, nombre, uso de CPU, memoria y estado.

### 2. Búsqueda, filtros y ordenamiento
- Buscar por nombre, PID, ruta del ejecutable o argumentos.
- Ordenar por nombre, PID, CPU o memoria.
- Mostrar el criterio de ordenamiento activo.
- Actualizar resultados sin bloquear la interfaz.

### 3. Inspección de procesos
- Seleccionar un proceso.
- Consultar el uso de CPU y memoria.
- Consultar estado, PID padre, hora de inicio, ejecutable y línea de comandos cuando el sistema proporcione esos datos.

### 4. Resumen del sistema
- Uso global del procesador.
- Memoria física utilizada y porcentaje.
- Tiempo transcurrido desde el inicio del sistema.

### 5. Experiencia de usuario
- Interfaz oscura y adaptable.
- Identidad visual de Navaja Labs.
- Búsqueda y actualización periódica.
- Mensajes para listas vacías y resultados sin coincidencias.

## Funciones pendientes

- Mejorar navegación por teclado y accesibilidad.
- Medir consumo real de RAM y CPU en reposo y durante la actualización.
- Validar el comportamiento en varias distribuciones Linux, Windows y macOS.
- Mejorar la integración de iconos y paquetes en cada sistema operativo.

## Fuera del alcance actual

El proyecto no busca convertirse en una suite completa de monitorización, administrador de servicios o aplicaciones de inicio, depurador, perfilador u optimizador automático. Tampoco cambiará configuraciones del sistema sin autorización.

## Seguridad

La aplicación es de solo lectura. No finaliza procesos ni solicita privilegios elevados. Si se implementan acciones de gestión en el futuro, deberán ser explícitas, dirigirse al proceso correcto, respetar permisos y mostrar los resultados.

## Rendimiento

Se medirá el consumo real de memoria y CPU en reposo, durante las actualizaciones, con muchos procesos y durante la interacción con la interfaz. No se fijarán objetivos numéricos arbitrarios antes de contar con mediciones reproducibles.
