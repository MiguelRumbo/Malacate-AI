# Módulo `reparto`

- Estado: relevo construido en el corte 1B; los ayudantes y las reglas de fábrica llegan en la etapa 2
- Contrato: `crates/contratos/src/reparto.rs` · versión 0.1.0
- Código: `crates/modulos/reparto/` · pantalla: el menú de IAs, en `app/src/modulos/motores/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación ([ADR 0007](../adr/0007-reparto-y-delegacion.md))

## Propósito

Es la única puerta que decide quién trabaja: al empezar, al delegar y al relevar. Cada elección se puede explicar y corregir.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `elegir` | `Caso`: IAs permitidas en orden, las que ofrecen el modo, las agotadas con su hora, las ya intentadas con este mensaje, la actual, la que pidió la persona y las reglas de relevo | `Eleccion`: trabaja una IA (y a quién releva y por qué), espera hasta una hora, pregunta, sin cuota, sin modo o sin permitidas | ninguno |

Es una **función sin efectos**: recibe todo como dato, incluidas las cuotas, y las mismas entradas dan la misma respuesta.

En la etapa 2 se agregan tipo de tarea, modelo, esfuerzo y regla aplicada.

### Eventos que emite

Ninguno. El motivo viaja en la respuesta y `hilos` lo guarda en el nudo o en el ayudante.

### Puertos que necesita

Ninguno.

## Dependencias

Ninguna: `hilos` le pasa todo.

## Cómo apagarlo

- El módulo no se apaga. El relevo automático sí, por proyecto; sin él, `hilos` pregunta antes de cambiar de IA.
- Los ayudantes se apagan en [`delegacion`](delegacion.md).

## Flujo principal

1. Solo cuentan las IAs permitidas que ofrecen el modo.
2. El orden es: la que pidió la persona, la que venía trabajando y la lista del proyecto. Con «volver a la primera» encendido, la que venía trabajando no tiene ventaja.
3. Trabaja la primera con cuota que no se haya intentado ya con este mensaje.
4. Si hay que cambiar de IA por falta de cuota y el proyecto no releva solo, pregunta.
5. Si no queda ninguna, espera a la que vuelva antes; sin hora conocida, o si el proyecto no espera, se detiene.

En la etapa 2 las reglas se aplican entre los pasos 2 y 3. Si dos chocan, **gana la más específica**; si empatan, la que esté más arriba.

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

`cargo test -p reparto`: una tabla de casos, sin cuota. Cubre ninguna permitida, todas agotadas, reinicio desconocido, la IA pedida y los tres interruptores. Para la etapa 2 (RF-38) faltan dos reglas que chocan y revisor de la misma empresa.

## Pendientes y riesgos

- Las virtudes de cada IA cambian con cada versión.
