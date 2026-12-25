# Harness² de Google y el aprendizaje de Malacate

- Fecha: 2026-12-24. Estado: las ideas A y B, aprobadas por MiguelRumbo y construidas ([ADR 0028](../adr/0028-lecciones-y-ensayo-de-reglas.md)). Solo lectura: no se instaló ni se ejecutó nada, ni se gastó cuota.
- Fuentes leídas: [google-research/harness2](https://github.com/google-research/harness2) (commit `6868817`), su [artículo](https://arxiv.org/abs/2610.14224) (resumen), [3ae3ae/harness2-cli](https://github.com/3ae3ae/harness2-cli) (`a9255e7`) y [kenhuangus/harness2-skill](https://github.com/kenhuangus/harness2-skill) (`64c373c`).

## Las dos respuestas

1. **¿Sirve para el aprendizaje automático de Malacate?** El programa, no. Dos de sus ideas, sí: comparar antes de creer y guardar la lección con su prueba.
2. **¿Es una skill que se instala en Claude o Codex?** El de Google, no: es un programa de investigación en Python para Linux. Hay dos versiones hechas por otras personas que sí se acercan a eso.

## Qué es

«Harness» es todo lo que rodea al modelo: instrucciones, memoria, skills, guiones. Harness² mejora eso, no el modelo. Con cada tarea:

1. La IA la hace como siempre.
2. Dos IAs leen lo que pasó y cada una propone un cambio a las instrucciones.
3. La tarea se repite con cada cambio.
4. Otra IA junta lo que ayudó, se repite una vez más y queda escrita una lección para la siguiente.

Nadie le dice cuál salió bien: decide comparando. Google reporta mejoras de hasta 11.5 puntos en una de tres pruebas de trabajo profesional, con GLM-5 y Gemini 3.5 Flash. Lo mide su propio equipo, y no con Claude ni con tareas de una sola persona.

## Los tres repositorios

| | google-research/harness2 | 3ae3ae/harness2-cli | kenhuangus/harness2-skill |
|---|---|---|---|
| Quién | Google Research. Dice que **no es un producto oficial de Google** | una persona, copia modificada del de Google | Ken Huang, una persona |
| Licencia | Apache 2.0 | Apache 2.0 | MIT |
| Qué es | programa para repetir sus experimentos | programa para tus propias tareas | skill que enseña a una IA a manejar el de Google |
| Claude Code | no | sí, con tu suscripción | puede leerla; está hecha para Muse |
| Codex | sí, como quien hace las tareas | sí, con tu suscripción | puede manejarla; usa la vía de Codex por API |
| Modelos | Vertex AI de Google, se paga por uso | tu plan o una API | Vertex u OpenRouter, se paga por uso |
| Frenos | Codex con el encierro apagado y red libre | abre Claude con `--dangerously-skip-permissions` y Codex sin encierro ni permisos | avisa del riesgo y exige un tope de gasto |

## Por qué no se incorpora completo

- **Gasta mucho:** con el ajuste mínimo, cada tarea se hace 4 veces y se suman 4 sesiones de análisis. Son 8 sesiones donde hoy hay una.
- **Quita los frenos**, lo contrario de RF-20 y del ADR 0006.
- **Contradice el ADR 0008:** ahí se descartó que un modelo lea conversaciones y escriba sus propias reglas. El aprendizaje de Malacate cuenta hechos y no gasta.
- **Resuelven cosas distintas:** Malacate aprende *quién* trabaja; Harness² cambia *qué instrucciones* recibe.
- Nuestra [investigación](aprendizaje-continuo.md) ya halló que las skills que un modelo se escribe solo no ayudaron en promedio. Harness² responde a eso probando cada cambio; falta que alguien ajeno lo confirme.

## Lo que sí vale la pena construir

### A. Lección con prueba, junto a «Comparar IAs» (etapa 5B)

Al elegir entre A y B, Malacate ofrece guardar por qué. No es automático y no gasta.

- Una `Leccion` tiene tres textos cortos: **cuándo aplica**, **qué hacer** y **qué se vio** (con enlace a la comparación). Es la misma forma que usa Harness².
- La escribe la persona o la propone la IA con `proponer_recuerdo` (pieza 4A-3). **Nunca se guarda sin un sí.**
- Vive en `contexto` con la demás memoria: se ve, se corrige y se borra ahí. `aprendizaje` sigue contando, sin guardar texto.
- Cabe en lo ya planeado; solo agrega el campo «qué se vio». Prueba: `una_leccion_sin_prueba_no_se_guarda`.

### B. Ensayar una regla antes de adoptarla (después de 5B)

«¿De verdad ayuda decirle esto a la IA?» Se toma una instrucción propuesta y se hace la misma tarea dos veces, con ella y sin ella, en copias separadas. La persona elige a ciegas, con la pantalla de Comparar.

- Cuesta dos trabajos y lo dice antes. Un sí por ensayo; nunca corre sola ni desde la agenda.
- Si gana la que no la lleva, se propone quitarla. Con un solo ensayo dice «orientativo»: no demuestra nada.
- Los dos trabajos llevan los mismos frenos que cualquier hilo.
- La instrucción vive en Malacate y viaja en el paquete. No se tocan `CLAUDE.md`, `AGENTS.md` ni las skills de la persona.

### C. No construir

El ciclo completo automático, ni ejecutar Harness² desde Malacate.

## Qué necesita el sí de MiguelRumbo

| Paso | Por qué |
|---|---|
| A | Agrega algo al alcance del 5B |
| B | Requisito nuevo y cuota doble en cada ensayo |
| Instalar `harness2-cli` en su PC para probarlo | Es de un tercero, abre sus IAs sin frenos y gasta su plan |

Si algún día quiere probar `harness2-cli`: proyecto de prueba sin nada valioso, primero `harness2 run --dry-run`, que cuenta las llamadas sin hacerlas, y después con `--max-calls`. No con código de su trabajo.
