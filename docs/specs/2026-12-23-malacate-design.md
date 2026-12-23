# Diseño de Malacate AI

- Estado: producto **propuesto**, espera la aprobación de MiguelRumbo; estilo visual **aprobado** por MiguelRumbo
- Fecha: 2026-12-23
- Alcance: visión completa en grandes rasgos; etapas 0 a 2 con detalle

## Por qué existe

Hoy el trabajo vive dentro de cada IA. Cuando Claude se queda sin cuota, la conversación se detiene y hay que explicarle todo otra vez a Codex: el proyecto, las decisiones y los worktrees que quedaron a medias.

Malacate invierte eso. **El proyecto es dueño de la conversación, la memoria, los hilos y los worktrees. Las IAs son motores intercambiables.**

## Para quién

Primero, para alguien que dirige proyectos de software con IA sin escribir código: decide, revisa resultados y aprueba. Después, para otras personas con el mismo problema, cada una con sus propias cuentas.

Consecuencia: la pantalla habla de trabajo, no de herramientas. Los términos de Git aparecen con su efecto explicado.

## Objetivos

1. Que quedarse sin cuota en una IA no detenga un hilo.
2. Que un chat principal reparta trabajo en hilos y reciba sus resultados.
3. Que ningún worktree se quede atascado sin que se note ni se pueda rescatar.
4. Que Git, GitHub, memoria, permisos y conectores se vean igual con cualquier IA.
5. Que cada parte de la app tenga un solo lugar en el código y se pueda cambiar sin tocar las demás.
6. Que la IA principal pueda pedir ayudantes de otras IAs, con reglas que se ven y se cambian.
7. Que las IAs trabajen solas y la app solo detenga lo delicado.

## Lo que no es

- No es un modelo ni un editor de código.
- No revende acceso ni guarda contraseñas de las IAs: usa sus programas oficiales, con la sesión de cada persona.
- No sube los proyectos a un servidor propio.

## Lo que sería un fracaso, aunque funcione

- Que haya que vigilarla porque pierde mensajes o deja procesos sueltos.
- Que una IA actúe fuera de lo que se le permitió.
- Que para entender un cambio haya que leer toda la app.

## Cómo se usa

1. Abres un proyecto y le escribes al **chat principal**.
2. El chat responde o propone **hilos**. Cada hilo tiene su objetivo, su IA y su propia copia del código (worktree).
3. Ves los hilos avanzar. Lo que te necesita, un permiso o una decisión, aparece junto.
4. Si una IA llega a su límite, el hilo pasa a otra de las permitidas. Queda un **nudo** visible: quién dejó, quién siguió y qué recibió.
5. Al terminar, el hilo entrega un resumen al chat principal y sus cambios quedan listos para revisar.

## Formas de construirlo que se consideraron

| Opción | A favor | En contra |
|---|---|---|
| **A. App nueva y modular, rescatando ideas del prototipo** (recomendada) | Contexto propio, fronteras claras desde el inicio, cada módulo cabe en una sesión de IA | El primer uso real tarda más que parchar el prototipo |
| B. Seguir creciendo el prototipo | Ya funciona con agentes simulados | Está pensado para un chat por proyecto; hilos, cuentas y permisos obligan a rehacer su base |
| C. Partir de una app abierta existente | Muchas funciones desde el primer día | Base enorme de otra persona; difícil de dirigir sin programar y de mantener al día |

**Elección:** pendiente de confirmar. Los documentos de este repo suponen la A.

Del prototipo se conservan las ideas probadas: registro de eventos, paquete de contexto sin resumen hecho por una IA, una sola puerta para decidir qué IA puede actuar y agentes simulados para las pruebas.

## Etapas

Cada etapa termina con algo que se puede usar. No se empieza la siguiente sin haber usado la anterior en un proyecto real.

