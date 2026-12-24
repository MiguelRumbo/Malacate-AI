# Rendimiento, antes y después

- Fecha: 2026-12-24
- Con qué: programa de versión final en Linux (4 núcleos, sin tarjeta gráfica), IAs simuladas, 93 hilos, 360,000 eventos y unas 30 copias de Git de verdad.

| Qué | Antes | Después |
|---|---|---|
| Abrir la app hasta ver algo | 0.9 s | 0.9 s |
| Mapa de «Trabajo» | 5.9 s | 1.4 s |
| Abrir un hilo | 0.04 s | 0.04 s |
| Escribir en la caja, casi siempre por debajo de | 9 ms | 10 ms |
| Vista de Trabajo y de Consumo, dibujar | 0.03 y 0.05 s | 0.04 y 0.04 s |
| Memoria | 518 MB | 508 MB |

Todo lo demás que pide la pantalla contesta en 40 ms o menos. Las diferencias pequeñas son ruido.

**Qué era:** el mapa revisaba las copias de una en una y le pedía a Git los últimos commits de cada una sin usarlos. Ahora revisa hasta ocho a la vez y no los pide. En esta máquina abrir `git` es más lento que en una normal, así que ahí el mapa debería tardar menos, antes y después.

**También:** la consulta de «quién sigue» leía todos los turnos; ahora tiene índice.

**Sin medir:** Windows, macOS, tarjeta gráfica y IAs reales.

**Queda para después:** el texto en vivo guarda hasta dos filas por segundo; se podrían juntar al terminar el turno.
