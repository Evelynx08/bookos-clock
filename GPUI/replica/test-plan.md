# Validación

31-10-2026. Los datos de prueba se han guardado en directorios temporales, separados de las alarmas del usuario.

| Caso | Comprobación | Evidencia |
|---|---|---|
| F01-H1 | Seis vistas, F11 y Escape | `tests/flujos_ui.py`, capturas `clone-screens/` |
| F02-H1 | Crear alarma escribiendo hora, etiqueta y día; alternar activación | `tests/flujos_ui.py` en es/en |
| F02-E1 | Una sola emisión por minuto; desactivar alarma única | Prueba Rust de calendario |
| F02-E2 | Hora inexistente en primavera y repetida en otoño | Prueba Rust con Europe/Madrid |
| F03-H1 | Vista previa del sonido del sistema | Ejecución real sin error de proceso |
| F03-H2 | Importar, seleccionar y borrar un WAV; limpiar salida temporal | `integracion-audio.json`; selector controlado para aceptación |
| F03-E1 | Detener el audio propio conservando otro paplay | Dos procesos reales con WAV silencioso; `integracion-audio.json` |
| F03-N1 | Cancelación sin archivo de salida | Selector controlado, sin error ni cambio de preferencia |
| F03-N2 | Abrir el explorador real y terminarlo anormalmente | `selector-nativo.txt`, D04; error visible y temporal eliminado |
| F04-H1 | Buscar Londres/London y guardar Europe/London | `tests/flujos_ui.py` en es/en |
| F04-E1 | Diferencias de zona en verano e invierno | Prueba Rust con base IANA |
| F05-H1 | Iniciar cronómetro, registrar vueltas, pausa estable, reiniciar | Prueba de ventana y capturas de tres vueltas |
| F05-N1 | Navegar tras retirar el botón Reiniciar | Regresión incluida en `tests/flujos_ui.py` |
| F06-H1 | Escribir duración; iniciar, pausar, reanudar y cancelar | `tests/flujos_ui.py` en es/en |
| F06-E1 | Vencimiento único y exceso con signo; posponer 5 min | Prueba Rust y ejecución de ventana |
| F06-H2 | Publicación y acciones pause/resume/stop/snooze por D-Bus | `integracion-isla.json`; bus aislado con escritorio simulado, señales reales |
| F07-H1 | Archivo compatible con Tauri y claves antiguas | Prueba Rust; guardado comprobado desde ventana |
| F08-H1 | Idioma de BookOS, prioridad regional y reserva española | Pruebas Rust; ventanas es/en |

Comandos de validación:

```sh
cargo test --offline --locked --manifest-path GPUI/Cargo.toml
cargo clippy --offline --locked --all-targets --all-features --manifest-path GPUI/Cargo.toml -- -D warnings
cargo fmt --check --manifest-path GPUI/Cargo.toml
cargo build --offline --locked --features comprobacion --manifest-path GPUI/Cargo.toml
python3 GPUI/tests/flujos_ui.py
desktop-file-validate GPUI/data/bookos-clock.desktop
bash -n GPUI/empaquetar.sh
rpmspec --parse --define 'raiz /home/eve/Descargas/BookOS/bookos-clock/GPUI' GPUI/bookos-clock.spec
```

Las pruebas de ventana requieren la sesión Wayland/Vulkan y el binario compilado con `comprobacion`; usan únicamente la biblioteca estándar de Python. El binario normal se compila sin esa feature. No se ha instalado ningún paquete ni se ha sustituido la aplicación Tauri.

Límites: no se ha certificado la salida acústica mediante una grabación; se verificó el resultado de los procesos. La aceptación del archivo en el explorador real y la pulsación física de botones de la isla requieren interacción fuera de la ventana del reloj; sus contratos se probaron en condiciones controladas. No se presenta la simulación del escritorio como una prueba visual del compositor.
