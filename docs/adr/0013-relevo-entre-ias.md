# 0013: Relevo entre IAs

- Estado: propuesto por [Claude], 2026-12-23. MiguelRumbo pidió construir el corte 1B; lo que sigue es cómo
- Fecha: 2026-12-23
- Decisores: [MiguelRumbo] que el trabajo siga con otra IA o espere y continúe solo; [Claude] el resto
- Afecta a: contratos de hilos 0.2.0, proyectos 0.2.0 y avisos 0.2.0; cuotas, reparto, contexto, git y consumo 0.1.0 (nuevos)

## Contexto y problema

En el corte 1A cada proyecto tiene una IA y, si llega a su límite, el hilo se detiene. Falta decidir quién sigue, qué recibe, qué pasa si ninguna puede y qué viaja de una empresa a otra.

## Decisión

1. **La lista del proyecto es el permiso.** Agregar una IA a la lista autoriza que reciba la conversación de ese proyecto. Un proyecto existente sigue con una sola IA hasta que la persona agregue otra.
2. **Sigue la misma IA mientras pueda.** Al volver la cuota de la primera no se regresa a ella, porque cada cambio gasta en contexto. Un interruptor del proyecto lo cambia.
3. **El relevo es el mismo mensaje con otra elección.** El turno agotado se cierra, `reparto` elige y se abre otro turno. No hay un camino aparte.
4. **El paquete lleva hechos, no un resumen:** objetivo, decisiones, estado de Git y los turnos más recientes completos que la IA que entra no vio, hasta 48 KB (unos 12,000 tokens). Dice qué quedó fuera. Las salidas de las acciones no viajan: ocupan mucho y la IA puede repetir la acción.
5. **Se guarda antes de enviarse** y se puede leer completo desde el nudo.
6. **Los secretos se tapan** al guardar la conversación y otra vez al armar el paquete. El mensaje original se conserva intacto solo hasta que su IA lo recibe.
7. **La espera es un estado del hilo**, no un reloj en memoria: sobrevive a cerrar la app. Si la hora pasó con la app cerrada, continúa al abrir. Cancelar deja el hilo interrumpido.
8. **Sin hora de reinicio no se espera.** Se le pregunta a la IA; si no la dice, el hilo se detiene y la persona decide.
9. **Un límite detiene a la IA entera**, aunque sea de un solo modelo. Es la opción prudente: no se sabe con certeza qué modelos comparten el límite.
10. **Sin la persona hay un tope:** 5 turnos por hora y 20 por día del mismo mensaje. Y vale el modo con menos libertad entre el que se pidió y el de hoy.
11. **El consumo se deduce de la conversación guardada**, con la misma función al terminar un turno y al abrir la app. Así entran los turnos del 1A y ninguno cuenta doble.

## Opciones descartadas

- Que la IA agotada escriba un resumen: ya no tiene cuota, y un resumen puede inventar.
- Mandar siempre toda la conversación: gasta más cuota en cada relevo y no cabe en las largas.
- Cambiar de IA ante cualquier error: escondería fallos que la persona debe ver.

## Consecuencias

- Una IA que entra puede repetir una acción que la anterior dejó a medias. El mensaje le pide revisar primero qué quedó hecho.
- Tapar secretos reconoce formas conocidas; uno sin forma reconocible puede pasar.
- El tope de 48 KB es una estimación. Se ajusta con uso real.
