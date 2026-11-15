# Diseño

Referencia: `BookOS-HIG/AI-DESIGN-SYSTEM.md`, consultada el 31-10-2026, y capturas del reloj original de esta misma fecha.

Ventana inicial 920×640; mínimo 520×420. Cabecera de 62 px y navegación superior segmentada. Contenido con 32 px de margen; reloj centrado; tarjetas de 25 px, diálogos de 26 px, controles de 14 px. Fuente Noto Sans, suministrada por la plantilla. Se conservan los pesos finos de los números del reloj original como estilo especializado de visualización horaria.

Los colores vienen de Tema/bookos-ui y palette.json; se usa tema_efectivo de org.bookos.Desktop y la apariencia GPUI cuando no está disponible. Se recarga al recuperar el foco. La paleta se puede desactivar para esta app; los colores semánticos siguen siendo los del HIG.

Controles de ventana: minimizar, maximizar/restaurar y cerrar, a la derecha, 28×28, glifo 16, separación de 4 px y margen derecho de 6 px. El modo completo oculta la navegación y permite recuperarla en el borde superior.
