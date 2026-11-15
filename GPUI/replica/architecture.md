# Arquitectura

Aplicación Rust/GPUI independiente en esta carpeta. Usa por ruta la misma copia de GPUI y `bookos-ui` que la plantilla. No emplea WebView.

- `main.rs`: estado de la ventana, navegación, órdenes y actualización de las vistas.
- `vistas.rs`: seis pantallas, reloj, selectores y ajustes.
- `dialogos.rs`: edición de alarmas, búsqueda de ciudades y selección de sonidos.
- `modelo.rs`: persistencia compatible, cronómetro monotónico, temporizador y calendario de alarmas.
- `idioma.rs`: selección automática y diccionarios español/inglés.
- `servicios.rs`: audio propio, notificaciones, explorador y D-Bus fuera del hilo de la interfaz.
- `comprobacion.rs`: control local de pruebas, excluido salvo compilación explícita con su feature.

El reloj usa la zona local del sistema; las ciudades usan la base IANA de chrono-tz, con horario de verano. El cronómetro usa Instant. La cuenta atrás conserva un plazo absoluto con SystemTime, como Date.now en el original, para incluir el tiempo en suspensión. Las alarmas usan tiempo de calendario.

La configuración sigue en `$XDG_CONFIG_HOME/bookos-clock/state.json` (normalmente `~/.config/bookos-clock/state.json`). Los sonidos permanecen en `sounds/`. El idioma se obtiene de `bookos/settings.json` (`AppLanguage`) y después de `LC_ALL`, `LC_MESSAGES` o `LANG`; español es la reserva para otros idiomas. No hay selector de idioma dentro de la app.
