# Fallos reproducidos y limitaciones

## Corregidos

- **S2 — Foco perdido tras reiniciar el cronómetro.** El botón enfocado desaparecía y las flechas dejaban de navegar. La acción devuelve el foco al árbol de la ventana; la regresión está en la prueba de ventana en los dos idiomas.
- **S3 — Desplazamiento del fondo al recorrer un diálogo.** El evento de rueda llegaba a la página inferior. El overlay detiene su propagación después de la lista del diálogo.
- **S3 — Altura innecesaria en búsquedas con un resultado.** La lista de ciudades tenía altura fija; ahora se adapta al contenido hasta el límite de 360 px.
- **S3 — Sensibilidad del selector numérico.** Un evento pequeño cambiaba una unidad entera. Se acumula el recorrido y se respeta la altura de 44/56 px de cada número.

## Diferencias conocidas

- **Visual:** el GPUI suministrado no ofrece desenfoque de fondo de elementos. Los diálogos conservan oscurecimiento, radios y disposición, pero no el `backdrop-filter` del WebView. Verificado en `gpui/src/style.rs`, `gpui/src/elements/` y `gpui_wgpu/src/` de la dependencia utilizada.
- **Movimiento:** la navegación conserva pestañas, flechas y desplazamiento horizontal; entra con fundido según el HIG. Falta la tarjeta de destino que sigue al touchpad descrita en §2.8 del HIG. El original tampoco implementa esa previsualización.
- Las banderas emoji del catálogo se sustituyen por códigos de país para cumplir la prohibición de emojis del HIG. El tema y el idioma se controlan desde el sistema; el selector de tema que reaparecía en el original no se replica.

Estas diferencias impiden afirmar igualdad visual estricta 1:1. La migración funcional y la coincidencia de medidas se evalúan por separado de esas limitaciones.
