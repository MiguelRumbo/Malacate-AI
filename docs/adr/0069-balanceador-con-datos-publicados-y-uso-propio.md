# 0069: Un balanceador elige IA, modelo y esfuerzo con datos publicados y con el uso propio

- Estado: propuesto
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que haya un balanceador con catálogo que se actualiza solo, jerarquía por tipo de trabajo según pruebas de internet, un peso por tarea, pruebas para afinarlo y aprendizaje con el uso; [Claude] cómo
- Afecta a: contratos (`balanceador` 0.1.0, `aprendizaje` 0.3.0, `proyectos` 0.8.0, `hilos` 0.28.0, `reparto` 0.5.0, `delegacion` 0.9.0, `github`), balanceador (nuevo), reparto, hilos, aprendizaje, delegacion, github, app
- Amplía: [0007](0007-reparto-y-delegacion.md), [0008](0008-aprendizaje-continuo.md), [0018](0018-aprendizaje-por-hechos.md) y [0068](0068-el-tipo-de-trabajo-elige-la-ia.md)

## Contexto y problema

Las reglas de fábrica nombran una IA y una familia de modelo por tipo de trabajo. No dicen el esfuerzo, no distinguen un cambio chico de uno delicado, y se quedan viejas cuando sale un modelo.

## Opciones consideradas

1. **Cada app visita las páginas de resultados.** Depende de sitios que cambian, y varios no dejan copiar sus tablas.
2. **Un modelo que lea la tarea y elija.** Un estudio con 24 tareas y varios esfuerzos no encontró ventaja constante en que el modelo elija su propio esfuerzo ([investigación](../investigacion/2026-12-31-balanceador.md)).
3. **Un catálogo que arma el repositorio, cuentas a la vista y el uso propio encima.**

## Decisión

La 3.

**Catálogo.** `catalogo/armar.mjs` lo hace con los datos abiertos de Arena (CC BY 4.0). Uno viaja dentro de la app y sirve sin red. Un trabajo semanal de GitHub deja el nuevo en la rama `catalogo`, sin pasar por `main`. La app lo baja con `gh`, junto con la búsqueda de versiones, lo revisa entero y solo lo cambia si es más nuevo y tiene sentido. Lo peor que puede hacer un catálogo malo es cambiar el orden entre modelos que ya se podían usar: no agrega IAs, permisos ni direcciones.

**Nota.** Por tipo de trabajo se juntan las pruebas que dicen algo de él; la que es de eso pesa más. Si no hay medida con ese esfuerzo, se usa la más cercana y se ajusta: queda «estimado» y con más duda. Si el modelo es más nuevo que el catálogo, hereda del anterior de su familia.

**Peso.** El puntaje es el del balanceador de `dev-stack`: alcance + 2 × riesgo + incertidumbre + contexto + verificación, de 0 a 18. Da cuatro niveles: ligero (hasta 4), medio (hasta 8), exigente (hasta 12) y crítico. Con riesgo 3 nunca baja de exigente. La IA principal lo pone al repartir o al pedir un ayudante; en un hilo que abre la persona se propone por palabras, y si no, vale lo que suele pedir ese tipo.

**Elección.** Cada nivel pide quedar a cierta distancia del mejor publicado, contando la duda. De las que llegan va la que menos gasta, y la IA a la que le queda poca cuota cuenta como más cara. Lo crítico va a la mejor, aunque gaste más. Las distancias se ajustaron para que, solo con Claude, saliera la tabla de siempre: Haiku bajo, Sonnet medio, Opus alto y Opus muy alto.

**Quién manda.** Lo que la persona elige a mano, después sus reglas, después las aprendidas, después el balanceador, y al final las reglas de fábrica. «No revisa quien construyó» sigue valiendo. Fable solo trabaja si ella lo elige. Se apaga por proyecto.

**Aprendizaje.** Un trabajo queda bien si la revisión lo aprobó o si se juntó con el proyecto, y mal si la persona lo deshizo o la revisión lo rechazó. Un error del programa, detenerlo o quedarse sin cuota no cuentan: no dicen nada de la calidad. Se suma por combinación y tipo; el mismo modelo con otro esfuerzo o en otro programa cuenta la mitad. Lo publicado vale como 10 trabajos: con menos de 3 propios no cambia nada, y desde unos 10 pesa más lo suyo. Pausar o borrar el aprendizaje también vale para esto.

**Tras dos fallos seguidos** ([0068](0068-el-tipo-de-trabajo-elige-la-ia.md)) el trabajo sube un nivel. Empezar barato y subir cuando algo falla fue lo que mejor salió en el estudio.

**Prueba con las IAs de la persona.** Preguntas de leer y seguir código, inventadas en cada ronda, con respuesta que Malacate calcula: no ejecuta nada de lo que contesten. Empiezan hasta 8 combinaciones con las mismas preguntas; en cada vuelta se va la mitad y las que quedan contestan más. Nunca sale sola: primero enseña qué mandaría y cuántos mensajes, y tiene tope. Cada respuesta cuenta la mitad que un trabajo, y se pueden olvidar todas.

## Consecuencias

- Un proyecto que ya existía lo recibe encendido. En los tipos de trabajo sin reglas propias puede tocar otra IA que antes.
- La primera elección de cada sesión pregunta sus modelos a todas las IAs del proyecto, a la vez. No gasta mensajes.
- Los gastos son dólares de API. Con suscripción, la cuota se mide de otra forma y puede no coincidir.
- No hay pruebas abiertas de revisar, planear ni documentar por modelo. Ahí todo es estimado.
- Lo medido por Arena es gusto y éxito de otra gente en otros proyectos. Por eso el uso propio puede darle la vuelta.
- `Encargo` y `Parte` llevan el nivel, no los cinco números: la IA que recibe el trabajo no los necesita.
