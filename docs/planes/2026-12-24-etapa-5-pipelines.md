# Plan de la etapa 5: pipelines

> **Para agentes:** una pieza a la vez, con prueba primero. Antes lee `AGENTS.md`, la [guía de la nube](../guias/seguir-en-la-nube.md) y este plan. Rigen las [reglas de la etapa 2](2026-12-24-etapa-2-hilos.md#reglas-para-todas-las-piezas).

**Meta:** guardar una forma de trabajar, como «una IA construye, otra revisa y tú decides», y repetirla.

**Se da por buena cuando:** un flujo completo corre dos veces con el mismo resultado. Una IA no escribe dos veces lo mismo, así que «mismo resultado» se entiende como los mismos pasos, las mismas paradas y las mismas comprobaciones aprobadas. Confirmado por MiguelRumbo el 24 de diciembre. Lo comprueba `rf_60_cambio_con_revision_da_los_mismos_pasos_dos_veces`.

**Diseño:** [producto](../specs/2026-12-23-malacate-design.md), [requisitos](../requisitos.md). Pantalla 18.

**Estado:** construida con IAs simuladas; el detalle fue **propuesta de Claude**. MiguelRumbo pidió avanzar con ella el 2026-12-24.

## Cortes

| Corte | Al terminarlo puedes… | Requisitos |
|---|---|---|
| **5A. Correr pasos** | Iniciar «Cambio con revisión», aprobar en cada parada y ver cada corrida | RF-60 |
| **5B. Comparar a ciegas** | Pedir lo mismo a dos IAs y elegir sin saber cuál es cuál | RF-61 |

## Decisiones propuestas

1. **Un pipeline es una lista, sin ramas ni ciclos.** Si una revisión encuentra algo, vuelve al paso de construir hasta dos veces; después pregunta.
2. **Clases de paso:** IA (planear, construir, revisar), comprobar (un comando fijo), aprobar (la persona) y publicar.
3. **Una corrida es un hilo con una sola copia.** Los pasos van en orden, así que nadie escribe a la vez.
4. **Cada corrida guarda su versión de los pasos.** Editar el pipeline no cambia una corrida en marcha.
5. **Revisa otra empresa.** Lo aplica `reparto`, no el pipeline.
6. **Se guarda en Malacate**, no en el repositorio: un repo ajeno no puede traer pasos que se ejecuten.

## Lo que más puede fallar

1. **La app se cierra entre dos pasos.** Al abrir, se sabe en cuál iba; no se repite el que terminó (5A-2).
2. **Se aprueba un plan y se construye otro.** La aprobación vale para ese texto exacto; si cambia, se pide de nuevo (5A-3).
3. **Un paso publica sin que la persona lo vea.** Publicar siempre pregunta, en cualquier modo (5A-3).
4. **Las dos IAs gastan el doble sin aviso.** Comparar dice antes que cuesta dos trabajos (5B-1).
5. **Se nota quién es quién.** Por color, nombre, orden, firma del commit o tiempo (5B-2).

## Corte 5A: correr pasos

**Construido el 2026-12-24** ([ADR 0026](../adr/0026-pipelines-lineales.md), [módulo pipelines](../modulos/pipelines.md)), con IAs simuladas. «Comparar dos IAs» no es un pipeline: está al abrir un hilo.

Módulo nuevo `pipelines` 0.1.0, apagable; solo usa `hilos`. Estados de una corrida: en marcha, espera a la persona, espera cuota, detenida, terminada.

| Orden | Pieza | Puntaje | Se comprueba con |
|---|---|---|---|
| 1 | Contrato, tablas y ADR | A3 R1 I1 C1 V0 = 7 | `rnf_06`, `rnf_12` |
| 2 | Avanzar paso a paso, guardando antes de actuar | A2 R2 I1 C1 V0 = 8 | `rf_60` con cierre en cada punto; relevo a mitad de un paso |
| 3 | Paradas: aprobar por huella, comprobar y publicar | A2 R3 I0 C1 V0 = 9 | un comando que falla detiene; aprobar lo viejo se rechaza |
| 4 | Tres de fábrica: Cambio con revisión, Arreglar un error, Comparar dos IAs | A1 R1 I0 C1 V0 = 4 | cada uno corre dos veces con IAs simuladas |
| 5 | Pantalla «Pipelines»: correr, editar pasos e historial | A2 R1 I0 C1 V2 = 7 | pantalla 18, con teclado |

## Corte 5B: comparar a ciegas

**Construido el 2026-12-24** ([ADR 0024](../adr/0024-comparar-a-ciegas.md), [módulo comparaciones](../modulos/comparaciones.md)), antes que el 5A: es una de las cuatro ideas que pidió MiguelRumbo y no necesita pipelines.

Dos hilos desde el mismo commit, con el mismo objetivo y sin verse. Se muestran como «A» y «B» en orden al azar.

- [x] `rf_61_nada_dice_cual_es_cual_antes_de_elegir`: ni la pantalla, ni los eventos que recibe, ni los nombres de rama, ni la firma del commit, ni «Soy Claude» en el texto.
- [x] `rf_61_elegir_revela_y_guarda`; la que no se elige va a la papelera, recuperable.
- [x] `aprendizaje` cuenta la elección como un caso, no como prueba de que una sea mejor.
- [x] Si una falla o se queda sin cuota, se dice y no cuenta.

## Lo que hace falta de MiguelRumbo

1. Un sí aparte para probar con IAs reales. Previsto: 12 mensajes.

## Estado para retomar

- Hecho: 5A y 5B, en la rama `feat/etapas-3-en-adelante`, con IAs simuladas.
- Siguiente paso exacto: probar con IAs reales, cuando MiguelRumbo valide la rama en su PC.
