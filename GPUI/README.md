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

Los datos permanecen en `~/.config/bookos-clock/state.json` y `sounds/`, respetando `XDG_CONFIG_HOME`. El tema sigue al escritorio y la paleta a Ajustes; el interruptor de paleta afecta solo a esta aplicación. Las alarmas y los temporizadores requieren que la aplicación esté abierta, igual que en Tauri.

Las evidencias, comprobaciones y diferencias están en `replica/`. La feature `comprobacion` habilita exclusivamente el control de pruebas locales mediante `BOOKOS_CLOCK_PRUEBA`; el binario normal no contiene ese control.

Para repetir los flujos de ventana en los dos idiomas:

```sh
cargo build --locked --features comprobacion --manifest-path GPUI/Cargo.toml
python3 GPUI/tests/flujos_ui.py
```

Estas pruebas necesitan Wayland/Vulkan y usan datos temporales. Después se puede recompilar sin `--features comprobacion` para retirar el control de pruebas del binario.

La igualdad visual estricta sigue pendiente: faltan el desenfoque modal, que este GPUI no ofrece, y la previsualización del destino durante el gesto descrita en el HIG. Las diferencias, las capturas y los límites de verificación externa están documentados en `replica/parity.md`.