| Etapa | Entrega | Se da por buena cuando… |
|---|---|---|
| **0. Prueba real** | Comprobar cada CLI de verdad, incluidos el freno en modo automático, la delegación real y el error de cuota | Claude → Codex → Claude continúan una tarea en un proyecto personal y las [comprobaciones pendientes](../investigacion/capacidades-cli.md#7-pendiente-para-la-etapa-0) tienen respuesta |
| **1. Continuidad** | Chat principal, permisos, modelo y modo, cuotas, relevo y rescate de worktrees | Un hilo sobrevive a un límite real y a cerrar la app a la mitad |
| **2. Hilos** | El chat reparte trabajo en paralelo y la IA principal pide ayudantes | Tres hilos trabajan a la vez y entregan su resumen sin pisarse |
| 3. Git y GitHub | Cambios, mapa de ramas y worktrees, pull requests y vista previa con señalado | Se revisa y publica un cambio sin salir de la app |
| 4. Capacidades | Memoria editable, MCP, skills, plugins y agentes en un lugar | Un conector se configura una vez y lo usan las IAs elegidas |
| 5. Pipelines | Pasos repetibles con revisión humana | Un flujo completo corre dos veces con el mismo resultado |
| 6. Alcance | Navegador controlado por una IA, nube por IA y, al final, escritorio | Se define al llegar |

**Primer corte: etapas 0 a 2.** Las demás se tienen en cuenta en los contratos, pero no se construyen antes.

## Pantallas

El diseño vive en [`diseno/malacate.fig`](../../diseno/) y sus reglas en [`.interface-design/system.md`](../../.interface-design/system.md).

| Pantalla | Qué responde | Etapa |
|---|---|---|
| Proyecto | ¿Qué está pasando y qué me necesita? | 1–2 |
| Hilo | ¿Qué hizo cada IA y por qué cambió? | 1 |
| Modelo, esfuerzo y modo | ¿Con qué va a trabajar y cuánto puede hacer solo? | 1 |
| Trabajo: mapa y cambios | ¿Qué está en marcha, qué cambió y qué falta por unir? | 3 |
| Motores | ¿Con qué IAs cuento y cuánta cuota queda? | 1 |
| GitHub | ¿Está listo para unir o qué falta? | 3 |
| Navegador | ¿Cómo se ve y qué quiero cambiar? | 3; control por una IA en 6 |
| Trabajo: nube | ¿Qué trabaja fuera de mi equipo y qué puedo traer? | 6 |
| Equipo: reparto, agentes e integraciones | ¿Quién hace qué, por qué y qué puede usar? | 2 y 4 |
| Contexto: archivos y memoria | ¿Qué sabe el proyecto, de dónde salió y quién lo recibe? | 1 |
| Contexto usado | ¿Qué ocupa la conversación y cómo libero espacio? | 1 |
| Consumo: resumen, tiempo y detalle | ¿Cuánto se usó, en qué y cuánto tardó? | 2; se mide desde la 1 |
| Equipo: aprendizaje | ¿Qué notó la app de mi forma de trabajar y qué cambió? | 2 |
| Pipelines | ¿Qué trabajo se repite y en qué paso va? | 5 |
| Ajustes | ¿Cómo quiero que se comporte? | 1 |
| Estados | ¿Qué pasa cuando algo se detiene o no hay nada? | 1–2 |

## Límites conocidos

- **Control de pantalla:** la CLI de Claude solo lo ofrece en macOS ([documentación](https://code.claude.com/docs/en/computer-use)), y en Linux Wayland restringe el control entre apps. Por eso se empieza por un navegador propio.
- **Plugins:** cada IA tiene su formato. Compartir MCP y skills parece viable; compartir plugins completos, no siempre.
- **CLIs cambiantes:** pueden cambiar su formato sin aviso. El daño debe quedar dentro del módulo `motores`.
- **Distribución:** antes de dársela a otras personas hay que revisar los términos de Anthropic, OpenAI y Google.

## Decisiones que faltan

| # | Decisión | Quién | Bloquea |
|---|---|---|---|
| 1 | Aprobar este diseño y la opción A | MiguelRumbo | El plan de la etapa 0 |
| 3 | Si la app se usará con código del trabajo | MiguelRumbo | Ese uso; mientras, solo proyectos personales |
| 4 | Licencia y si el repo será público | MiguelRumbo | La distribución |
