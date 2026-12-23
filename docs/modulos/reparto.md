# Módulo `reparto`

- Estado: planeado. Etapa 1 para el relevo y etapa 2 para los ayudantes
- Contrato: `crates/contratos/src/reparto.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/reparto/` · pantalla: `app/src/modulos/reparto/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación ([ADR 0007](../adr/0007-reparto-y-delegacion.md))

## Propósito

Es la única puerta que decide quién trabaja: al empezar, al delegar y al relevar. Cada elección se puede explicar y corregir.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `elegir` | tipo de tarea, reglas del proyecto, empresa del modelo que construyó (si ya hay algo construido), intentos previos | `Eleccion`: **motor, modelo, esfuerzo, motivo y regla aplicada**; esperar hasta una hora; **preguntar**, con las opciones y el motivo; o ninguna | ninguno propio |

El módulo lee las cuotas de `cuotas` y decide con una **función sin efectos**: recibe todo como dato, incluidas las cuotas, y las mismas entradas dan la misma respuesta.

### Eventos que emite

Ninguno. El motivo viaja en la respuesta y `hilos` lo guarda en el nudo o en el ayudante.

### Puertos que necesita

Ninguno.

## Dependencias

- Del núcleo: reloj.
- De otros contratos: `cuotas` (`cuotas`) y `motores` (`disponibles`), para saber qué IAs y modelos hay.

## Cómo apagarlo

- El módulo no se apaga. El relevo automático sí, por proyecto; sin él, `hilos` pregunta antes de cambiar de IA.
- Los ayudantes se apagan en [`delegacion`](delegacion.md).

## Flujo principal

1. Quita las IAs no permitidas en el proyecto, apagadas o ya intentadas.
2. Quita las que no tienen cuota.
3. Aplica las reglas. Si dos chocan, **gana la más específica**; si empatan, la que esté más arriba.
4. Donde la evidencia no distingue, gana la que tenga más cuota.
5. Si no queda ninguna con cuota, devuelve la hora del reinicio más cercano.

Al relevar, la IA que entra recibe el paquete de [`contexto`](contexto.md), que **no depende de un resumen de la IA agotada**.

## Reglas de fábrica

Resumen de las [reglas propuestas en la investigación](../investigacion/virtudes-ia.md#reglas-de-fábrica-propuestas). Se pueden editar, ordenar o apagar. Se comparan **empresas del modelo**, no programas, porque Antigravity también ofrece Claude. «Sin calificar» quiere decir que el informe no le puso nivel de confianza.

| # | Regla | Confianza |
|---|---|---|
| 1 | Por defecto trabaja una sola IA; ayudantes solo para partes independientes u otra opinión | Sin calificar |
| 2 | Quien construye no se aprueba: revisa un modelo de otra empresa, igual de capaz, nunca uno ligero | Media (revisar código) |
| 3 | Antes de pedir opiniones, correr las pruebas o compilar | Sin calificar |
| 4 | El código que va a la rama principal lo escribe Claude (Opus lo difícil, Sonnet lo acotado); sin cuota, Codex | Media |
| 5 | Diseño visual y frontend van a Codex (Astra); sin cuota, Claude Opus | Media-alta |
| 6 | Resumir, buscar y clasificar van a un modelo barato (Luna, Haiku o Hydrogen) | Media en cuota, baja en calidad |
| 7 | Haiku no automatiza la terminal | Sin calificar |
| 8 | El modelo más caro solo si el normal ya falló o el error saldría caro; si cuesta dinero aparte, preguntar | Sin calificar |
| 9 | Esfuerzo medio por defecto; subirlo tras un fallo | Sin calificar |
| 10 | No cambiar de IA a media tarea salvo falta de cuota o dos fallos seguidos; viaja el paquete, no un resumen | Sin calificar |
| 11 | Si solo quedan modelos débiles para algo delicado, esperar el reinicio o preguntar | Sin calificar |
| 12 | Máximo tres ayudantes a la vez y nunca dos escribiendo en la misma copia | Sin calificar; el tres es prudencia |

La investigación la hizo un modelo de Anthropic: otra IA debe revisar las reglas donde gana Claude.

## Qué se mide

Por cada turno o ayudante, en la base local ([detalle](../investigacion/virtudes-ia.md#qué-medir-en-malacate-para-corregir-las-reglas)):

- Tipo de tarea, IA, modelo, versión, esfuerzo y programa.
- Si las pruebas pasaron al primer intento y si la persona aceptó, corrigió o deshizo el cambio.
- Hallazgos de revisión aceptados y falsos, y errores que aparecieron después.
- Duración y cuota gastada, con su origen.
- Resultado tras un relevo a media tarea, cambios de IA hechos a mano y tareas resueltas solas o con ayudantes.

Malacate avisa cuando sus resultados contradigan una regla. No se concluye nada con menos de unas 30 tareas parecidas, y la cuenta se reinicia cuando cambia la versión de un modelo.

## Decisiones de diseño

- Reglas en lenguaje claro aplicadas por la app, no otro modelo decidiendo ni la IA principal eligiendo libremente (2026-12-23, [ADR 0007](../adr/0007-reparto-y-delegacion.md)).
- Las reglas llegan como dato desde `hilos`; este módulo no consulta `proyectos`.

## Cómo probarlo

Una tabla de casos, sin gastar cuota. RF-15, RF-16, RF-18 y RF-38. Casos: ninguna permitida, todas agotadas, reinicio desconocido, dos reglas que chocan, revisor de la misma empresa y cambio de regla a medio turno.

## Pendientes y riesgos

- Las virtudes de cada IA cambian con cada versión.
