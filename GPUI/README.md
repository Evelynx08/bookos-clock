# Reloj de BookOS en GPUI

Migración nativa de BookOS Clock 0.6.2, basada en `../../plantilla-gpui`. Mantiene las seis vistas y lee los datos de la versión Tauri. El idioma se elige automáticamente desde Ajustes de BookOS y la configuración regional; no hay un selector local.

```sh
cargo run --locked --manifest-path GPUI/Cargo.toml
cargo test --locked --manifest-path GPUI/Cargo.toml
cargo clippy --locked --all-targets --all-features --manifest-path GPUI/Cargo.toml -- -D warnings
cargo fmt --check --manifest-path GPUI/Cargo.toml
```

Desde esta carpeta se puede omitir `--manifest-path GPUI/Cargo.toml`. Requiere las carpetas hermanas `plantilla-gpui` y `fonts/vendor/gpui` con las que se distribuye el proyecto.

El binario se genera en `GPUI/target/debug/bookos-clock`. Para producción, `cargo build --release --locked --manifest-path GPUI/Cargo.toml`. `GPUI/empaquetar.sh` prepara un RPM en `GPUI/paquetes/` sin instalarlo.

Necesita una sesión Wayland con Vulkan. Los avisos usan `notify-send`; el audio usa `canberra-gtk-play` o `paplay` (y `ffplay` como alternativa para audios importados). Para respetar el silencio usa `pactl`. La importación abre `bookos-explorer`. La isla usa `org.bookos.Desktop`; la aplicación funciona sin la isla fuera de BookOS.

Los datos permanecen en `~/.config/bookos-clock/state.json` y `sounds/`, respetando `XDG_CONFIG_HOME`. El tema sigue al escritorio y la paleta a Ajustes; el interruptor de paleta afecta solo a esta aplicación. Las alarmas y los temporizadores pertenecen a un proceso de sesión independiente
(`bookos-clock --servicio`): cerrar la ventana no los cancela. Las notificaciones
permiten detener y posponer sin abrir Reloj; los controles de la isla siguen
funcionando. El cronómetro continúa siendo propio de la ventana.

La aplicación inicia el servicio si hace falta. El RPM incluye una unidad de
usuario de systemd y una entrada de autoarranque XDG para recuperar las alarmas
al iniciar sesión, aunque no se abra la ventana. En desarrollo se usa el mismo
binario mediante un proceso auxiliar; `--segundo-plano` asegura su arranque sin
abrir ninguna ventana. Solo puede existir un servicio por directorio de datos.

El temporizador, sus pausas, las alarmas pospuestas y el último chequeo se guardan
junto con el estado existente mediante archivo temporal, sincronización y
renombrado. Un JSON ilegible no se sustituye por datos vacíos. La versión Tauri
no debe ejecutarse a la vez: desconoce los campos nuevos de ese archivo.

Al reanudar, el servicio detecta los vencimientos transcurridos y avisa una vez
por alarma pendiente; una repetición perdida durante varios días no genera un
aviso por cada día. No programa el encendido ni despierta el equipo suspendido:
los avisos llegan al reanudar o al volver a iniciar sesión. No puede avisar con
el equipo apagado ni sin una sesión de usuario activa.

Las evidencias, comprobaciones y diferencias están en `replica/`. La feature `comprobacion` habilita exclusivamente el control de pruebas locales mediante `BOOKOS_CLOCK_PRUEBA`; el binario normal no contiene ese control.

Para repetir los flujos de ventana en los dos idiomas:

```sh
cargo build --locked --features comprobacion --manifest-path GPUI/Cargo.toml
python3 GPUI/tests/servicio.py
python3 GPUI/tests/flujos_ui.py
```

Las pruebas de ventana necesitan Wayland/Vulkan y usan datos temporales. Sus
coordenadas suponen una ventana de 920 × 640: el compositor debe abrirla en modo
normal. Se comprobaron en una sesión BookOS anidada con configuración temporal,
sin cambiar la preferencia del escritorio del usuario. Después se puede recompilar sin `--features comprobacion` para retirar el control de pruebas del binario.

La igualdad visual estricta sigue pendiente: faltan el desenfoque modal, que este GPUI no ofrece, y la previsualización del destino durante el gesto descrita en el HIG. Las diferencias, las capturas y los límites de verificación externa están documentados en `replica/parity.md`.

La prueba de servicio utiliza datos temporales, procesos auxiliares de audio y
notificaciones simulados, y ninguna conexión gráfica. Comprueba persistencia,
instancia única, alarmas vencidas, pausas, datos ilegibles y recuperación después
de detener temporalmente el proceso con SIGSTOP/SIGCONT. Esto comprueba el salto
de tiempo sin suspender el ordenador del usuario; no certifica una suspensión
física del hardware.
