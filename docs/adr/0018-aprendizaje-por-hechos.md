# 0018: El aprendizaje recibe hechos y escribe reglas

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] aprendizaje continuo que ajuste solo donde es seguro ([ADR 0008](0008-aprendizaje-continuo.md)); [Claude→MiguelRumbo] con qué ajustes empezar y la forma del contrato
- Afecta a: aprendizaje 0.1.0 (nuevo), proyectos 0.4.0, hilos, reparto, app

## Contexto y problema

El ADR 0008 decidió contar y no llamar a un modelo. Faltaba decir de dónde salen los hechos, cómo se aplica un ajuste y con cuáles se empieza.

## Decisión

1. **`hilos` entrega un `Hecho` por turno terminado**: IA, modelo, tarea, quién la eligió y cómo acabó. No lleva texto, así que nada escrito en un repo o por una IA puede crear un ajuste.
2. **Un ajuste es una regla del proyecto** con origen «aprendida». `reparto` sigue siendo la única puerta. Si una regla de la persona vale para la misma tarea, las aprendidas no cuentan, aunque sean más específicas.
3. **Se empieza con tres ajustes:** documentar con la IA a la que le sobra cuota (solo), dejar puesto lo que la persona siempre elige (solo) y empezar el código con otra IA cuando a una se le acaba la cuota (pregunta).
4. **Dos vigilancias:** un ajuste que falla tres veces seguidas se apaga, y un modelo nuevo cuenta desde cero.
5. **Quedan fuera** los ajustes que necesitan saber si las pruebas pasaron o si un cambio sirvió. La app todavía no registra ese hecho, y «la IA terminó» no lo prueba.

6. **Solo cambia el reparto, en una transacción** (`proyectos` 0.4.0, `cambiar_reparto`). Agregado el mismo día tras la auditoría: reescribir las reglas enteras podía devolver una IA quitada o el modo Auto.

## Consecuencias

- La pantalla dice con claridad qué no puede saber aún: quién programa mejor.
- Subir el esfuerzo tras un fallo de pruebas llega cuando exista esa señal (etapa 5, pipelines).
- El que pausa el consumo no pausa el aprendizaje, ni al revés: son datos distintos y cada uno se borra aparte.
