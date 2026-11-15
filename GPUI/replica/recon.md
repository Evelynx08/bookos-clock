# Reconocimiento de Reloj

Fecha: 31-10-2026. Versión de referencia: 0.6.2. Migración autorizada por el propietario del repositorio; se conservan la marca y los recursos de la aplicación.

## Evidencias

| Fuente | Qué demuestra |
|---|---|
| `../../src/index.html` y `../../src/style.css` | Navegación superior, medidas, disposición, controles y estados visuales |
| `../../src/main.js` | Flujos, ajustes, temporización, alarmas y actividades de la isla |
| `../../src/cities.js` y `../../src/locales.js` | Catálogo de ciudades y textos disponibles |
| `../../src-tauri/src/main.rs` | Persistencia, audio, idioma y selector de archivos |
| `../../src-tauri/src/bookos_activity.rs` | Contrato D-Bus de actividades |
| `../../../plantilla-gpui/README.md` y `bookos-ui/src/` | Infraestructura GPUI que debe reutilizarse |
| `../../../BookOS-HIG/AI-DESIGN-SYSTEM.md` | Tema compartido, errores, notificaciones, controles e idiomas |
| `screens/*.png` | Pantallas originales ejecutadas con el frontend actual y el backend Tauri de desarrollo existente, con datos temporales |

## Pantallas y flujos observados

| Pantalla | Estados | Flujo |
|---|---|---|
| S01 Reloj | Hora, fecha, próxima alarma, pantalla completa | F01: iniciar, consultar hora, F11, Escape |
| S02 Alarmas | Vacío, lista, activada/desactivada | F02: añadir, editar hora/etiqueta/días/sonido, guardar, alternar, borrar |
| D01 Editor de alarma | Nueva, edición, selector de sonido | F03: elegir días, escuchar, importar o eliminar audio |
| S03 Mundial | Vacío, ciudades, diferencias horarias | F04: buscar ciudad/país, seleccionar, añadir, eliminar |
| D02 Ciudades | Búsqueda, selección, sin resultados | Parte de F04; catálogo de 111 ciudades |
| S04 Cronómetro | Parado, corriendo, pausado, vueltas | F05: iniciar, vuelta, pausar, reanudar y reiniciar |
| S05 Cuenta atrás | Selector, marcha, pausa, vencido | F06: escoger duración, iniciar, pausar/reanudar, cancelar/posponer |
| S06 Ajustes | Sonidos, silencio, duración, formato y navegación | F07: modificar, guardar, reiniciar y comprobar persistencia |

Los datos se conocen por el código fuente: alarmas (`hour`, `minute`, `label`, `days`, `enabled`, `lastFired`, `sound`), ciudades (`label`, `tz`) y ajustes. No se necesita inferir un esquema remoto.

## Decisiones

La fidelidad se contrasta con el original ejecutado. Las reglas explícitas del HIG prevalecen sobre defectos observados: sin robo de foco; idioma y tema automáticos; controles de ventana BookOS; errores visibles; interruptor de paleta dinámica; iconos SVG en lugar de banderas emoji. La selección de hora conserva el valor solicitado aunque el original muestra 00 al montar algunos diálogos.

No forman parte de esta migración la instalación en el sistema ni la sustitución del paquete Tauri. No se modifican la plantilla compartida ni el HIG.
