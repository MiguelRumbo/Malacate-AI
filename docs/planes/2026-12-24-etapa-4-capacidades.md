# Plan de la etapa 4: capacidades y memoria

> **Para agentes:** una pieza a la vez, con prueba primero. Antes lee `AGENTS.md`, la [guía de la nube](../guias/seguir-en-la-nube.md) y este plan. Rigen las [reglas de la etapa 2](2026-12-24-etapa-2-hilos.md#reglas-para-todas-las-piezas).

**Meta:** configurar algo una vez y que lo usen las IAs que elijas.

**Se da por buena cuando:** un conector se configura una vez y lo usan las IAs elegidas.

**Diseño:** [producto](../specs/2026-12-23-malacate-design.md), [requisitos](../requisitos.md), [capacidades de cada CLI](../investigacion/capacidades-cli.md). Pantallas 11, 15 y 16.

**Estado:** alcance aprobado; el detalle es **propuesta de Claude**. No empieza hasta usar la etapa 3, o hasta que MiguelRumbo diga que se adelante. El 4A no depende de la etapa 3.

## Cortes

| Corte | Al terminarlo puedes… | Requisitos |
|---|---|---|
| **4A. Memoria** | Buscar, corregir y borrar lo que todas las IAs saben, y ver de dónde salió | RF-52 |
| **4B. Conectores y skills** | Agregarlos una vez y elegir quién los usa | RF-50 |
| **4C. Agentes** | Definir «revisor de seguridad» y que lo haga la IA que toque | RF-51 |

## Decisiones propuestas

1. **Malacate abre los conectores y ofrece sus herramientas** por el servidor que ya crea en cada turno. Cambió al construirlo: el plan era que los abriera cada CLI ([ADR 0027](../adr/0027-conectores-que-abre-malacate.md)). No escribe en la configuración personal de ninguna.
2. **Las claves de un conector no se guardan en Malacate.** Se guarda el *nombre* de la variable de entorno o se usa la sesión del propio conector. **Confirmado por MiguelRumbo** el 24 de diciembre: «Sí, sin guardar claves».
3. **Un conector nuevo está apagado** hasta que la persona ve qué programa abre, con sus argumentos exactos, y lo enciende. Si el programa o los argumentos cambian, se apaga y vuelve a preguntar.
4. **Las herramientas de un conector pasan por el freno.** En Auto preguntan, salvo las que la persona permita una por una. Lo que el conector diga de sí mismo («solo lectura») no cuenta.
5. **Los plugins completos solo se listan**, con «No compatible» donde lo sea. Convertirlos de una IA a otra no es viable hoy.

## Lo que más puede fallar

1. **Un repo trae su propio conector y se ejecuta solo.** No se abre hasta que la persona lo apruebe (4B-2).
2. **Una IA apagada recibe la capacidad o ve su nombre.** No llega en su turno ni en su paquete (4B-3).
3. **El resultado de un conector da órdenes.** Es dato (4B-3).
4. **Se borra un recuerdo y la IA lo sigue usando.** Su sesión ya lo leyó: se dice y se ofrece empezar una nueva (4A-2).

## Corte 4A: memoria

**Construido el 2026-12-24** en [contexto](../modulos/contexto.md). Falta que una sesión abierta ofrezca empezar otra al borrar: hoy se dice con palabras.

| Orden | Pieza | Puntaje | Se comprueba con |
|---|---|---|---|
| 1 | `contexto` 0.3.0: quién lo guardó, cuándo y desde qué hilo; buscar sin acentos ni mayúsculas | A2 R1 I0 C1 V0 = 5 | RF-52, `rnf_12` |
| 2 | Corregir y borrar, con aviso si una sesión abierta ya lo leyó | A2 R2 I0 C1 V0 = 7 | el siguiente paquete ya no lo lleva |
| 3 | Que una IA proponga un recuerdo con `proponer_recuerdo` | A2 R2 I0 C1 V0 = 7 | no se guarda sin un sí; un secreto se rechaza |
| 4 | Pantalla «Memoria» | A1 R1 I0 C1 V2 = 6 | pantalla 11 |

## Corte 4B: conectores y skills

**Construido el 2026-12-24** en [capacidades](../modulos/capacidades.md), probado con un conector de mentira y las tres IAs simuladas. Quedan fuera los que solo dan una dirección de internet.

Módulo nuevo `capacidades` 0.1.0, apagable. Un `Conector` tiene nombre, programa y argumentos o dirección, nombres de variables, IAs elegidas, huella aprobada y herramientas permitidas. Una `Skill` es una carpeta con `SKILL.md`, copiada a los datos de Malacate como un adjunto.

| Orden | Pieza | Puntaje | Se comprueba con |
|---|---|---|---|
| 1 | Contrato, tablas y ADR | A3 R2 I1 C1 V0 = 9 | apagado no cambia nada (RNF-06) |
| 2 | Agregar, aprobar por huella y apagar | A2 R3 I0 C1 V0 = 9 | cambiar un argumento lo apaga |
| 3 | Entregarlos en cada adaptador | A2 R3 I1 C1 V1 = 11 | un conector falso, en las tres IAs simuladas; con el encierro de Antigravity |
| 4 | Skills: la misma para las tres | A2 R2 I1 C1 V1 = 9 | sin enlaces hacia afuera; se avisa si trae programas |
| 5 | Encontrar lo que cada CLI ya tiene, solo para mostrarlo | A2 R2 I1 C1 V0 = 8 | no se copian claves ni se abren archivos de sesión |
| 6 | Pantalla «Integraciones» | A1 R1 I0 C1 V2 = 6 | pantalla 16: Lista, Falta conectar, Sin usar, No compatible |

## Corte 4C: agentes

**Construido el 2026-12-24** en su propio módulo, [agentes](../modulos/agentes.md) ([ADR 0025](../adr/0025-agentes-con-oficio.md)). Todos los agentes usan las capacidades del proyecto; elegirlas por agente queda para cuando haga falta.

Un `Agente` tiene nombre, instrucciones, tipo de tarea, modo máximo, capacidades y, si se quiere, IA fija. Se usa con `delegar(agente: …)`: es el mismo ayudante de la etapa 2, con instrucciones propias. No se escriben archivos de agentes en las carpetas de las CLIs.

- [x] `rf_51_el_mismo_agente_trabaja_con_las_tres`
- [x] `rf_51_no_puede_mas_que_quien_lo_pide`. Sus capacidades son las del proyecto para esa IA.
- [x] Un agente que trae el repositorio no vale: no se leen archivos de agentes.
- [x] Pantalla para crear, cambiar, apagar y pedirle algo a un agente.

## Lo que hace falta de MiguelRumbo

1. Decir con qué conector real quiere probar primero.
2. Un sí aparte para probar con IAs reales. Previsto: 9 mensajes.

## Estado para retomar

- Hecho: los tres cortes, en la rama `feat/etapas-3-en-adelante`.
- Siguiente paso exacto: probar un conector real en la computadora de MiguelRumbo.
