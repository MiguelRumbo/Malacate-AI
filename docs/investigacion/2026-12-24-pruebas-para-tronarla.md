# Pruebas para tronar la app

- Fecha: 2026-12-24, sobre la rama `feat/etapas-3-en-adelante`
- En la ventana de Linux, con IAs simuladas y datos de prueba

## Lo que se intentó

| Prueba | Resultado |
|---|---|
| 669 clics al azar y 146 textos raros, en tres recorridos | Ninguna pantalla rota ni error en la consola |
| 540 llamadas al motor con datos basura, a 135 comandos | Todas contestaron en menos de 0.7 s; nada se cerró |
| Rutas que salen de la copia, un repositorio ajeno, `/etc` como copia, enlaces `javascript:` | Rechazadas |
| Pedir Sin freno sin haberlo encendido, abrir un hilo «a ciegas» desde la pantalla | Rechazado o ignorado |
| Leer archivos, abrir programas, salir a internet, `eval` y código ajeno desde la pantalla | Bloqueados |
| Mensajes rotos, repetidos y en desorden de las tres CLI: 36,000 | Uno cerraba el turno de Claude: **corregido** |
| Base de datos dañada | No abre, lo dice y no toca el archivo |
| Disco lleno | El mensaje se queda en la caja, la app sigue y la base queda sana |
| Contraste, nombres, tamaños y desbordes en 19 vistas, claro y oscuro, a 1440 × 900 y 960 × 600 | Cinco detalles, **corregidos** |

## Lo que se corrigió

1. **Un mensaje de 20 MB detenía la app unos 12 segundos.** Ahora hay un tope de 512 KB y se sugiere agregarlo como archivo.
2. **Un modelo que empieza con `-` llegaba a la CLI como si fuera una opción.** Ya no entra. Solo la propia pantalla podía mandarlo.
3. **Mil turnos en un hilo iban cada vez más lentos** por una consulta agregada este mismo día. Lleva índice.
4. En una ventana baja, Consumo y Ajustes quedaban fuera de la vista.
5. Los ejemplos dentro de los campos casi no se leían en el tema claro.
6. Los nombres cortados de la barra no se podían leer completos.
7. «Otro camino: …» no dejaba distinguir los hilos: ahora se numeran, «Pago (2)».
8. Un mensaje larguísimo ocupaba toda la conversación: se recorta y se puede ver completo.

## Lo que falta

- Windows, macOS y un lector de pantalla de verdad.
- Lo mismo con IAs reales, que son las que mandan lo inesperado.
- Si la base se daña, no hay de dónde recuperarla: es lo primero de la preparación para sincronizar.
