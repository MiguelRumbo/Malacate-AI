# 0056: Una comprobación que GitHub no empezó no es un fallo

- Estado: aceptado
- Fecha: 2026-12-29
- Decisores: [MiguelRumbo] que no gaste turnos en eso; [Claude] cómo se reconoce
- Afecta a: github 0.4.0, agenda 0.3.0

## Contexto y problema

Con un pago pendiente o el límite de gasto alcanzado, GitHub marca la comprobación como fallada sin haberla corrido. La vigilancia ([ADR 0055](0055-vigilar-un-pull-request.md)) le escribía al hilo y gastaba un turno en algo que el código no puede arreglar.

## Decisión

- Al ver un pull request abierto, por cada comprobación de Actions que falló se pregunta por su trabajo, hasta 10. **Sin pasos y sin equipo que lo corriera, no empezó.**
- Sale como `NoArrancaron`, aparte de `Fallo`. Tampoco deja unir como listo.
- La vigilancia no le escribe al hilo: lo dice en «Te necesita». Si a la vez falló otra de verdad, le escribe solo de esa.
- Si GitHub no contesta sobre el trabajo, se queda como fallo.

No se lee el texto con que GitHub lo explica: está en inglés y puede cambiar.

## Consecuencias

- Una consulta más por cada comprobación fallada. No gasta cuota de IAs.
- La lista de pull requests no pregunta: ahí sigue saliendo como fallada hasta abrirlo.
