# 0017: Informes de consumo

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] ver el consumo por IA, modelo, esfuerzo, tarea y horario, y compararlo con la API ([ADR 0009](0009-consumo-local.md)); [Claude→MiguelRumbo] la forma del contrato
- Afecta a: consumo 0.2.0, hilos, app

## Contexto y problema

Desde la etapa 1 se mide cada turno, pero nadie puede verlo, pausarlo ni borrarlo.

## Decisión

Un solo método, `informe(filtro, por)`, devuelve el total y sus filas ya sumados. La pantalla no suma ni calcula dinero.

1. **Un turno pertenece entero al momento en que empezó**, en la hora de este equipo. Partirlo entre dos días obligaría a repartir tokens que no se sabe cuándo se gastaron.
2. **El dinero va en millonésimas de dólar enteras.** Nunca con decimales flotantes.
3. **El tipo de tarea es un dato, no una suposición.** Sale de lo que se dijo al pedir el trabajo o de los archivos cambiados. Si no, queda «sin dato».
4. **Los precios viajan con la app**, con fecha y fuente. No se descargan.
5. **En pausa no se guarda nada y no se recupera después**, aunque la conversación siga guardada.
6. **Lo exportado lleva números de proyecto e hilo**, nunca nombres ni rutas.

## Consecuencias

- La tabla de precios envejece: el informe dice de cuándo es.
- Por modelo, los turnos y tiempos no suman el total, porque un turno puede usar varios. La pantalla lo aclara.
