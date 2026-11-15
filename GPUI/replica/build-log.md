# Registro de construcción

Fecha: 31-10-2026. Implementación y recursos guardados exclusivamente en `GPUI/`. Se ha reutilizado por ruta `plantilla-gpui/bookos-ui` y la misma copia de GPUI, sin modificar esos proyectos.

| Pantalla | Resultado | Evidencia |
|---|---|---|
| S01 | Hora y fecha, próxima alarma, 12/24 h, segundos, claro/oscuro, F11/Escape, mínimo 520×420 | `clone-screens/S01-*.png` |
| S02/D01 | Crear, editar, activar/desactivar, eliminar; repetición, sonido, aviso y posponer | `crud.json`, D01/D05, pruebas Rust y de ventana |
| S03/D02 | Catálogo bilingüe, búsqueda sin acentos, vacío/sin resultados, añadir y borrar | `crud.json`, S03/D02 |
| S04 | Marcha, pausa estable, vueltas con mínimos/máximos y reinicio | S04, pruebas de ventana es/en |
| S05 | Selección escrita y rueda, pausa/reanudar, vencimiento, posponer/cancelar, duración cero | S05, pruebas Rust/de ventana e `integracion-isla.json` |
| S06/D03/D04 | Ajustes persistentes, paleta opcional, sonidos propios/sistema y selector BookOS | S06/D03/D04, `integracion-audio.json`, `selector-nativo.txt` |

Validación ejecutada: compilación debug normal y con control de pruebas; 8 pruebas Rust aprobadas; flujos completos de ventana en es/en aprobados; Clippy con `-D warnings`; rustfmt; desktop-file-validate; bash -n; rpmspec --parse. Se ha comprobado en archivo la persistencia compatible con Tauri.

Las capturas inglesas inicialmente tomadas con la ventana minimizada se descartaron y se repitieron con una ventana visible. La captura de tamaño mínimo se encuadró usando la posición real de la ventana, que no se recentra al reducirla.

No se ha instalado el paquete ni alterado la configuración personal del usuario. Las diferencias y límites restantes están en `bugs.md` y `parity.md`.
