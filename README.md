# Bookos Clock

App reloj para Linux. Tauri + HTML/CSS/JS. Look gemelo de bookos-settings.

## Features

- Reloj mundial con varias ciudades (+ hora local destacada)
- Alarmas con repetición por día, notificación + sonido del sistema
- Cronómetro con vueltas (rápida/lenta)
- Cuenta atrás
- Modo pantalla completa (F11 / Esc)
- Tema claro/oscuro: auto (sigue KDE/GNOME) + override manual

## Build

```sh
cd src-tauri
cargo build --release
```

El binario sale en `src-tauri/target/release/bookos-clock`.

Dev:

```sh
cd src-tauri
cargo run
```

## Persistencia

Estado en `~/.config/bookos-clock/state.json` (alarmas, ciudades, tema).

## Deps runtime

- `libwebkit2gtk-4.1` (webview)
- `libnotify` / `notify-send` (alarmas)
- `libcanberra-gtk3` o `pulseaudio-utils` (sonido)
