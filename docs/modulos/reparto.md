# Módulo `reparto`

- Estado: relevo (corte 1B) y reglas de reparto (corte 2B) construidos; falta que `hilos` y la pantalla los usen y probarlo con IAs reales
- Contrato: `crates/contratos/src/reparto.rs` · versión 0.5.0
- Código: `crates/modulos/reparto/` · pantalla: el menú de IAs, en `app/src/modulos/motores/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación ([ADR 0007](../adr/0007-reparto-y-delegacion.md))

## Propósito

Es la única puerta que decide quién trabaja: al empezar, al delegar y al relevar. Cada elección se puede explicar y corregir.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `elegir` | `Caso`: IAs permitidas en orden, las que ofrecen el modo, las agotadas con su hora, las ya intentadas con este mensaje, la actual, la que pidió la persona, las reglas de relevo, el tipo de tarea, la empresa que construyó, las reglas de reparto, los modelos de cada IA, lo gastado, lo que propone el [balanceador](balanceador.md) y cuántas veces seguidas falló la actual | `Eleccion`: trabaja una IA (con modelo, esfuerzo, texto de la regla que decidió, y a quién releva y por qué), espera hasta una hora, pregunta, sin cuota, sin modo o sin permitidas | ninguno |

Es una **función sin efectos**: recibe todo como dato, incluidas las cuotas, y las mismas entradas dan la misma respuesta.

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

1. Solo cuentan las IAs permitidas que ofrecen el modo. Una regla nunca hace trabajar a otra.
2. Con tipo de tarea, vale **una** regla: la encendida que la incluya. Gana la que tiene menos tareas en su lista; si empatan, la de más arriba. Si alguna de las que incluyen la tarea la escribió la persona, las aprendidas no cuentan.
3. El orden es: la que pidió la persona, la que venía trabajando (salvo «volver a la primera»), las de `usa` de la regla y la lista del proyecto.
4. Sin IA pedida ni IA que viniera trabajando, las que no vienen de la regla se ordenan por menos gastado. Si a alguna con cuota le falta el dato, manda el orden del proyecto.
5. Con «otra empresa» y sabiendo quién construyó, se quita a esa empresa. Se mira el modelo ya resuelto: el Claude de Antigravity es de Anthropic; sin modelo, Antigravity cuenta como Google. En OpenCode y Copilot, un modelo que no es de Anthropic, OpenAI ni Google cuenta como «otra» empresa. Lo que pide la persona no se quita.
6. Trabaja la primera con cuota que no se haya intentado ya con este mensaje. Si no queda ninguna, espera a la que vuelva antes; si no puede y fue «otra empresa» quien quitó a alguna, pregunta; si no, se detiene.
7. Si hay que cambiar de IA por falta de cuota y el proyecto no releva solo, pregunta.
8. **Con dos fallos seguidos** de la actual, y si el proyecto releva solo, sigue otra: primero las demás de la regla, después las del proyecto y al final ella misma, por si es la única con cuota. «Sencilla» se trata entonces como implementar, y la misma IA puede seguir con su modelo fuerte. La que pidió la persona gana siempre ([ADR 0068](../adr/0068-el-tipo-de-trabajo-elige-la-ia.md)).

**De dónde sale el tipo.** Lo dice quien propone los hilos, el agente o el pipeline. En «Abrir hilo» se propone por palabras y la persona lo cambia (`app/src/modulos/reparto/sugerir.ts`). Un mensaje que no lo dice usa el de su hilo; en el chat principal, ninguno.

**Modelo y esfuerzo.** La regla pide una familia (`opus`): primero el id igual, después el primer id o nombre que la contenga, sin distinguir mayúsculas. Si no está, va el modelo de fábrica y el turno sigue. El esfuerzo solo va si el modelo hallado lo ofrece (sin familia, va tal cual). Si la persona pidió la IA, no van modelo, esfuerzo ni regla.

**Motivo y relevo.** El texto de la regla solo sale si la IA elegida vino de su `usa`. Sin tipo de tarea todo se comporta como en el corte 1B. Con tipo de tarea, el primer turno no cuenta como relevo (ni pregunta), salvo que la persona hubiera pedido una IA sin cuota.

Al relevar, la IA que entra recibe el paquete de [`contexto`](contexto.md), que **no depende de un resumen de la IA agotada**.

## Con el balanceador

`Caso.sugeridas` trae lo mejor de cada IA y empresa, ya en orden. Ocupa el lugar de la regla de fábrica de ese tipo de trabajo y vale también donde no había regla. Las reglas de la persona y las aprendidas le ganan. «No revisa quien construyó» se sigue aplicando. Vacía, todo queda como abajo ([ADR 0069](../adr/0069-balanceador-con-datos-publicados-y-uso-propio.md)).

## Reglas de fábrica

Las que trae `de_fabrica()`. Se siembran en cada proyecto y se pueden editar, ordenar o apagar.

| Id | Regla | Tareas | En orden |
|---|---|---|---|
| 1 | El código lo escribe Claude; sin cuota, Codex | implementar, reorganizar, depurar | Claude `opus`, Codex `astra` |
| 2 | El diseño visual lo hace Codex; sin cuota, Claude | diseño | Codex `astra`, Claude `opus` |
| 3 | Revisa un modelo de otra empresa, no quien lo construyó | revisar | Codex, Claude `opus`, Antigravity `gemini` |
| 4 | Lo sencillo va a un modelo barato | sencilla | Codex `luna`, Claude `haiku`, Antigravity `hydrogen` |
| 5 | Consejo: una sola IA; ayudantes solo para partes independientes u otra opinión | ninguna | no elige |
| 6 | Consejo: antes de pedir revisión, correr las pruebas o compilar | ninguna | no elige |
| 7 | Consejo: no cambiar de IA a media tarea salvo falta de cuota o dos fallos seguidos | ninguna | no elige |

Los consejos (sin tareas) son texto que recibe la IA principal. Planear, terminal, investigar, documentar, pruebas y otra no tienen regla: manda el orden del proyecto o la cuota.

De las [doce reglas propuestas](../investigacion/virtudes-ia.md#reglas-de-fábrica-propuestas), estas no son reglas de reparto en este corte:

| Propuesta | Por qué no |
|---|---|
| 7. Haiku no automatiza la terminal | Ninguna regla de fábrica lleva Haiku a la terminal; una regla dice a quién usar, no a quién prohibir |
| 8. El modelo más caro solo tras un fallo; preguntar si cuesta aparte | Tras dos fallos cambia la IA, pero `Caso` no dice qué modelo es más caro ni qué cuesta dinero |
| 9. Esfuerzo medio; subirlo tras un fallo | Las de fábrica dejan el esfuerzo de cada CLI |
| 11. Con solo modelos débiles para algo delicado, esperar o preguntar | No hay dato de qué modelo es débil ni qué tarea es delicada |
| 12. Tres ayudantes y nunca dos en la misma copia | Es un límite que aplica la app ([`delegacion`](delegacion.md)), no una elección |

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

`cargo test -p reparto`: tablas de casos, sin cuota. Cubre ninguna permitida, todas agotadas, reinicio desconocido, la IA pedida, los tres interruptores y, de RF-38, reglas que chocan, revisor de la misma empresa, modelo que ya no existe, empate por cuota y las reglas de fábrica en cada tarea.

## Pendientes y riesgos

- Las virtudes de cada IA cambian con cada versión.
- El cambio tras dos fallos va a la siguiente de la regla, que no siempre es más fuerte.
- La propuesta por palabras acertó 29 de 31 en hilos nuevos y 6 de 10 en mensajes largos ([medición](../investigacion/2026-12-31-elegir-la-ia-sola.md)). Falta verla en uso.
- Con tipo de tarea, `hilos` debe pasar en `actual` la IA que acaba de fallar en el mismo turno; sin ella el cambio no deja nudo ni pregunta.
