# Aprendizaje continuo: cómo puede Malacate aprender del uso

Consultado el 2026-12-23. Sirve para decidir el modo «Aprendizaje continuo». Complementa [virtudes de cada IA](virtudes-ia.md), [ADR 0006](../adr/0006-permisos-automaticos.md) y [ADR 0007](../adr/0007-reparto-y-delegacion.md). Nada de esto está aprobado.

## Cómo leer esto

- **(oficial)**: lo dicen la documentación, el código o el artículo de quien hizo la cosa. No significa que esté comprobado por otros.
- **(de terceros)**: avisos de usuarios, blogs o mediciones ajenas.
- **(inferido)**: conclusión o cálculo hecho aquí.
- No se instaló ni ejecutó nada. Los repositorios se leyeron por partes, no enteros. Las páginas se leyeron con un extractor automático: abre el enlace antes de publicar una cifra.

## Respuesta corta

- **Recordar** (guardar notas y volver a mostrarlas) existe y funciona en muchos proyectos. (oficial)
- **Mejorar** (que el resultado sea mejor gracias a lo recordado) casi nunca está medido. Donde se midió, a veces sube, a veces no cambia y a veces empeora. (de terceros)
- Lo que mejor evidencia tiene: **comprobar antes de creer** (verificar el recuerdo contra el código, o probar el cambio antes de adoptarlo) y **que una persona apruebe**. (oficial)
- Para una sola persona con decenas de tareas, **contar y aplicar reglas** basta. Un algoritmo que aprende solo no tiene datos suficientes. (inferido)

## 1. Proyectos que aprenden del uso

La popularidad no mide eficacia. «Actividad» es el último cambio visto en GitHub el 2026-12-23. (oficial)

### 1.1 Resumen

