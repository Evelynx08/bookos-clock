# Comparación y límites

La migración conserva las seis vistas, los datos Tauri, alarmas, sonidos, cronómetro, cuenta atrás e idiomas automáticos. No se declara igualdad visual estricta 1:1.

Se han inspeccionado capturas reales en español e inglés, temas claro/oscuro, tamaño mínimo y pantalla completa. Los relojes de referencia y reconstrucción se capturaron en horas diferentes; las cifras y las fechas vivas no son un patrón de regresión de píxeles. Los controles de ventana, el texto sobre acento y la eliminación del selector local de tema siguen el HIG proporcionado.

## Comparación automática de disposición

El algoritmo compara densidad de bordes, no significado ni comportamiento. Un número alto no certifica una copia 1:1.

| Pantalla | Puntuación de disposición | Diferencia de altura |
|---|---:|---:|
| S01 | 77.4 | 0.0 % |
| S02 | 78.4 | 0.0 % |
| S03 | 78.8 | 0.0 % |
| S04 | 86.5 | 0.0 % |
| S05 | 69.6 | 0.0 % |
| S06 | 57.9 | 0.0 % |

La cobertura funcional conservadora está en `cobertura-funcional.md` y sus evidencias en `features.csv`. Las pruebas de integración controladas están identificadas expresamente: no se presentan como pulsaciones físicas de la isla ni como aceptación manual en el explorador.

## Prioridades pendientes

1. Desenfoque modal: la copia GPUI utilizada no dispone de backdrop blur de elementos; requiere soporte en su renderizador. Se conserva el oscurecimiento.
2. Tarjeta de destino del gesto del HIG: la navegación horizontal está implementada y probada; la previsualización durante el recorrido sigue pendiente. El original tampoco la ofrece.
3. Verificación manual de las acciones físicas de la isla en el compositor instalado; el contrato y sus cuatro señales pasan en un bus aislado.
4. Aceptación de archivo en el explorador instalado; la apertura y los argumentos se probaron de verdad, y la aceptación/cancelación con un selector controlado.
5. Generación e instalación del RPM de producción: la definición y el script están validados; no se ha sustituido el paquete instalado ni compilado release.

No hay fallos S1/S2 conocidos pendientes en los flujos ejecutados. Las limitaciones visuales y de validación anteriores permanecen explícitas.