| Proyecto | Qué observa y cuándo | Dónde guarda | Cómo lo reusa | ¿Cambia algo solo? | Licencia / actividad |
|---|---|---|---|---|---|
| [ECC, continuous-learning-v2](https://github.com/affaan-m/ECC/tree/main/skills/continuous-learning-v2) | Peticiones y cada uso de herramienta (ganchos); un Haiku en segundo plano analiza cada 5 min con 20 o más observaciones | `observations.jsonl` y «instintos» en `~/.local/share/ecc-homunculus/`, por proyecto | Inyecta los de confianza alta al abrir sesión; `/evolve` los agrupa en skills | Sí, crea y ajusta instintos. **El observador viene apagado** | MIT / hoy |
| [claude-mem](https://github.com/thedotmack/claude-mem) | Todo lo que hace el agente; un segundo agente toma notas mientras trabaja | `~/.claude-mem` (SQLite); nube opcional de pago | Índice corto al abrir sesión y búsqueda por MCP | Sí, escribe memoria. Además se actualiza solo | Apache-2.0 / hoy |
| [claude-reflect](https://github.com/BayramAnnakov/claude-reflect) | Tus correcciones en cada mensaje (patrones de texto, o un Haiku en la versión «mod») | Cola y luego `CLAUDE.md` / `AGENTS.md` | El programa lee esos archivos | **No**: nada se escribe sin que aprietes un botón | MIT / 3 oct |
| [Claudeception](https://github.com/blader/Claudeception) | Al final de tareas difíciles; un gancho se lo recuerda al modelo en cada mensaje | Skills en `~/.claude/skills/` o `.claude/skills/` | El programa carga la skill si la descripción coincide | Sí, escribe skills | MIT / feb |
| [Hermes Agent](https://github.com/NousResearch/hermes-agent) | Después de cada turno, una copia del agente se pregunta qué guardar | `MEMORY.md` (2.200 caracteres), `USER.md` (1.375) y skills en `~/.hermes/` | Se cargan al abrir sesión | Sí, salvo que se exija aprobación (`write_approval`) | MIT / hoy |
| [Compound Engineering](https://github.com/EveryInc/compound-engineering-plugin) | Se invoca después de resolver y verificar un problema | Prueba, regla de lint, norma o nota en el repo | El siguiente agente la encuentra en el repo | La revisión de notas viejas puede borrar y abrir un PR | MIT / hoy |
| [claude-subconscious](https://github.com/letta-ai/claude-subconscious) | La transcripción tras cada respuesta; otro agente lee también tu código | Servidor de Letta (nube o propio) | «Susurra» antes de cada mensaje | Sí, su propia memoria | MIT / hoy |
| [SkillOpt-Sleep](https://github.com/microsoft/SkillOpt/tree/main/docs/sleep) | De noche, lee transcripciones y **repite** tareas frecuentes | Propuesta en una carpeta de espera | Skill o memoria, solo si tú la adoptas | **No**: propone | MIT / hoy |
| [agentmemory](https://github.com/rohitg00/agentmemory) | Sesiones de varias herramientas (ganchos) | Local, compartida entre programas | Búsqueda desde cualquier agente | Sí, captura sola | Apache-2.0 / hoy |
| [self-improving-agent](https://github.com/pskoett/self-improving-agent) | Errores y correcciones, anotados por el propio modelo | `.learnings/*.md` | El modelo las revisa antes de tareas grandes; «asciende» las útiles | Depende del modelo; solo es texto de instrucciones | sin licencia en la raíz / 22 oct |

Todas las celdas son (oficial): salen del README, la documentación o el código de cada proyecto.

### 1.2 Lo que prometen frente a lo que demuestran

| Proyecto | Promete | Demuestra | Medición de mejora | Problemas reportados |
|---|---|---|---|---|
| ECC | Aprende instintos con confianza (oficial) | El código registra, borra secretos conocidos, caduca pendientes a 30 días y calcula confianza por repetición ([observador](https://github.com/affaan-m/ECC/blob/main/skills/continuous-learning-v2/agents/observer.md)) (oficial) | No se halló | [#4286](https://github.com/affaan-m/ECC/issues/4286), 10 días de uso: ~260 instintos, un cuarto útiles, la mitad repetidos; algunos con confianza 0,85 eran falsos; **se refuerza solo** (de terceros) |
| claude-mem | El agente deja de olvidar (oficial) | Captura y búsqueda | La versión «Lite» reporta 88,9 % contra 51,1 % en recordar decisiones, con tareas generadas por programa ([README](https://github.com/thedotmack/claude-mem)). Mide memoria, no calidad del código (oficial) | [Consumo de tokens](https://github.com/thedotmack/claude-mem/issues/618), [creaba `CLAUDE.md` en subcarpetas](https://github.com/thedotmack/claude-mem/issues/641) (cerrados) (de terceros). Estadísticas anónimas encendidas de fábrica (oficial) |
| claude-reflect | «Recuerda para siempre» (oficial) | Cola y aprobación; 332 pruebas del programa | No mide resultados. Su autor cuenta que la cola de un usuario intenso tenía 102 pendientes, unos 16 reutilizables, y nunca se revisó ([mod](https://github.com/BayramAnnakov/claude-reflect/blob/main/mod/README.md)) (oficial) | Cada mensaje revisado en el «mod» cuesta una llamada (oficial) |
| Claudeception | El agente se vuelve más listo (oficial) | Instrucciones y un gancho; se apoya en artículos ajenos | No se halló | [¿Gasta mucho contexto?](https://github.com/blader/Claudeception/issues/21), [¿cómo escala?](https://github.com/blader/Claudeception/issues/4) (de terceros) |
| Hermes | «Crece contigo» (oficial) | Revisión tras cada turno, escaneo de inyecciones, límites de tamaño, aprobación opcional y un [curador](https://github.com/NousResearch/hermes-agent/blob/main/apps/docs/content/en/user-guide/features/curator.md) que archiva lo no usado sin borrar | Su [kit de evolución](https://github.com/NousResearch/hermes-agent-self-evolution) compara contra tareas apartadas; no vi cifras de mejora para una persona | [Cambiaba skills sin poder bloquearlo](https://github.com/NousResearch/hermes-agent/issues/64926) (cerrado); [el agente es autor, ejecutor y juez de sus skills](https://github.com/NousResearch/hermes-agent/issues/25833) (abierto) (de terceros) |
| Compound Engineering | Cada trabajo facilita el siguiente (oficial) | Un criterio exigente para guardar y prefiere pruebas o reglas antes que notas ([ce-compound](https://github.com/EveryInc/compound-engineering-plugin/blob/main/skills/ce-compound/SKILL.md)) | No se halló en su README | [Peso en contexto](https://github.com/EveryInc/compound-engineering-plugin/issues/63) (cerrado) (de terceros) |
| claude-subconscious | «Más listo cuanto más lo usas» (oficial) | Es una **demostración**, no para producción; lo dice su README | No | Fallos de instalación y ganchos (de terceros) |
| SkillOpt | Mejora skills con validación (oficial) | Solo acepta un cambio si mejora en tareas apartadas | **La mejor hallada.** [Resultados](https://github.com/microsoft/SkillOpt/blob/main/docs/sleep/RESULTS.md): +11,9 puntos en un modelo débil tras 5 noches; **sin la validación, −52,8**. Son pruebas de laboratorio, una sola semilla, hechas por el autor (oficial) | [La comparación se contaminaba](https://github.com/microsoft/SkillOpt/issues/335) con tu `CLAUDE.md` (cerrado); [convierte gustos en reglas rígidas](https://github.com/microsoft/SkillOpt/issues/154), [no hay «deshacer»](https://github.com/microsoft/SkillOpt/issues/247) (abiertos) (de terceros). Manda extractos de tus sesiones al proveedor y **no garantiza que vayan sin secretos** (oficial) |
| agentmemory | Primero en recuperar recuerdos (oficial) | Mide **encontrar** el dato, y avisa que no mide la calidad final | Solo de búsqueda | Fallos de rendimiento y tamaño abiertos (de terceros) |
| self-improving-agent | Mejora continua (oficial) | Plantillas de notas; pide no guardar secretos | No | Fallos de gancho (de terceros) |

### 1.3 Mediciones independientes que importan

- **Skills escritas por el propio modelo:** en [SkillsBench](https://arxiv.org/abs/2602.12670), las skills cuidadas a mano subieron el acierto de 33,9 % a 50,5 %; las que el modelo se escribió solo **no dieron beneficio en promedio** (−1,3 puntos según el texto; la tabla no cuadra del todo). (de terceros)
- **Archivos de contexto** como `AGENTS.md`: [no suben el acierto en general y encarecen más de 20 %](https://arxiv.org/abs/2602.11988). Sirven para prácticas poco comunes del proyecto. (de terceros)
- **Memoria que se acumula:** los errores guardados se [propagan y empeoran](https://arxiv.org/abs/2505.16067) al agente; importa filtrar al agregar y borrar. (de terceros)
- **A favor:** la [memoria de GitHub Copilot](https://blog.github.com/ai-and-ml/github-copilot/building-an-agentic-memory-system-for-github-copilot/), que verifica cada recuerdo contra el código antes de usarlo, subió los PR aceptados de 83 % a 90 % en una prueba A/B. Es el fabricante, con muchísimos usuarios. (oficial)
- [Cursor Bugbot](https://cursor.com/blog/bugbot-learning) aprende reglas de la revisión y apaga las que reciben rechazo. Dice haber subido de 52 % a casi 80 % de hallazgos atendidos, pero **no separa cuánto se debe a lo aprendido**. (oficial)

## 2. Lo que cada CLI ya aprende por su cuenta

| | Claude Code | Codex | Antigravity (`agy`) |
|---|---|---|---|
| ¿Aprende solo? | **Sí, encendido de fábrica** | Sí, **apagado de fábrica** | La consola, no; `/learn` es manual |
| Dónde | `~/.claude/projects/<proyecto>/memory/`, compartido entre worktrees | `~/.codex/memories/` o `memories_v2/` | `AGENTS.md`, `GEMINI.md`, `.agents/rules/`, skills |
| Cuándo | Durante la sesión | En segundo plano, con conversaciones inactivas | Cuando tú lo pides |
| Control | `/memory`, apagar por proyecto o variable | `/memories`, ajustes, borrar | Propuesta que apruebas antes de escribir |

**Claude Code** (oficial, [memoria](https://code.claude.com/docs/en/memory)): guarda quién eres, tus correcciones, datos del proyecto y referencias; carga las primeras 200 líneas o 25 KB del índice; los archivos se editan y borran a mano. Los subagentes pueden tener la suya. Una consolidación nocturna («auto dream») aparece en blogs, no en la documentación consultada: **sin confirmar** (de terceros).

**Codex** (oficial, [memorias](https://learn.chatgpt.com/docs/customization/memories)): se activa con `memories = true`; tacha secretos; se puede excluir lo que usó web o MCP. En el [código](https://github.com/openai/codex/blob/main/codex-rs/config/src/types.rs): **no genera si queda menos de 25 % de cuota**, mira hasta 2 conversaciones por arranque, de 10 días como máximo, inactivas 6 horas, y descarta lo no usado en 30 días. Cuando se enciende, sí gasta cuota.

**Antigravity** (oficial, [/learn](https://antigravity.google/docs/commands/learn/)): redacta una propuesta y solo cambia archivos si la apruebas. Los «Knowledge Items» automáticos eran del editor; un [pedido abierto](https://github.com/google-antigravity/antigravity-cli/issues/2209) dice que la consola no tiene memoria automática (de terceros, sobre la versión 1.5.23; aquí hay 1.6.3 y no se comprobó).

**¿Malacate duplicaría o chocaría?** (inferido)
- Duplica si vuelve a guardar «hechos del proyecto»: Claude ya lo hace, y la misma regla entraría dos veces al contexto.
- Choca si escribe en las carpetas de memoria de una CLI o si sus notas contradicen las de ella.
- **No duplica** lo que ninguna sabe: qué IA rindió mejor en qué, cuánta cuota costó, cómo repartes, y lo que debe valer para las tres.
- Regla propuesta: Malacate **no escribe** en memorias ni en `CLAUDE.md`/`AGENTS.md`/`GEMINI.md` por su cuenta. Lo suyo vive en su base y viaja por el módulo `contexto`. En Ajustes muestra si la memoria de cada CLI está encendida.
- Si la memoria de Claude corre también en las sesiones que abre Malacate (`claude -p`) **no se comprobó**; `--bare` la apaga pero no admite la suscripción ([registro de cambios](https://github.com/anthropics/claude-code/blob/main/CHANGELOG.md)) (oficial). Probarlo en la etapa 0.
- Si instalas un plugin como los de arriba, sus ganchos pueden correr en los turnos de Malacate y gastar cuota. (inferido)

## 3. Elegir modelo aprendiendo

### 3.1 Qué hay

- **Enrutadores entrenados** como [RouteLLM](https://arxiv.org/abs/2406.18665) aprenden de decenas de miles de comparaciones ajenas. No de una persona. (oficial)
- **Bandido multibrazo:** cada combinación (IA, modelo, esfuerzo) es una «palanca»; casi siempre usa la mejor y a veces prueba otra. El muestreo de Thompson es la forma común. (inferido, conocimiento general)
- **Bandido contextual:** además mira rasgos de la tarea. [ParetoBandit](https://arxiv.org/abs/2604.00136) lo hace con presupuesto y olvido gradual, y se evaluó con 1.824 peticiones y 3 modelos. (oficial)
- Ningún enrutador [gana siempre](https://arxiv.org/pdf/2608.06867). (de terceros)

### 3.2 Con pocos datos

Cálculos hechos aquí con la distribución binomial (inferido):

| Tareas por IA | Dos IAs **iguales** (70 % de éxito) que parecen diferir 20 puntos o más | Una IA de 85 % contra otra de 70 %: la peor **gana** | …empatan |
|---|---|---|---|
| 5 | 73 % de las veces | 16 % | 26 % |
| 10 | 46 % | 14 % | 16 % |
| 20 | 23 % | 9 % | 8 % |
| 30 | 12 % | 6 % | 5 % |
| 50 | 4 % | 3 % | 2 % |

- Para distinguir 70 % de 85 % con confianza normal hacen falta unas **120 tareas por IA**; 60 % de 90 %, unas 31; 70 % de 80 %, unas 290. (inferido)
- 8 aciertos de 10 es compatible con un éxito real entre 49 % y 94 % (intervalo de Wilson). (inferido)
- Con unas decenas de tareas **solo se ven diferencias enormes**. Un bandido contextual no tiene con qué aprender. (inferido)

### 3.3 Cómo evitar conclusiones falsas (inferido)

1. Mostrar siempre los conteos («7 de 9»), nunca solo un porcentaje.
2. No sugerir con menos de 10 resultados por lado; llamar «orientativo» hasta 30.
3. Exigir que los intervalos casi no se solapen, o una diferencia grande y sostenida en el tiempo.
4. Comparar solo el mismo tipo de tarea y proyecto.
5. Recordar el sesgo de reparto: si a Claude le tocan las difíciles, parecerá peor. Los datos de quien fue elegido por regla no son una comparación justa.
6. La comparación justa es dar **la misma tarea a dos IAs en worktrees separados**, con permiso, porque gasta doble.
7. Con muchas casillas (14 tipos × varios modelos), alguna parecerá ganadora por azar.
8. Marcar los periodos anómalos: del 21 de diciembre al 3 de enero Claude [cuenta a la mitad](https://support.claude.com/en/articles/19096155-holiday-2026-usage-promotion) (oficial).

### 3.4 Cuando un modelo cambia de versión

- Guardar el **nombre exacto** que informa la CLI, no el apodo («opus»). (inferido)
- Versión nueva = casilla nueva en cero. Lo anterior queda como referencia, etiquetado «versión vieja». (inferido)
- Un modelo también puede cambiar [sin aviso](https://arxiv.org/abs/2604.00136): usar solo los últimos 90 días o dar menos peso a lo viejo ([ventana móvil o descuento](https://arxiv.org/abs/0805.3415)). (oficial: el artículo; inferido: los 90 días)

### 3.5 Cuándo basta una regla con conteos

Casi siempre en Malacate. Pasar a un bandido solo si se cumplen **las tres**: cientos de tareas del mismo tipo, una señal de éxito automática y fiable (pruebas), y la persona acepta que a veces se pruebe una IA «peor» a propósito. (inferido)

## 4. Señales de calidad sin preguntar

| Señal | De dónde sale | Por qué engaña | Peso propuesto |
|---|---|---|---|
| Pruebas pasan al primer intento | Salida del comando | El agente puede [debilitar o editar las pruebas](https://arxiv.org/pdf/2606.07379) para pasar (de terceros). Sin pruebas no hay señal | Fuerte, si el turno no tocó las pruebas |
| Cambio deshecho (`revert`, worktree descartado) | Git y la app | Puede ser que cambiaste de idea, no que estaba mal | Fuerte en contra, si es pronto |
| Corregido después (otro turno cambia las mismas líneas) | Git | Ampliar una función no es corregirla | Media |
| Aceptado o fusionado | Git | Fusionado no es bueno: hay [fallos y reescrituras después](https://arxiv.org/pdf/2609.37985) (de terceros). Quien no programa acepta lo que no puede juzgar (inferido) | **Débil** |
| Sigue vivo a los 7 días | Git | Código que nadie tocó tampoco prueba nada | Media |
| Repetir la petición | Texto de los mensajes | Puedes repetir porque se cortó o porque quieres más (inferido) | Débil |
| Cambiar de IA a mano | La app | Puede ser por cuota, costumbre o curiosidad | De **preferencia**, no de calidad |
| «Ya quedó» dicho por la IA | Respuesta | Los agentes aciertan solo [53 %](https://arxiv.org/abs/2611.02207) al juzgar su código (de terceros) | Ninguno |
| Hallazgos de una revisión | Otra IA | Algunos son falsos | Media; contar solo los que se arreglaron |
| Cuánto tardaste en contestar, sensación de rapidez | La app | En un estudio, expertos creyeron ir 20 % más rápido y fueron [19 % más lentos](https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/) (de terceros, herramientas de 2025) | Ninguno |

Regla (inferido): una sola señal débil nunca cuenta. Cada resultado es **bueno**, **malo** o **no se sabe**, y «no se sabe» no se convierte en éxito.

## 5. Cuidar la cuota

La cuota se puede leer sin gastar en las tres ([capacidades](capacidades-cli.md)) (oficial y comprobado allí).

| Idea | Cómo | Riesgo |
|---|---|---|
| Trabajo secundario a la IA que sobra | Documentar, resumir, buscar → la de más cuota libre | Calidad menor en tareas sin medición; el proyecto viaja a otra empresa |
| Ventana por reiniciarse | Si queda mucho y reinicia pronto, adelantar tareas **ya en cola** | Inventar trabajo para «no desperdiciar» gasta el límite semanal |
| Bajar esfuerzo | En tareas mecánicas, un nivel menos; subir tras un fallo | En Opus 5.6, máximo tarda [26,1 min contra 4,6 en medio](https://artificialanalysis.ai/models/claude-opus-5-6) y puntúa más (de terceros) |
| Modelo más barato | Luna, Haiku, Hydrogen para volumen | Un modelo débil reintenta y sale caro ([tabla](virtudes-ia.md#velocidad-y-cuota)) |

Todo lo anterior es (inferido) salvo lo enlazado.

**El riesgo principal:** cambiar calidad por ahorro sin avisar. Reglas: cada elección por ahorro se ve en el motivo («Antigravity documenta: tu cuota de Claude va en 82 %»); nunca se abarata la implementación ni la revisión sin permiso; hay un botón «rehacer con la IA de siempre». No usar trucos como enviar mensajes vacíos para adelantar ventanas, ni gastar créditos de reinicio solo. (inferido)

**Tu ejemplo.** «Uso Claude y Codex; que Antigravity documente». Es razonable como **regla de cuota**, no como hallazgo de calidad: no hay prueba de documentación técnica que distinga a las tres ([virtudes](virtudes-ia.md#tabla-tarea--ia)). Se puede sugerir desde el primer día en que se vea su cuota libre, y necesita: Antigravity encendido en ese proyecto, que aceptes que Google reciba esos archivos, y revisar unas cuantas entregas. Con plan gratis o AI Plus solo tendrá Helium o Hydrogen. (inferido)

## 6. Riesgos

| Riesgo | Evidencia | Defensa |
|---|---|---|
| **Envenenar la memoria** con texto de un repo o página | Cisco logró que un paquete malicioso reescribiera la memoria y los ganchos de Claude Code ([informe](https://blogs.cisco.com/ai/identifying-and-remediating-a-persistent-memory-compromise-in-claude-code), abr 2026). Anthropic bajó la autoridad de la memoria (de terceros). Escribir y leer memoria con más agresividad [aumenta la exposición](https://arxiv.org/abs/2606.04329) (de terceros) | Aprender solo de **hechos de la app** (eventos, Git, códigos de salida) y de **lo que tú escribes**; nunca de páginas, archivos o respuestas de una IA. Aprobar antes de guardar texto |
| Aprender un mal hábito | Instintos falsos con confianza alta ([ECC #4286](https://github.com/affaan-m/ECC/issues/4286)) (de terceros) | Caducidad, revisión humana, apagar lo que coincida con fallos |
| **Reforzarse solo** | Mismo aviso: seguir la regla sube su confianza (de terceros) | La confianza sube por **resultados**, nunca por repetición; lo hecho porque la regla lo mandó no la confirma |
| Sentirse vigilado | (inferido) | Todo local, lista visible de lo que se anota, pausa y borrado; no anotar fuera de la app |
| Datos sensibles guardados | El filtrado de secretos es [parcial](https://github.com/microsoft/SkillOpt/tree/main/docs/sleep) (oficial) | Guardar tipos, conteos y rutas; no el texto de mensajes ni salidas |
| Gastar cuota aprendiendo | Quejas de [ECC](https://github.com/affaan-m/ECC/issues/1575) y [claude-mem](https://github.com/thedotmack/claude-mem/issues/618) (de terceros); Codex se frena bajo 25 % (oficial) | La versión mínima no llama a ningún modelo |

## 7. Cómo se le muestra a la persona

| App | Qué hace bien |
|---|---|
| [ChatGPT](https://help.openai.com/en/articles/8590148-memory-faq) | Resumen de lo que sabe, de dónde salió, corregir escribiendo, «no lo menciones», chats temporales, apagar y borrar. Borrar un recuerdo no borra el chat de origen (oficial) |
| [Copilot](https://docs.github.com/en/copilot/concepts/agents/copilot-memory) | Cada recuerdo con cita al código, se verifica antes de usar, caduca a los 28 días sin uso, se borra (oficial) |
| [Cursor Bugbot](https://cursor.com/blog/bugbot-learning) | Reglas candidatas → activas → apagadas; se editan y borran (oficial) |
| [claude-reflect (mod)](https://github.com/BayramAnnakov/claude-reflect/blob/main/mod/README.md) | Una tira con **Guardar, Editar, Saltar** en el momento; repetidas se juntan con contador; pausa (oficial) |
| [Hermes](https://github.com/NousResearch/hermes-agent/blob/main/apps/docs/content/en/user-guide/features/curator.md) | Ensayo sin cambios, fijar, archivar en vez de borrar (oficial) |
| [Claude Code](https://code.claude.com/docs/en/memory) | Avisa «Saved 2 memories»; son archivos de texto (oficial) |

Para Malacate (inferido): una pantalla **«Lo que aprendí»** con tarjetas en palabras normales: qué noté · en qué me baso («11 tareas, del 3 al 20») · qué propongo · qué cambiaría · **Aceptar / Ahora no / Nunca** · **Deshacer**. Arriba: **Pausar**, **Borrar todo** y «ver los datos». Lo aceptado aparece como una regla más de `reparto`, marcada «aprendida». Un resumen semanal, no un aviso por cada cosa.

## Qué adoptar

1. Aprender de los **eventos que Malacate ya guarda** ([ADR 0004](../adr/0004-registro-de-eventos.md)) y de Git; sin un modelo observador.
2. Lo aprendido son **reglas visibles de `reparto`** (datos), no texto escondido ni un modelo.
3. **Proponer y aprobar** por defecto, como `/learn`, SkillOpt-Sleep y claude-reflect.
4. Cada aprendizaje con **evidencia** (conteos y enlaces a los hilos) y **motivo** visible.
5. **Caducidad** y revisión: si no se usa o deja de cumplirse, se apaga solo.
6. Separar **preferencia** (lo que tú eliges) de **calidad** (lo que funcionó).
7. Contar por **versión exacta** del modelo, proyecto y tipo de tarea.
8. **Deshacer** en un paso y archivar en vez de borrar; borrar de verdad cuando lo pidas.
9. Probar las reglas nuevas con la **tabla de casos** y contra el historial antes de ofrecerlas.
10. Si algún día escribe un modelo las reglas, **validarlas con tareas apartadas** (idea de SkillOpt).

## Qué evitar

1. Que la confianza suba por repetir lo que la propia regla mandó.
2. Un agente de fondo que lea toda la transcripción en cada turno.
3. Escribir solo en `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, skills o memorias de las CLIs.
4. Aprender de texto de repos, páginas, resultados de herramientas o respuestas de otra IA.
5. Contar «aceptado» como «bueno».
6. Sacar conclusiones de 5 o 10 tareas.
7. Cambiar modelo o esfuerzo para ahorrar sin decirlo.
8. Instalar uno de esos plugins como base: traen su propio almacén, su consumo y sus ganchos.

## Qué observa → qué puede ajustar

Las cantidades son de arranque, no medidas (inferido).

| # | Qué observa | Qué puede ajustar | Datos mínimos | Cómo se deshace |
|---|---|---|---|---|
| 1 | Casi solo usas Claude y Codex; Antigravity tiene cuota libre | **Sugerir** que Antigravity documente | 2 semanas y cuota de las otras sobre 70 % alguna vez | Apagar la regla «aprendida»; «rehacer con la de siempre» |
| 2 | Cambias a mano la IA propuesta, siempre igual para un tipo de tarea | Sugerir esa IA como primera | 5 de las últimas 6 veces | Apagar la regla; vuelve la de fábrica |
| 3 | Eliges el mismo modelo, esfuerzo o modo | Preseleccionarlo (nunca «Sin freno») | 3 seguidas | Elegir otro |
| 4 | Una IA agota su ventana de 5 h a media tarea | Proponer empezar las tareas largas en otra | 3 cortes en 2 semanas | Apagar la regla |
| 5 | Ventana por reiniciarse, con cuota y tareas en cola | Sugerir adelantarlas | 1 lectura de cuota | Cancelar el hilo |
| 6 | Pruebas fallan al primer intento con esfuerzo bajo | Subir esfuerzo tras el fallo (ya es regla) | 1 fallo | Automático al terminar el hilo |
| 7 | Tareas simples pasan igual con esfuerzo menor | Sugerir bajar un nivel | 20 por nivel, sin más fallos | Apagar la regla |
| 8 | Un tipo de tarea se deshace mucho más con una IA | Avisar que contradice la regla y sugerir otra | 30 por IA para afirmarlo; 10 como aviso | Apagar; los datos quedan |
| 9 | Revisor de una IA da muchos hallazgos que nadie arregla | Sugerir otro revisor (nunca quitar la revisión) | 30 hallazgos | Volver al anterior |
| 10 | Versión nueva de un modelo | Reiniciar sus conteos y avisar | 1 aparición | Ver la versión vieja |
| 11 | Siempre corres el mismo comando para comprobar un proyecto | Sugerirlo como comprobación del proyecto | 5 veces | Quitarlo en ajustes |
| 12 | Escribes varias veces la misma indicación | Sugerir guardarla como decisión en `contexto` | 3 veces (textos casi iguales) | `quitar_decision` |
| 13 | Los ayudantes gastan más y no terminan mejor | Sugerir trabajar con una sola IA | 20 con y 20 sin | Volver a permitirlos |
| 14 | Una regla aprendida no se usa o sus resultados empeoran | Apagarla sola y avisar | 60 días sin uso, o 3 fallos seguidos | Encenderla |

## Qué puede cambiar solo, qué solo sugiere y qué nunca toca

**Cambia solo** (reversible, sin bajar calidad, y se ve)
- Sus conteos y reiniciarlos al cambiar de versión.
- Preseleccionar tu última elección de modelo y esfuerzo.
- En **empates** que las reglas ya declaran, elegir la IA permitida con más cuota.
- **Apagar** una regla que aprendió y dejó de servir.
- Aplicar una regla que **tú ya aceptaste**.

**Solo sugiere**
- Cualquier regla nueva o cambio de orden de `reparto`.
- Cambiar de modelo, esfuerzo o IA para ahorrar.
- Mandar un tipo de tarea a una IA que antes no recibía esos archivos.
- Guardar una decisión o indicación en `contexto`, o escribir en cualquier archivo del proyecto.
- Comparar dos IAs en paralelo (gasta doble).

**Nunca toca**
- Permisos, modos y la lista de frenos del [ADR 0006](../adr/0006-permisos-automaticos.md); nunca enciende «Sin freno».
- Qué IAs están encendidas en un proyecto ni los límites de ayudantes.
- Gasto de dinero, créditos de reinicio, planes o cuentas.
- Memorias y configuración propias de cada CLI.
- La revisión por otra empresa (no la quita).
- Datos de un proyecto para otro, salvo que lo pidas.

## Versión mínima: sin llamar a ningún modelo

Todo sale de la base local, con consultas y reglas fijas (inferido):

1. **Anotar** por turno o ayudante los campos de [«Qué medir»](virtudes-ia.md#qué-medir-en-malacate-para-corregir-las-reglas): tipo, IA, modelo exacto, esfuerzo, cuota antes y después (informada, estimada o desconocida), pruebas, qué pasó con el cambio y si la elegiste tú.
2. **Tipo de tarea:** el que propone `delegar`; en turnos normales, por los archivos tocados (`docs/` → documentación, pantallas → frontend) o «otro». Nunca adivinar con un modelo.
3. **Contar** resultados bueno, malo o no se sabe.
4. **Unas pocas reglas de aviso** (filas 1, 2, 3, 4, 10 y 14 para empezar).
5. **Pantalla «Lo que aprendí»** con aceptar, deshacer, pausar y borrar.

Encaja como un módulo `aprendizaje` que lee eventos y **propone** reglas; `reparto` sigue siendo el único que decide y `cuotas` el único que sabe cuánto queda. Se apaga sin romper nada. (inferido)

**Límites:** la cuota antes y después no se atribuye bien si hay hilos en paralelo o usas la misma cuenta fuera de Malacate; marcarla «estimada». Las indicaciones repetidas solo se detectan si el texto es casi igual.

**Qué justificaría algo más complejo** (inferido)

| Pasar a | Solo si |
|---|---|
| Un modelo barato que resuma correcciones en una propuesta de texto | Ves que repites correcciones que las reglas no captan, y aceptas el gasto |
| Repetir tareas pasadas para validar una regla o skill | Hay pruebas automáticas y sobra cuota |
| Bandido (Thompson con descuento) | Cientos de tareas por tipo y señal fiable |
| Contextual o enrutador entrenado | Miles de tareas; una sola persona difícilmente llega |

## Lo que no se pudo confirmar

- Que alguno de los plugins mejore el trabajo real de una persona.
- Cómo se comporta la memoria de Claude y Codex dentro de las sesiones que abrirá Malacate.
- Si `agy` 1.6.3 aprende algo solo, o lee los «Knowledge Items» del editor.
- «Auto dream» de Claude Code.
- Cómo estimar con justicia la cuota gastada por una tarea cuando hay varias a la vez.
- Ninguna fuente comparó aprendizaje con reglas simples para un solo usuario.
- Actividad y problemas se miraron por búsquedas de avisos, no revisando todos.
- Vistos solo por título o resumen de búsqueda, no leídos: los artículos sobre trampas en pruebas (2606.07379), fallos tras fusionar (2609.37985), la página de memoria de Copilot y la de ChatGPT. Los de RouteLLM y ventana móvil (2406.18665, 0805.3415) se citan de conocimiento previo, sin abrirlos hoy.
