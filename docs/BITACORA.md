# Bitácora de Malacate AI

Cronológica, append-only. Nuevas entradas al final. Toda decisión lleva `[quién]`.

Detalle mínimo del proyecto: **normal** (`breve` · `normal` · `detallado`). Sube a
`detallado` cuando se aprendió algo, es un proceso que alguien va a repetir, hubo un incidente
o una decisión con alternativas: no es lo mismo "hoy hice un pastel" que "hoy aprendí esta
receta" con sus pasos. Plantillas en `metodo:documentacion`.

Los imprevistos que dejan regla van a `docs/LECCIONES.md` y se enlazan aquí (`L-000N`).
Cuando supere ~2000 líneas, archivar en `bitacora/<año>-Q<n>.md` y dejar aquí índice + últimas.

---

## 2026-12-23: Inicio del proyecto y primer diseño visual

**Contexto:** el prototipo anterior mostró que se puede cambiar de IA sin perder el contexto. MiguelRumbo amplió la idea a un espacio de trabajo completo y abrió este repo.

**Hecho:**
- docs: diseño del producto, requisitos, arquitectura, siete módulos de las etapas 0 a 2, ADR 0001 a 0005, seguridad y lecciones heredadas del prototipo.
- Entorno: `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.claude/settings.json` con dev-stack y `.metodo/uso.json`.
- Diseño: seis pantallas, estados, sistema visual y una muestra en modo oscuro en `diseno/malacate.fig`.

**Decisiones:**
- [MiguelRumbo] Repo `MiguelRumbo/Malacate-AI`, que adopta el nombre propuesto por Claude.
- [MiguelRumbo] Módulos con contratos, para saber dónde está cada cosa → ADR 0001
- [MiguelRumbo] Empezar por el diseño visual en OpenPencil.

**Propuestas sin confirmar:**
- [Claude→MiguelRumbo] App nueva que rescata ideas del prototipo, no su código tal cual.
- [Claude→MiguelRumbo] Primer corte: etapas 0 a 2.
- [Claude→MiguelRumbo] ADR 0002 a 0005.
- [Claude→MiguelRumbo] Dirección visual: el hilo, los nudos y los colores de tintes.
- [Claude→MiguelRumbo] Comentarios `minimos`, bitácora `normal` y commits directos en `main` solo para `docs(bitacora)` y `chore`.

**Descartado:**
- Microservicios, plugins binarios propios y reconstruir todo el estado desde eventos: ver [arquitectura](arquitectura.md#patrones-de-diseño).

**Imprevistos:**
- El programa de OpenPencil no podía guardar en esta carpeta. Se usó su CLI sobre el archivo: ver [entorno](guias/entorno-ia.md#editar-las-pantallas).

**Pendientes:**
- [ ] Aprobar o ajustar el diseño del producto y el visual.
- [ ] Aclarar si la app se usará con código del trabajo.
- [ ] Elegir licencia antes de distribuir.
- [ ] Diseñar ventana angosta, foco de teclado y movimiento.

**Siguiente paso sugerido:** revisar las pantallas. Con el diseño aprobado, escribir el plan de la etapa 0.

## 2026-12-23: Investigación, permisos automáticos y reparto entre IAs

**Contexto:** MiguelRumbo aprobó el estilo visual, señaló que faltaban detalles (límites, modelo y modo, worktrees, GitHub, navegador, agentes de varias IAs) y pidió investigar cómo lo resuelven otras apps.

**Proceso:** subagentes investigaron las tres CLIs, las virtudes de cada IA y las interfaces de otras apps. Todo quedó en `docs/investigacion/`, con sus fuentes y lo que no se comprobó. No se envió ningún mensaje a un modelo para probar las CLIs.

**Hecho:**
- docs: ADR 0006 a 0008; módulos `cuotas`, `reparto`, `delegacion` y `aprendizaje`; actualizados arquitectura, requisitos (RF-20, RF-21, RNF-03 y RF-25 a RF-29, RF-37 a RF-39, RF-42 a RF-49 y RF-53), diseño, seguridad y módulos existentes.

**Decisiones:**
- [MiguelRumbo] Estilo visual aprobado. El diseño del producto sigue propuesto.
- [MiguelRumbo] Automático por defecto en todas las IAs; solo se detiene lo peligroso → [ADR 0006](adr/0006-permisos-automaticos.md)
- [Claude→MiguelRumbo] Los cuatro modos y la lista de frenos → ADR 0006 (aceptado en lo general; falta comprobar el freno)
- [MiguelRumbo] Que una IA despliegue agentes de otras, con reglas modificables → [ADR 0007](adr/0007-reparto-y-delegacion.md)
- [Claude→MiguelRumbo] Cómo hacerlo: `relevo` se divide en `cuotas` y `reparto`, y se agrega `delegacion` → ADR 0007 (propuesto)
- [MiguelRumbo] Opus orquesta y planea; los subagentes van en Sonnet.
- [MiguelRumbo] Que la app aprenda sola del uso y ajuste el reparto → [ADR 0008](adr/0008-aprendizaje-continuo.md)
- [Claude→MiguelRumbo] Aprender con conteos, sin llamar a un modelo, en tres niveles de libertad → ADR 0008 (propuesto)
- [Claude→MiguelRumbo] Sin freno no se detiene ante nada; en Auto, lo que no se reconoce se pregunta.
- [Claude→MiguelRumbo] Si dos reglas empatan gana la de más arriba; `hilos` crea la llave de cada turno.

**Diseño:** `diseno/malacate.fig` pasa de 9 a 23 láminas: 16 pantallas, estados, piezas, movimiento, sistema visual y tres muestras en modo oscuro.

**Imprevistos:**
- La maqueta de Motores mostraba para Antigravity un medidor «Día»; se corrigió a 5 horas y semana por grupo de modelos.
- OpenPencil deja dibujar y guardar en un archivo abierto por la persona, pero no crear ni abrir otros: ver [entorno](guias/entorno-ia.md#editar-las-pantallas).

**Consumo de la investigación:** no se anotó la cifra.

**Pendientes:**
- [ ] Comprobar en la etapa 0: freno real en modo automático, delegación real y error de cuota ([lista completa](investigacion/capacidades-cli.md#7-pendiente-para-la-etapa-0)).
- [ ] Aprobar el diseño del producto y los ADR 0007 y 0008.
- [ ] Comprobar en la etapa 0 si la memoria propia de Claude y Codex actúa dentro de las sesiones de Malacate, y si se puede saber cómo va una sesión en la nube.
- [ ] Diseñar ventana angosta y el mapa con muchos trabajos.
- [ ] Que otra IA revise las reglas de reparto donde gana Claude.
- [ ] Confirmar las etapas asignadas a los requisitos nuevos y la división del navegador (etapas 3 y 6).

**Siguiente paso sugerido:** con el diseño del producto aprobado, escribir el plan de la etapa 0.

## 2026-12-23: Contexto compartido, entorno y consumo

**Contexto:** MiguelRumbo aprobó el diseño visual y pidió sumar un panel de contexto del proyecto, el entorno, el desglose de la conversación y telemetría local de tokens, caché, costo por API y tiempos, global y por IA. Dio como referencia tres capturas de la app de Claude.

**Hecho:**
- docs: ADR 0009, módulo `consumo`, ampliación de `contexto`, requisitos RF-54 a RF-59 y RF-62 a RF-65, y [telemetría](investigacion/telemetria.md) con precios del día.
- Diseño: `diseno/malacate.fig` pasa de 23 a 32 láminas. Las cifras son inventadas y salen de un ejemplo cuyas sumas cuadran.

**Decisiones:**
- [MiguelRumbo] El contexto del proyecto se comparte entre todas las IAs.
- [MiguelRumbo] Medir consumo y tiempo, sumados y por IA, y compararlos con el precio por API.
- [Claude→MiguelRumbo] Memoria pasa de Equipo a la pestaña Contexto; Consumo va en la barra lateral.
- [Claude→MiguelRumbo] Medir desde la etapa 1, con una forma común para las tres IAs → [ADR 0009](adr/0009-consumo-local.md) (propuesto)

**Aprendizaje:** «entrada» no significa lo mismo en cada CLI. Codex incluye la caché; Claude y Antigravity no. Sumarlas sin traducir da totales falsos.

**Pendientes:**
- [ ] Comprobar las mediciones con turnos reales en la etapa 0; gasta cuota y se pide permiso antes.
- [ ] Definir de dónde se actualizan los precios.
- [ ] Aprobar el diseño del producto y los ADR 0007 a 0009.

**Siguiente paso sugerido:** con el diseño del producto aprobado, escribir el plan de la etapa 0.

## 2026-12-23: Etapa 0, motores y freno

**Contexto:** MiguelRumbo aprobó el diseño, los ADR y pidió empezar el desarrollo con agentes y modelos a criterio de Claude.

**Hecho:** plan de la etapa 0, contratos 0.2.0, adaptadores de Claude, Codex y Antigravity, freno de permisos y programa `ensayo`. 97 pruebas sin red ni cuota. Ningún mensaje enviado a una IA real desde Malacate.

**Decisiones:**
- [MiguelRumbo] Aprobar el diseño y los ADR 0002 a 0005 y 0007 a 0009; elegir modelos según el trabajo.
- [Claude→MiguelRumbo] En Auto contesta la app, no el revisor de cada CLI → [ADR 0010](adr/0010-sesiones-y-freno-en-la-app.md)
- [Claude] Los agentes del freno, los adaptadores y la revisión van en Opus por su riesgo.
- [Claude] No ofrecer Auto con Antigravity mientras cumpla permisos guardados sin consultar.
- [Claude] Codex usa un perfil propio que solo lee el proyecto.

**Imprevistos:** el encierro normal de Codex permitía leer todo el disco y publicar en un remoto local. El auditor encontró además formas de borrar y reescribir historia con comodines. Todo quedó corregido con su prueba ([hallazgos](planes/2026-12-23-etapa-0-prueba-real.md#hallazgos-de-t7)).

**Pendientes:**
- [ ] Ensayo con las tres IAs reales, con permiso de MiguelRumbo.
- [ ] Resolver las sospechas M6 en Claude.
- [ ] Reducir las preguntas innecesarias anotadas en el plan.

**Siguiente paso sugerido:** el ensayo real, cuando se reinicie la cuota de Claude.

## 2026-12-23: Etapa 0, ensayo con las IAs reales

**Contexto:** MiguelRumbo autorizó el ensayo al reiniciarse la cuota de Claude.

**Hecho:** relevo, freno y ayudante comprobados con Claude, Codex y Antigravity ([resultado](planes/2026-12-23-etapa-0-prueba-real.md#resultado-del-ensayo-real-2026-12-23)). Se corrigieron dos fallos que las pruebas simuladas no mostraban.

**Decisiones:**
- [Claude] Usar modelos ligeros en el ensayo para gastar menos cuota.
- [Claude] Avisar a Codex de su entorno limitado al abrir cada conversación, sin quitar las instrucciones personales.

**Imprevistos:**
- Se anunciaron unos 12 mensajes y fueron 39, por repetir tras cada corrección.
- Antigravity crea archivos sin consultar y deja una carpeta `mcp/malacate` en su configuración.

**Aprendizaje:** un acierto no basta con una IA. El freno de Codex pasó la primera vez y falló la segunda; se dio por bueno tras cuatro seguidas.

**Pendientes:**
- [ ] Encontrar cómo hacer que Antigravity consulte antes de escribir, o contenerlo por fuera.
- [ ] Guardar el error de cuota agotada la primera vez que ocurra.

**Siguiente paso sugerido:** cerrar la rama y planear la etapa 1, la primera ventana.

## 2026-12-23: Checks y unión automática

**Hecho:** cada pull request revisa formato, avisos y pruebas de Rust en Linux ([checks](../.github/workflows/checks.yml)). El código se formateó una sola vez con `rustfmt`.

**Decisiones:**
- [MiguelRumbo] Unir solo cuando todo esté en verde, exigido por el ruleset de `main`.
- [Claude] El ruleset exige un solo trabajo, «Todo en verde», que espera a los demás. Así se agregan revisiones sin tocarlo.
- [Claude] Sin excepciones: tampoco `docs(bitacora)` ni `chore` entran directo a `main`.
- [Claude] Las acciones de terceros van fijadas por commit, y el flujo solo puede leer el repositorio.

## 2026-12-23: Plan de la etapa 1

**Contexto:** MiguelRumbo pidió abrir el pull request de la etapa 0 y planear la etapa 1.

**Hecho:** pull request 1 abierto; [plan de la etapa 1](planes/2026-12-23-etapa-1-continuidad.md) y ADR 0011 y 0012, los tres por aprobar.

**Decisiones:**
- [Claude→MiguelRumbo] Partir la etapa en tres cortes que se pueden usar: primera ventana, relevo, y contexto con rescate.
- [Claude→MiguelRumbo] En el primer corte cada proyecto usa una sola IA: cambiarla sin el paquete de contexto la dejaría sin saber nada.
- [Claude→MiguelRumbo] Encerrar a Antigravity con `bwrap` en Linux y apagarla donde no haya encierro.

**Comprobado sin enviar mensajes:** dentro del encierro Antigravity conserva su sesión y solo escribe en su copia.

**Imprevistos:**
- Proteger `.git/config` no basta: se podía mover `.git` entera. Hay que montarla aparte.
- Ocultar todo el bus del sistema le quita la sesión; se deja pasar solo el llavero.

**Pendientes:**
- [ ] Aprobación del plan y de los dos ADR.
- [ ] Instalar `libwebkit2gtk-4.1-dev`.

## 2026-12-23: Corte 1A, primera ventana

**Contexto:** MiguelRumbo aprobó el plan de la etapa 1 y pidió seguir hasta abrir el pull request.

**Hecho:** la app abre una ventana con proyectos, conversación guardada, permisos, cola, Detener y Continuar. Antigravity trabaja encerrada en Linux.

**Decisiones:**
- [MiguelRumbo] Aprobar el plan, los ADR 0011 y 0012 y sus descargas; `cargo-audit` se agregó con su permiso.
- [Claude] Toda `.git` queda en solo lectura para Antigravity, así que no puede guardar cambios en Git. Proteger solo algunos archivos se podía rodear.
- [Claude] Del llavero pasa únicamente la clave de Antigravity, por su ruta. Se descartó apagarla y se descartó un llavero aparte.
- [Claude] Cada proyecto guarda por separado sus conversaciones de Antigravity. No se ven las que la persona tenga en `agy`.
- [Claude] `EventoMotor::Sesion` significa «la IA ya recibió el mensaje». El tipo no cambia, se aclara en el contrato.
- [Claude] Un mensaje que la IA no recibió sale antes que el siguiente, salvo que la persona lo haya detenido.
- [Claude] Tras dos fallos seguidos sin recibir el mensaje se olvida la sesión de esa IA, y se avisa.
- [Claude] No se registran carpetas ocultas de la carpeta personal: ahí hay llaves y sesiones.
- [Claude] La pantalla no espera a revisar las IAs para mostrar la conversación.

**Comprobado:**
- Pruebas de Rust y de pantalla, y revisión de dependencias sin vulnerabilidades conocidas.
- Ventana real con IAs simuladas: permisos, cola, detener, límite, cierre con trabajo en marcha y muerte repentina a media respuesta.
- La ventana reconoce las tres IAs instaladas y Antigravity abre sesión dentro del encierro. No se envió ningún mensaje real.

**Imprevistos:**
- La auditoría encontró tres fallos altos en el encierro y la revisión, dos formas de perder un mensaje. Corregidos; dejaron las lecciones L-0007 y L-0008 y ampliaron la L-0006.
- El modo automático bloqueó una comprobación contra el llavero real. Se hizo con uno falso en un bus privado.

**Pendientes:**
- [ ] A11: prueba con IAs reales, hasta 5 mensajes por IA. Pide permiso porque gasta cuota.
- [ ] Probar el diálogo del sistema para elegir carpeta; en la prueba el proyecto se agregó directo a la base.
- [ ] Decidir los riesgos abiertos de [seguridad](seguridad.md).
- [ ] Al llegar el relevo (1B): `continuar` arrastra el modelo y el esfuerzo de la IA anterior.

## 2026-12-23: Corte 1B, relevo entre IAs

**Contexto:** MiguelRumbo pidió seguir con el corte 1B. El [ADR 0013](adr/0013-relevo-entre-ias.md) dice cómo se decidió el relevo.

**Hecho:** si una IA llega a su límite, otra del proyecto continúa con lo necesario para entender el trabajo; si ninguna puede, el hilo espera y sigue solo, aunque se cierre la app. La ventana enseña la cuota de cada IA, el nudo con lo que recibió la que entra, el orden de relevo y las decisiones del proyecto.

**Decisiones:**
- [MiguelRumbo] Que el trabajo continúe con otra IA o espere y siga solo.
- [Claude] Un proyecto que ya existía sigue con una sola IA hasta que la persona encienda otra: encenderla autoriza que reciba la conversación.
- [Claude] Lo que un hilo espera se guarda en disco; antes se deducía del historial y podía revivir otro mensaje.
- [Claude] Sin la persona, un mensaje tiene como mucho 5 turnos por hora y 20 por día, y vale el modo con menos libertad entre el pedido y el de hoy.
- [Claude] Elegir a mano una IA agotada la intenta una vez. Si se agota mientras el mensaje esperaba en la cola, decide el relevo.
- [Claude] Un repositorio que toma objetos de otro (`git clone --shared`) viaja sin su estado de Git: no se distingue de uno fabricado.

**Comprobado:**
- Pruebas de Rust y de pantalla, y revisión de dependencias. Las de `hilos` se repitieron varias veces por ser de tiempos.
- Ventana real con IAs simuladas, sobre una copia de los datos del corte 1A: relevo doble, espera que continúa sola, cola, cancelar, y cerrar y reabrir en plena espera.
- El filtro del llavero de Antigravity, con el llavero real y permiso de MiguelRumbo. Cierra la duda del corte anterior.

**Imprevistos:**
- Una auditoría y una revisión encontraron un reintento sin fin y varios casos en que se perdía o confundía el mensaje. Corregidos con sus pruebas; dejaron las lecciones L-0009 y L-0010.
- La segunda auditoría encontró que una contraseña quedaba sin tapar si había `::` cerca, y que el archivo auxiliar de la base la conservaba. Corregido.
- Una prueba inestable mostró que elegir una IA a mano valía distinto según el momento. Ahora se guarda con el mensaje.

**Delegado:** `cuotas`, `contexto`, `git`, `consumo` y las pantallas a Sonnet; dos auditorías y una revisión a Opus.

**Pendientes:**
- [ ] A11: prueba con IAs reales, ahora también con un relevo. Pide permiso porque gasta cuota.
- [ ] MiguelRumbo decide si quitar una IA debe detener el turno que ya tiene en marcha. Hoy no.
- [ ] La pantalla no deja cambiar el modo de fábrica de un proyecto (C5).
- [ ] Decidir los riesgos abiertos de [seguridad](seguridad.md).

## 2026-12-23: Prueba con IAs reales (A11)

**Contexto:** MiguelRumbo autorizó la prueba con Claude al 92 % de su ventana de 5 horas. Se usaron 11 mensajes de los 15 acordados: 1 de Claude, 5 de Codex y 5 de Antigravity, en un proyecto desechable.

**Comprobado, en la ventana real de Linux:**
- Claude escribe una función; Codex la continúa solo, sabe qué hizo Claude y respeta la decisión del proyecto. El límite de Claude se anotó a mano en la base: no se agotó de verdad.
- Cambiar a mano a Antigravity y volver a Codex.
- Ejecutar pruebas y publicar piden permiso; al negarlos no se ejecuta ni se publica nada.
- Detener y continuar con la misma IA. Matar la app a media respuesta: al abrir queda interrumpida, no se repite sola y otra IA sabe hasta dónde se llegó.

**Imprevistos:**
- Codex aseguró que las pruebas habían corrido, cuando el permiso se negó: el paquete llevaba la acción sin su resultado. Ahora dice si falló, se negó o quedó sin terminar. Repetido con Antigravity, contestó bien. Dejó la lección L-0011.
- Codex no publicó porque dio por hecho que no podía, sin pedir permiso. Se aclaró el aviso que recibe y en el siguiente intento lo pidió.

**Decisiones:**
- [Claude] No se guarda lo que respondió cada acción en el paquete, solo cómo acabó.

**Pendientes:**
- [ ] Un límite real, no anotado a mano.
- [ ] Probar el diálogo del sistema para elegir carpeta, y la app en Windows y macOS.

## 2026-12-23: Codex pide permiso al escribir

**Contexto:** en el relevo con un límite real, Codex no pudo escribir el archivo que seguía, no pidió permiso y el turno salió como terminado. MiguelRumbo pidió corregirlo desde la nube.

**Causa:** Codex escribió con un comando en vez de su herramienta de archivos. Ese camino no pregunta solo: el encierro lo bloquea y Codex 0.172 ni siquiera lo informa. Además, al retomar una conversación, el aviso de Malacate no le llegaba al modelo.

**Hecho:** el aviso viaja en cada turno y le dice a Codex qué herramienta usar; si aun así choca, Malacate se lo dice a mitad del turno; si termina sin pedir permiso, el hilo queda interrumpido y se ve qué falló.

**Decisiones:**
- [Claude] No abrir el encierro: escribir sin consultar permitiría también borrar y cambiar automatismos sin preguntar.
- [Claude→MiguelRumbo] Exigir Codex 0.179 o posterior en Preguntar y Auto. Con una anterior no se puede saber si algo quedó bloqueado.
- [Claude] Un solo empujón por turno, para no gastar cuota sin fin.

**Comprobado, sin gastar cuota:** Codex 0.180 real, con un modelo falso local y las reglas de permiso de la app, en una conversación nueva y en una retomada: escribe con permiso, se recupera tras el bloqueo, y queda pendiente si se rinde. Con 0.172 se reprodujo el fallo.

**Imprevistos:**
- Con Codex instalado por npm, el encierro no dejaba leer su propio programa y fallaban todos los comandos. Corregido.

**Pendientes:**
- [ ] Repetir el relevo real con Codex actualizado. Pide permiso porque gasta cuota.
- [ ] Ver cómo se nota un bloqueo en macOS y Windows.

## 2026-12-23: Corte 1C, contexto y rescate

**Contexto:** MiguelRumbo se quedó sin límite en su PC y pidió seguir el 1C desde la nube, para retomarlo ahí después. Se construyó sin sus CLIs ni sus cuentas.

**Hecho:**
- C1 a C7 del [plan](planes/2026-12-23-etapa-1-continuidad.md): retomar copias a medias, adjuntar archivos y elegir qué IA los recibe, ver y liberar espacio, reglas por proyecto, ajustes y Sin freno, entorno con los archivos de cada IA, y conversaciones de 10,000 eventos.
- C8 a medias: el código y las pruebas pasan la revisión de tipos para Windows. Nadie lo ha abierto ahí.
- La rama incluye la corrección de Codex (PR 6), que se une primero.

**Decisiones**, todas en el [ADR 0014](adr/0014-contexto-y-rescate.md):
- [Claude] Retomar una copia abre su propio hilo; el chat principal no cambia de carpeta.
- [Claude] «Permitir siempre» recuerda un comando exacto, nunca un patrón, y nada de la lista fija.
- [Claude] Sin freno es de todo el proyecto y pide confirmación; Antigravity no lo ofrece.
- [Claude] Un archivo es de la IA en cuyo turno apareció, según Git, no según lo que ella diga.
- [Claude] RNF-09 queda con umbral: 250 ms para cargar 200 eventos o recibir uno, 100 ms por cuadro al escribir o desplazarse.

**Comprobado:**
- Pruebas de Rust y de pantalla, y los controles de GitHub.
- Ventana de Linux con IAs simuladas: retomar una copia, frenos, «Permitir siempre», Sin freno, «Liberar espacio», colores, enlaces, entorno y archivos creados, y la medición con 10,024 eventos.
- Codex 0.180 real, sin cuenta ni mensajes: con una carpeta adjunta lee lo adjunto y no lo demás.

**Imprevistos:**
- La revisión para Windows encontró que faltaba el icono `.ico`: ahí la app no habría compilado. Dejó la lección L-0014.
- Cada evento de un turno largo volvía a leer todas sus respuestas como Markdown. Corregido.

**Pendientes:**
- [ ] Probar el 1C con las tres IAs reales, Sin freno incluido. Pide permiso porque gasta cuota.
- [ ] En la ventana: elegir archivos y carpetas con el diálogo del sistema.
- [ ] Windows 11: compilar, pruebas, freno con PowerShell y `cmd`, y abrir la ventana.
- [ ] MiguelRumbo decide si acepta los límites nuevos de [permisos](modulos/permisos.md) y de los adjuntos.

## 2026-12-24: Prueba real de Codex al escribir

**Contexto:** MiguelRumbo aprobó hasta 5 mensajes para comprobar el PR 6 antes de unirlo, con su Codex ya en 0.180. Se usaron los 5: 1 de Claude y 4 de Codex, en un proyecto desechable y con la rama del 1C, que incluye el PR 6.

**Comprobado, en la ventana real de Linux:**
- Claude escribió los capítulos 02 y 03 de seis y la app se terminó de golpe a la mitad. Al continuar, con el límite de Claude anotado a mano, Codex conservó esos dos y escribió del 04 al 07.
- En una conversación retomada, Codex sigue el aviso: usa `apply_patch` aunque se le pida un comando de terminal. Si la persona le prohíbe esa herramienta, dice que no lo hizo.
- Todas las pruebas de Rust y de pantalla, en esta PC.

**Imprevistos:**
- Los capítulos 02 y 03 no salen en «Archivos que hicieron las IAs». Lo creado se anota al terminar el turno, y ese turno murió con la app.

**Pendientes:**
- [x] Anotar lo creado también cuando la app muere de golpe a la mitad; con un cierre normal sí se anota, según el código. Hecho el mismo día.
- [ ] El empujón a mitad del turno no se vio con la IA real: Codex nunca chocó con el encierro. Queda comprobado solo con un modelo falso.

## 2026-12-24: Planes de las etapas 2 a 6 y guía de la nube

**Contexto:** MiguelRumbo aprobó unir el PR 6 y pidió dejar documentado todo lo planeado, para que el desarrollo siga en la nube cuando se acabe su límite en esta PC.

**Hecho:**
- PR 6 unido a `main`.
- Planes de la [etapa 2](planes/2026-12-24-etapa-2-hilos.md), con detalle para construir; [3](planes/2026-12-24-etapa-3-git-y-github.md), [4](planes/2026-12-24-etapa-4-capacidades.md) y [5](planes/2026-12-24-etapa-5-pipelines.md), por cortes y piezas; y [6](planes/2026-12-24-etapa-6-alcance.md), solo alcance.
- [Guía para seguir en la nube](guias/seguir-en-la-nube.md), con el texto para empezar.
- C9: lo que creó una IA se anota aunque la app muera a mitad del turno (RF-64).

**Decisiones:**
- [MiguelRumbo] Seguir en la nube después de agotar el límite local.
- [Claude→MiguelRumbo] Las decisiones que faltaban en las etapas 2 a 5 van como propuesta dentro de cada plan. Las que más conviene mirar: borrar un hilo lo mueve a una papelera, las copias viven en `~/Malacate`, y Malacate no guarda claves de conectores.
- [Claude] La nube construye la etapa 2 sin parar. La 3 en adelante espera un sí, porque el diseño aprobado pide usar antes la anterior.

**Comprobado:** las 317 pruebas de Rust y las 85 de pantalla en esta PC. Los planes cubren todos los requisitos de las etapas 2 a 6.

**Pendientes:**
- [ ] MiguelRumbo elige cómo arranca la nube: una sesión de nube comparte el límite del plan con esta PC.
- [ ] Todo lo anotado en «Necesito de MiguelRumbo» de la guía.

## 2026-12-24: Corte 2A, hilos propios

**Contexto:** MiguelRumbo pidió seguir con el desarrollo. El corte 2A permite abrir varios trabajos a la vez en un proyecto, cada uno en su propia copia del código.

**Hecho:**
- Abrir un hilo con nombre y objetivo, en su carpeta de `~/Malacate` y en su rama. Avisa cuántos archivos sin guardar no viajan.
- Terminarlo deja su resumen, sus archivos y su rama en el chat del proyecto. La siguiente IA de ese chat se entera.
- Archivar, borrar a una papelera, restaurar y borrar para siempre, que pregunta con el nombre y el número de archivos.
- Trabajan tres hilos a la vez, o los que se elijan en Ajustes. Los demás esperan su turno y empiezan solos.
- «Te necesita»: una lista con lo que espera a la persona en todos los proyectos.

**Decisiones:**
- [Claude→MiguelRumbo] El chat principal nunca espera turno ni ocupa uno: ahí está la persona.
- [Claude→MiguelRumbo] El objetivo es el primer mensaje del hilo, no un dato aparte. El resumen es la última respuesta de la IA: pedir otro gastaría cuota.
- [Claude] La lista de lo que espera no lleva todavía entregas sin ver. Hoy solo entrega la persona; hará falta con los ayudantes.

**Imprevistos:**
- Borrar un hilo podía mover su carpeta justo cuando empezaba un turno. Lo delató una prueba que fallaba a veces. Corregido; dejó la lección L-0015.

**Comprobado:** 347 pruebas de Rust y 92 de pantalla. En la ventana real de Linux, con IAs simuladas y Git de verdad: seis hilos, la fila de espera, la entrega, un cierre a la fuerza a la mitad y la papelera completa.

**Pendientes:**
- [ ] Probar el 1C y el 2A con IAs reales. Gasta cuota: pide permiso. El PR 7 se unió a `main` desde la cuenta de MiguelRumbo antes de esa prueba.
- [ ] MiguelRumbo confirma si `~/Malacate` le parece bien para las copias.
- [ ] Windows 11 y macOS, igual que el 1C.

## 2026-12-24: Corte 2B, reparto y ayudantes

**Contexto:** MiguelRumbo pidió planear, repartir entre agentes y seguir hasta agotar el límite de 5 horas. Él mismo arrancará la sesión de la nube con Claude Duet.

**Hecho:**
- Una IA puede pedir hasta tres ayudantes de otras IAs, consultar en qué van y recoger su respuesta.
- El chat del proyecto puede proponer hilos. La persona ajusta cada parte y decide cuáles se abren.
- Equipo › Reparto: reglas de quién hace qué, que se editan, ordenan y apagan, con «Probar con un ejemplo». Equipo › Agentes: cada ayudante con su IA y su motivo, Detener y Cambiar de IA.
- Los contratos y el [ADR 0016](adr/0016-servidor-de-ayudantes.md) se escribieron primero. Después, cuatro agentes Sonnet construyeron a la vez reparto, servidor, hilos y pantallas, cada uno en sus archivos.

**Decisiones:**
- [MiguelRumbo] La nube la arranca él con Claude Duet; aquí no se programa nada.
- [Claude→MiguelRumbo] La llave de los ayudantes va en un archivo privado y no en una variable de entorno: dos de las CLIs la mostrarían en la lista de programas.
- [Claude→MiguelRumbo] Antigravity pregunta cada vez que usa la herramienta de ayudantes. No hay forma segura de distinguir el servidor de Malacate de otro con el mismo nombre.
- [Claude→MiguelRumbo] De fábrica, los ayudantes vienen encendidos. Se apagan en Ajustes › Hilos.
- [Claude] Las reglas de fábrica quedaron en siete: cuatro eligen IA y tres son consejos. Las demás de la investigación son límites que ya aplica la app o no tienen todavía cómo medirse.

**Imprevistos:**
- Un hilo que esperaba cuota le preguntaba sus modelos cada segundo a una CLI que no contestaba. Corregido: espera cinco minutos.

**Comprobado:** todas las pruebas de Rust y las 107 de pantalla. Una prueba recorre servidor, puente, llave, reglas y Git de verdad con IAs simuladas. El encierro de Antigravity se probó con `bwrap` real. Las pantallas se vieron en el navegador, en claro, oscuro y angosto; en la ventana de Linux, no.

**Auditoría de seguridad** (otro agente, solo lectura): cinco hallazgos, todos corregidos con su prueba.
- Alta: una IA podía pedir ayudantes uno tras otro sin fin. Ahora son nueve por turno.
- Media: la llave quedaba en disco todo el turno y otra IA podía usarla. Ahora se borra con el primer mensaje.
- Media: el encargo viajaba a otra empresa sin tapar secretos.
- Baja: el encargo parecía escrito por la persona. Ahora dice que lo escribió una IA.
- Baja: una propuesta podía esconder texto con caracteres invisibles.

**Imprevisto:** una prueba falló una vez de cada muchas y destapó una carrera real: a veces cabía un cuarto ayudante. Es la misma causa de L-0015, en otra función. Corregida.

**Pendientes:**
- [ ] Con 16 copias de las pruebas a la vez fallan a veces `rf_16`, `rf_18` y `rf_28`, por tiempos de la prueba. Con una sola, no.
- [ ] Probar con las tres IAs reales que llaman bien a `delegar`. Previsto: 12 mensajes; pide permiso.
- [ ] Otra IA debe revisar las reglas de fábrica donde gana Claude.
- [ ] Al empaquetar como AppImage, comprobar que Antigravity encerrada puede abrir el puente.

## 2026-12-24: Corte 2C, consumo y aprendizaje

**Contexto:** misma petición que el 2B. Con esto la etapa 2 queda construida.

**Hecho:**
- Consumo: tokens, tiempo y equivalente por API, por IA, modelo, esfuerzo, tarea, hilo y horario. Se exporta, se pausa y se borra.
- Aprendizaje: la app cuenta cómo acaba cada turno, sin leer texto. Hace solo lo que no arriesga calidad (documentar con quien tiene cuota, dejar puesto lo que siempre eliges) y pregunta antes de cambiar quién programa.
- Los contratos y los ADR [0017](adr/0017-informes-de-consumo.md) y [0018](adr/0018-aprendizaje-por-hechos.md) se escribieron primero. Cuatro agentes Sonnet construyeron cada uno en sus archivos.

**Decisiones:**
- [Claude→MiguelRumbo] Un tipo de token que una IA no informa dice «No disponible» también dentro de una suma con otros datos.
- [Claude→MiguelRumbo] Sin tarea dicha, solo se deduce «documentar» en modo Preguntar. En Auto una IA puede cambiar código sin que quede anotado, y la app aprendería algo falso.
- [Claude→MiguelRumbo] Lo que la app deja puesto en un hilo nuevo cuenta como elección de la persona mientras no lo cambie.
- [Claude] La pantalla no trae «Ver los 3» del diseño: el contrato guarda cuántas veces pasó, no la lista.

**Imprevistos:**
- La prueba que prohíbe que un módulo dependa de otro detuvo una dependencia de `aprendizaje` hacia `reparto`. La comprobación conjunta pasó a la app.
- El fin de un turno se avisa antes de aprender de él. La pantalla habría releído demasiado pronto: hay un aviso nuevo, `Aprendido`.
- Varias pruebas de `hilos` fallaban a veces con la computadora cargada. Casi todas pedían algo un instante antes de tiempo; corregidas.

**Comprobado:** todas las pruebas de Rust y las 142 de pantalla. Las pantallas se vieron en el navegador, en claro, oscuro y angosto, con datos inventados; en la ventana de Linux, no.

**Auditoría de seguridad** (otro agente, solo lectura): nada grave. Tres hallazgos medios y seis menores.
- Media: tres reintentos de un mismo mensaje bastaban para que la app creyera que siempre eliges esa IA. Ahora solo cuenta cambiar algo.
- Media: apagar y encender una regla aprendida la dejaba sin forma de deshacerla. Ahora pasa a ser de la persona.
- Media: al escribir una regla podía devolver una IA recién quitada o el modo Auto. Ahora solo toca el reparto (`proyectos` 0.4.0).
- Baja, medida: con 20 000 turnos guardados, aprender de uno nuevo toma 6 ms y no hizo falta cambiar nada.
- Menores corregidos: fórmulas en el CSV con Excel en español, exportar sobre un enlace, una regla huérfana tras un cierre, un fallo de aprendizaje que alcanzaba al turno y un mismo corte contado varias veces.

**Pendientes:**
- [ ] Las pruebas de `hilos` dependen de tiempos: con 24 copias a la vez fallaron 23 de 300 corridas, y con una sola ninguna. `rf_28_no_reintenta_sin_fin` se paró 2 veces de 96 y no se repitió en 300; no se encontró causa en la app.
- [ ] Comprobar con las IAs reales qué nombre de modelo informan: el precio exige que coincida exacto.
- [ ] Recorrido en la ventana real y con datos de 60 días.

## 2026-12-24: La etapa 2 entra a `main`

**Decisiones:**
- [MiguelRumbo] Unir los PR 8, 9 y 10, antes de la prueba con IAs reales.

**Comprobado:** `main` quedó idéntico, archivo por archivo, a la rama del 2C que ya había pasado todos los controles.

## 2026-12-24: Etapas 3 en adelante, corte 3A (cambios, panel y mapa)

**Contexto:** [MiguelRumbo] pidió seguir con las etapas 3, 4 y las que alcancen en una rama nueva, solo con simulación, dejando pendiente lo que necesite su sí. También quiere, de otra app que vio: estados en la lista de hilos, panel derecho con pestañas y comparar IAs. El teléfono, al final de todo el desarrollo.

**Hecho:**
- Cada hilo dice cómo va con marca y palabras; lo que urge va primero. «Te necesita» y «En marcha» juntan todos los proyectos.
- Panel derecho: Detalles, Cambios, Archivos y Terminal. Se ve qué cambió en el último turno o en todo el hilo, y un comentario en una línea llega a la IA.
- Mapa de los trabajos frente a lo publicado, encima de la lista.
- Este equipo, fondo tejido, turno plegado, aviso de hilo listo y riel en miniatura.
- [ADR 0019](adr/0019-revisar-lo-que-hizo-cada-hilo.md). El diseño de las láminas 29 a 35 está en `diseno/`.

**Decisiones:**
- [MiguelRumbo] Instalar en la nube solo las librerías que Malacate ya usa. Ninguna dependencia nueva.
- [Claude→MiguelRumbo] La pestaña Terminal enseña lo que ejecutaron las IAs. Una consola donde escribir pide una dependencia: espera su sí.
- [Claude→MiguelRumbo] El mapa y la lista van en la misma pantalla, para no repetir lo mismo en dos.
- [Claude→MiguelRumbo] La pantalla 07 del diseño es el panel ampliado, no otra pantalla.

**Imprevistos:**
- Las pruebas pasaban, pero la ventana real no marcaba «sin ver»: el motor guardaba el dato y no lo avisaba. Ahora lo avisa y hay prueba.
- En la nube, `leer_no_ejecuta_nada_del_repositorio` falla en su propio control, porque el `git` de esa máquina ya viene protegido. Con el `git` normal pasó, el 2026-12-24.

**Comprobado:** pruebas de Rust y de pantalla; recorrido en la ventana de Linux con IAs simuladas, en claro y oscuro: abrir dos hilos, cambios, comentario, permiso, relevo, aviso y mapa.
**Sin comprobar:** IAs reales, Windows, macOS y lector de pantalla. Nadie ha abierto `diseno/malacate-propuesta.fig` en OpenPencil.

## 2026-12-24: Corte 3B, GitHub

**Hecho:**
- Pantalla GitHub: cada pull request empieza por si se puede unir o qué falta. Se comenta, se pide revisión y se une.
- Publicar el trabajo de un hilo: antes se ve a dónde va, quién lo verá, qué commits y archivos salen, y cuáles parecen llevar una contraseña.
- «Pasarlo a un hilo» deja lo que pidieron en la caja del hilo de esa rama, o en el formulario de uno nuevo. No se envía solo.
- [ADR 0020](adr/0020-github-con-el-programa-oficial.md). GitHub se apaga en Ajustes.

**Decisiones:**
- [Claude→MiguelRumbo] El pull request se abre como borrador si no se cambia: así no avisa a nadie todavía.
- [Claude→MiguelRumbo] Desde Malacate no se publica directo en la rama principal.
- [Claude→MiguelRumbo] En modo simulado GitHub también es inventado. Los archivos que se ven sí son los de la copia.

**Comprobado:** 15 pruebas del módulo con un `gh` de mentira, las de `git` con repositorios reales en este equipo y 169 de pantalla. En la ventana de Linux, simulada: revisar, guardar, publicar y la confirmación de unir.
**Sin comprobar:** GitHub de verdad. Hace falta un repositorio de prueba.

## 2026-12-24: Corte 3D, vista previa

**Hecho:**
- Pestaña Navegador: encuentra la página que ya corre en el equipo, la abre en su propia ventana y deja señalar algo con el ratón. La nota llega al hilo con las demás.
- [ADR 0021](adr/0021-vista-previa-en-ventana-aparte.md), escrito después de probarlo con una página hostil.

**Decisiones:**
- [Claude→MiguelRumbo] Ventana aparte y no dentro del panel, como estaba en el diseño: incrustarla no es estable en Linux.
- [Claude→MiguelRumbo] Solo páginas de `localhost`. Abrir archivos sueltos del proyecto queda fuera.

**Comprobado:** en la ventana de Linux, con ratón de verdad: señalar un botón no lo pulsa, la nota se guarda, y la página no pudo llamar a la app, irse a otro sitio ni abrir ventanas.
**Sin comprobar:** Windows, macOS y un proyecto suyo.

## 2026-12-24: Corte 3E, consumo anterior

**Hecho:** en Consumo, con un proyecto elegido, «Lo de antes de Malacate» enseña qué dejaron Claude y Codex en este equipo y lo suma si la persona quiere. [ADR 0022](adr/0022-consumo-anterior.md).

**Decisiones:**
- [Claude→MiguelRumbo] Se suma solo lo anterior al primer mensaje del proyecto en Malacate. Así no se cuenta doble.
- [Claude→MiguelRumbo] Lo anterior no entra al aprendizaje.

**Comprobado:** siete pruebas con registros inventados, una con un secreto dentro que no aparece en la base, los errores ni el archivo exportado; y la ventana de Linux en modo simulado.
**Sin comprobar:** registros de verdad. Contienen conversaciones: espera su sí.

## 2026-12-24: Corte 3C, varios repositorios

**Hecho:** en Trabajo se suman repositorios al proyecto; cada hilo nuevo elige el suyo, y el mapa y GitHub se ven por repositorio. [ADR 0023](adr/0023-varios-repositorios.md). Con esto la etapa 3 tiene sus cinco cortes.

**Decisiones:**
- [Claude→MiguelRumbo] Un hilo trabaja en un solo repositorio. Para dos, se abren dos hilos.

**Comprobado:** con dos repositorios de verdad en pruebas (abrir, cambiar, borrar, restaurar y vaciar) y en la ventana de Linux simulada, abriendo un hilo en el segundo.
**Sin comprobar:** el diálogo para elegir la carpeta, que se abre fuera de la ventana.

## 2026-12-24: Corte 5B, comparar IAs

**Hecho:** al abrir un hilo, «Lo hacen dos IAs y elijo sin saber cuál es cuál». Módulo `comparaciones` y [ADR 0024](adr/0024-comparar-a-ciegas.md). Se adelantó a la etapa 4 porque es una de las cuatro ideas que pidió MiguelRumbo.

**Decisiones:**
- [Claude→MiguelRumbo] Quién es quién se esconde en el motor: la pantalla no lo recibe hasta elegir.
- [Claude→MiguelRumbo] Si una no termina se puede elegir igual, pero no se recuerda.
- [Claude→MiguelRumbo] Lo elegido a ciegas se enseña en Aprendizaje como un gusto; no cambia el reparto.

**Comprobado:** pruebas con dos repositorios y las IAs simuladas que buscan los nombres en todo lo que recibe la pantalla, incluidos los avisos; cerrar la app a medias; y la ventana de Linux de principio a fin.
**Sin comprobar:** IAs reales. Costaría dos mensajes por comparación.

## 2026-12-24: Corte 4A, memoria

**Hecho:** una IA puede proponer algo para la memoria del proyecto con `proponer_recuerdo`; la persona lo acepta, corrige o descarta. Cada decisión dice quién la propuso y cuándo se guardó, y con cinco o más se puede buscar sin acentos.

**Decisiones:**
- [Claude→MiguelRumbo] Proponer no pide permiso: no cambia nada hasta que la persona acepta.
- [Claude→MiguelRumbo] Lo descartado no se vuelve a proponer con el mismo texto.

**Comprobado:** pruebas del motor, de la herramienta y de pantalla, y la ventana de Linux simulada con el mensaje «recuerda».
**Sin comprobar:** que una IA real la use cuando conviene y no de más.

## 2026-12-24: Corte 4C, agentes

**Hecho:** en Equipo, «Agentes» enseña ocho oficios con su figura tejida. Se cambian, se apagan, se agregan otros y se les pide algo; una IA también puede pedirlos por su nombre. Módulo `agentes` y [ADR 0025](adr/0025-agentes-con-oficio.md).

**Decisiones:**
- [Claude→MiguelRumbo] El oficio no trae IA: la elige el reparto, salvo que se fije una.
- [Claude→MiguelRumbo] Sus instrucciones se guardan en Malacate y no en las carpetas de cada CLI.

**Corregido:** un hilo recién abierto podía quedarse sin el color de su IA si el aviso llegaba antes que la respuesta.
**Comprobado:** el mismo agente con Claude y con Codex de mentira recibe el mismo papel; no puede más que quien lo pide; 186 pruebas de pantalla y la ventana de Linux simulada.
**Sin comprobar:** IAs reales, y si piden al agente adecuado.

## 2026-12-24: Corte 5A, pipelines

**Hecho:** pestaña Pipelines. Se elige una forma de trabajar, se escribe el objetivo y la app lleva los pasos: una IA planea, espera el visto bueno, construye, otra revisa y se detiene antes de publicar. Se pueden editar y crear. Módulo `pipelines` y [ADR 0026](adr/0026-pipelines-lineales.md).

**Decisiones:**
- [Claude→MiguelRumbo] Si la revisión pide cambios, vuelve a construir dos veces como mucho; después pregunta.
- [Claude→MiguelRumbo] Publicar nunca es automático, en ningún modo.
- [Claude→MiguelRumbo] El comando de comprobación corre sin preguntar otra vez, porque lo escribió la persona.

**Corregido al probarlo:** la cuenta de vueltas se reiniciaba en cada construcción, así que una revisión inconforme no habría parado nunca.
**Comprobado:** el mismo pipeline da los mismos pasos dos veces; cerrar la app a mitad de una IA, de una espera, de un comando y justo después de enviar, sin repetir ni perder nada; 192 pruebas de pantalla; y la ventana de Linux de principio a fin, con la publicación simulada.
**Sin comprobar:** IAs reales, y que terminen siempre con un veredicto claro.

## 2026-12-24: Cierre de la noche

**Queda en la rama `feat/etapas-3-en-adelante`:** la etapa 3 completa, los cortes 4A y 4C y la etapa 5 completa. Para verla: [probar la rama](guias/probar-la-rama.md). No hay pull request: falta el sí de MiguelRumbo.

**Pendiente de su decisión:** está en [la guía de la nube](guias/seguir-en-la-nube.md#necesito-de-miguelrumbo). El 4B espera la decisión sobre las claves; el teléfono y la etapa 6 van al final.

## 2026-12-24: Corte 4B, conectores y skills

**Hecho:** en Equipo, «Integraciones» deja configurar un conector o una skill una sola vez y elegir qué IAs los usan. Un conector nace apagado, se aprueba viendo qué abre y pregunta en cada uso. Módulo `capacidades`, [ADR 0027](adr/0027-conectores-que-abre-malacate.md) y [guía](guias/conectores.md).

**Decisiones:**
- [MiguelRumbo] Conectores sí, sin guardar claves: solo el nombre de la variable.
- [Claude→MiguelRumbo] Los abre Malacate y no cada CLI, para que el freno y la protección de las claves sean los mismos con las tres IAs. Cambia la decisión 1 del plan.
- [Claude→MiguelRumbo] «Permitir siempre» es por herramienta y por proyecto, y se olvida si el conector cambia.
- [Claude→MiguelRumbo] Las comparaciones a ciegas no reciben conectores ni skills.

**Comprobado:** un conector de mentira de principio a fin, con el programa, el permiso y el cierre de sus procesos; claves tapadas en respuestas y errores; y la ventana de Linux simulada.
**Sin comprobar:** un conector real, las IAs reales, Windows y macOS.

## 2026-12-24: Respuestas de MiguelRumbo

- [MiguelRumbo] Sí a: conectores sin claves, leer registros viejos, librería de terminal, librería de medidores, Agenda, guardar por qué ganó una IA, ensayar reglas y la definición de «mismo resultado».
- [MiguelRumbo] El pull request, las IAs reales y el GitHub real van después de que valide en su PC.
- [MiguelRumbo] Abrir Malacate a la red de la casa, para el teléfono, queda pendiente.

## 2026-12-24: Lecciones y ensayo de reglas

**Hecho:** al elegir en una comparación se puede guardar por qué, con lo que se vio. Y una regla, propia o propuesta por una IA, se puede ensayar: la misma IA hace la tarea con ella y sin ella, y se elige a ciegas. [ADR 0028](adr/0028-lecciones-y-ensayo-de-reglas.md).

**Decisiones:**
- [MiguelRumbo] Las dos ideas, sabiendo que un ensayo cuesta dos trabajos. «El mismo resultado» en un pipeline son los mismos pasos, paradas y comprobaciones.
- [Claude→MiguelRumbo] Las lecciones viven en la memoria con las demás decisiones, no en una lista aparte.

**Comprobado:** solo una de las dos recibe la regla y no se dice cuál antes de elegir; nada se guarda solo; pantalla y ventana de Linux simuladas.
**Sin comprobar:** IAs reales, y si una regla corta cambia de verdad lo que hacen.

## 2026-12-24: Agentes con cara

**Hecho:** los animales tejidos se cambiaron por ocho formas geométricas con ojos y boca. La cara dice cómo va: libre, trabajando, te necesita, listo, en pausa o detenido. Lo guardado con las figuras de antes abre igual.

**Decisiones:**
- [MiguelRumbo] «Figuras geometricas con ojos y boca estilo caricatura», y dejó el dibujo en manos de Claude. Falta que las vea.
- [MiguelRumbo] La Agenda de la lámina 34 se construye.

## 2026-12-24: Terminal propia y medidores en los tres sistemas

**Hecho:** en el panel de cada hilo, Terminal tiene «La tuya»: una terminal de verdad en su carpeta. La CPU, la memoria y el disco ya se leen también en Windows y macOS. Módulo `terminal` y [ADR 0029](adr/0029-terminal-propia-y-medidores.md).

**Decisiones:**
- [MiguelRumbo] Una librería para la terminal y otra para los medidores.
- [Claude→MiguelRumbo] La terminal necesitó dos piezas, una que la abre y otra que la dibuja.
- [Claude→MiguelRumbo] Es solo de la persona: las IAs no la ven y nada se guarda.

**Corregido al probarlo:** al cerrarla, lo que se había dejado corriendo de fondo seguía vivo.
**Comprobado:** en la ventana de Linux: escribir, colores, letras con acento y dibujos, cambiar de pestaña y volver, cerrar y salir. El código encaja en Windows y macOS.
**Sin comprobar:** verla correr en Windows y macOS.

## 2026-12-24: Agenda

**Hecho:** «Agenda» en la barra. Se programa un trabajo por días o para una sola vez, con un agente, un pipeline o la IA que toque, y a su hora abre un hilo. Módulo `agenda` y [ADR 0030](adr/0030-agenda.md).

**Decisiones:**
- [MiguelRumbo] Construirla como la lámina 34.
- [Claude→MiguelRumbo] La semana empieza en hoy y no en lunes: lo que importa es lo que viene.
- [Claude→MiguelRumbo] De fábrica en Plan, nunca en Sin freno, y se salta una vez si la anterior no ha terminado.
- [Claude→MiguelRumbo] La lista de proyectos se recorre por su cuenta: con muchos hilos, Motores y Ajustes se iban de la vista.

**Corregido al construirla:**
- Un pipeline con dos revisiones seguidas podía dar vueltas sin fin: que la primera quedara conforme le regalaba dos vueltas más a la segunda. Ahora las comparten.
- La terminal se comía letras al abrirse ([L-0016](LECCIONES.md)).

**Comprobado:** con un reloj de mentira, los días, el cambio de horario, la app cerrada y un corte a la mitad; con hilos, permisos y pipelines simulados de principio a fin; y en la ventana de Linux, dos trabajos que empezaron solos a su hora.
**Sin comprobar:** IAs reales, y la computadora dormida.

**Corregido al revisar todo junto:** abrir Malacate justo después de cerrarla podía decir que ya estaba abierta, si en ese instante se abría otro programa. Ahora espera medio segundo antes de decirlo.

**También al revisar:** dos pruebas fallaban a veces con la máquina cargada. Una suponía cuál de dos ayudantes llega primero y la otra miraba el estado antes de que cambiara; la app hacía lo correcto.

## 2026-12-24: El diseño se junta en la rama

- [MiguelRumbo] Aprobó las figuras de los agentes y pidió juntar el diseño en esta rama.
- `diseno/malacate.fig` ahora trae las láminas 29 a 36. Se comparó con el anterior: sus 10,558 piezas siguen iguales y solo hay nuevas. La copia aparte se quitó.
- **Sin comprobar:** abrirlo en OpenPencil.

## 2026-12-24: Datos aparte en los tres sistemas

**Corregido:** la guía de la rama separaba los datos con una variable que solo sirve en Linux. Ahora `MALACATE_DATOS` elige la carpeta en los tres sistemas, y si la ruta no está completa Malacate no abre ([L-0017](LECCIONES.md)). La guía trae los comandos de PowerShell.

**Comprobado:** en la ventana de Linux, que solo se escribe la base en la carpeta pedida; y la revisión de tipos de todo el código para Windows.
**Sin comprobar:** abrirla en Windows.

## 2026-12-24: Calificación y orden de lo que sigue

- [MiguelRumbo] Pidió un navegador que la IA controle, notas sobre los elementos, un banco de credenciales propio con máxima seguridad, calificar cada función, tronar la app y mejorar el rendimiento.
- [Claude→MiguelRumbo] Orden: navegador, notas, banco, pruebas para tronarla, rendimiento y base lista para sincronizar.

**Hecho:** [calificación](calificacion.md) de cada función, solo leyendo; no se cambió código.
**Espera su sí:** `argon2` y `chacha20poly1305`, para cifrar el banco.

## 2026-12-24: Una IA usa el navegador (6A)

- [MiguelRumbo] «Sí, agrégalas»: `argon2` y `chacha20poly1305`, para el banco de credenciales. Aún no se agregan.
- [MiguelRumbo] «Sí, agrégalas»: seis mejoras de las CLI, después del navegador y el banco: preguntas con botones, texto en vivo, imágenes, formato fijo, bifurcar y sus propios revisores.
- [Claude→MiguelRumbo] En internet se pregunta también en Sin freno → [ADR 0031](adr/0031-una-ia-usa-el-navegador.md).

**Hecho:** cada hilo puede abrir, leer, pulsar y escribir en su propia ventana, y la persona toma el control desde la conversación.

**Comprobado:** en la ventana de Linux, con IAs simuladas y páginas reales de este equipo: formularios, listas, marcos y avisos; y una página hostil que intentó llamar a la app, irse a otro sitio, abrir ventanas y cambiar un botón.
**Sin comprobar:** un sitio de internet cargado de verdad (la nube no tiene salida desde la ventana), Windows, macOS e IAs reales.

**Después:** en la vista previa, una nota se puede pedir en el momento y la página se recarga sola al terminar la IA. Falta mandar la imagen del elemento.

## 2026-12-24: Lo que ya ofrecen las CLI

- [Claude→MiguelRumbo] Una pregunta de la IA es una solicitud más y se hace en todos los modos → [ADR 0033](adr/0033-lo-que-ya-ofrecen-las-cli.md).

**Hecho:** preguntas con botones, texto en vivo e imágenes en el mensaje, con las tres IAs; la revisión de un pipeline con respuesta de formato fijo; seguir una conversación por otro camino desde cualquier turno; y pedir la revisión de Claude o de Codex desde «Cambios».
**Comprobado:** en la ventana de Linux, con una IA simulada, contestar preguntas y mandar una imagen elegida; los mensajes de cada CLI, con muestras de su documentación.
**Sin comprobar:** pegar una imagen desde el portapapeles, y con las IAs reales.

## 2026-12-24: Pruebas para tronarla

**Hecho:** clics y datos al azar, ataques desde la pantalla, mensajes rotos de las CLI, base dañada, disco lleno y revisión de 19 vistas. [Qué se intentó y qué se corrigió](investigacion/2026-12-24-pruebas-para-tronarla.md).
**Sin comprobar:** Windows, macOS y un lector de pantalla.

## 2026-12-24: Rendimiento y respaldos

- [Claude→MiguelRumbo] Primero respaldos y decidir qué viajaría; los identificadores únicos y el rastro de lo borrado esperan a que se elija la nube → [ADR 0034](adr/0034-respaldos-y-que-viajaria.md).

**Hecho:** el mapa de «Trabajo» pasó de 5.9 a 1.4 segundos con 93 hilos ([medidas](investigacion/2026-12-24-rendimiento.md)); un respaldo al día y otro antes de actualizar, volver a uno desde Ajustes o cuando la base no abre, y cada tabla con su decisión de si viajaría.
**Corregido en las pruebas:** tres esperaban la señal equivocada y fallaban con la máquina muy cargada.
**Comprobado:** en la ventana de Linux, volver a un respaldo y abrir con la base dañada.
**Sin comprobar:** Windows y macOS, y volver a un respaldo con datos reales.

## 2026-12-24: Banco de contraseñas

- [MiguelRumbo] «sigue con todo lo pendiente»: construir el banco, con las dos librerías que ya había aprobado.
- [Claude→MiguelRumbo] Todo cifrado en un solo bloque, y la clave se tapa si la página la repite → [ADR 0032](adr/0032-banco-de-credenciales.md).

**Hecho:** módulo `credenciales`, la parte «Contraseñas» de Ajustes y la herramienta `navegador_entrar`.
**Comprobado:** en la ventana de Linux, con páginas y claves de mentira: entrar en uno y en dos pasos, una página que repite la clave en el texto y en la dirección, un «mostrar contraseña», un formulario que la manda a otro sitio, un registro, y un formulario que la pondría en la dirección. Después se buscó la clave en la base, los registros y los datos: no está.
**Sin comprobar:** un sitio de internet, Windows, macOS e IAs reales. Nadie más ha revisado el cifrado.

## 2026-12-24: La nota lleva su imagen

- [Claude→MiguelRumbo] Solo en Linux, sin librerías nuevas ni código inseguro → [ADR 0021](adr/0021-vista-previa-en-ventana-aparte.md), punto 7.

**Hecho:** al señalar algo, la nota enseña cómo se ve y la manda a la IA; se puede quitar antes.
**Comprobado:** en la ventana de Linux, señalar un botón, ver su foto, guardar la nota y mandarla: la IA simulada recibió la imagen.
**Sin comprobar:** una pantalla con la escala al doble y que una IA real la aproveche.

## 2026-12-24: Aprendizaje medido y conectores de internet

- [Claude→MiguelRumbo] Los conectores de internet van por el `curl` del equipo, sin librería nueva → [ADR 0027](adr/0027-conectores-que-abre-malacate.md), punto 11.

**Hecho:** agregar un conector con solo su dirección; y se [midieron los umbrales del aprendizaje](investigacion/2026-12-24-umbrales-del-aprendizaje.md) con personas inventadas.
**Corregido al medir:** quien usaba Codex solo cuando a Claude se le acababa la cuota terminaba con Codex puesto; y una racha por casualidad quedaba puesta para siempre.
**Comprobado:** en la ventana de Linux, agregar, aprobar y encender un conector de mentira por HTTP; en las pruebas, que la clave llega, que no aparece en los errores y que no sigue a otra dirección.
**Sin comprobar:** un conector real de internet, Windows y macOS.

## 2026-12-24: Seguir un pull request y mandar a la nube

- [MiguelRumbo] «sigue con todo lo pendiente», con el teléfono al final.
- [Claude→MiguelRumbo] La nube viene apagada, cada proyecto dice quién lo recibe y solo va lo que ya está en GitHub → [ADR 0035](adr/0035-mandar-a-la-nube-de-una-ia.md).

**Hecho:** un pull request se pasa a un hilo con lo que ya trae; un hilo publicado manda un encargo a la nube de Claude o Codex desde su terminal; y [qué deja hacer cada una](investigacion/2026-12-24-sesiones-de-nube.md).
**Corregido:** la terminal de un hilo salía angosta, sin usar el ancho del panel.
**Comprobado:** en la ventana de Linux, con una nube simulada: encenderla, permitir, mandar un encargo con símbolos de consola y ver su enlace.
**Sin comprobar:** una sesión real, Windows y macOS. Escritorio queda pendiente: falta un ejemplo real de para qué se quiere.

## 2026-12-24: Pegar una captura no funcionaba en Linux

**Qué pasaba:** al pegar una imagen copiada, la ventana de Linux avisa pero no la entrega, y no aparecía nada. Las pruebas de la pantalla la inventaban completa, así que pasaban.
**Hecho:** si la ventana avisa sin entregar nada, la app se la pide al sistema. Solo cuando la persona pega, y solo si es una imagen.
**Comprobado:** en la ventana de Linux, copiar una captura, pegarla, verla y mandarla.
**Sin comprobar:** Windows, macOS y Wayland.

## 2026-12-24: Prueba real con Trip-Rank

- [MiguelRumbo] Probar la app con sus tres IAs, como si fuera él: revisar y rediseñar Trip-Rank.
- [MiguelRumbo] «Sí, acéptalos»: Claude contesta los permisos por él, leyendo cada uno y rechazando lo que borre, descargue o publique.

**Hecho:** la app coordinó a las tres IAs con hilos, ayudantes, un pipeline, la Agenda, una comparación a ciegas y un relevo a mano. [Qué falló y qué funcionó](investigacion/2026-12-24-prueba-real-con-trip-rank.md).
**Lo más importante por corregir:** pide permiso para casi todo, es fácil escribirle al hilo equivocado y el trabajo de un hilo no llega solo al proyecto.
**Comprobado:** en la ventana de Linux, con IAs reales. Las imágenes finales se miraron una por una.
**Sin comprobar:** el cambio por falta de cuota, publicar en GitHub, el navegador, Windows y macOS.

## 2026-12-24: Correcciones de la prueba real y primera versión para instalar

- [MiguelRumbo] Corregir las cinco fallas importantes y lo que vio en la pantalla; unir la rama cuando todo esté en verde; publicar para Windows y Linux desde GitHub.
- [MiguelRumbo] En Trip-Rank: la ruta empieza oculta al compartir y el retraso se ve solo al terminar.
- [Claude→MiguelRumbo] Un programa se permite por hilo y hasta cerrar la app; juntar es todo o nada y sin red; las librerías las instala la persona → [ADR 0036](adr/0036-permitir-un-programa-y-juntar-un-hilo.md).
- [Claude→MiguelRumbo] Una etiqueta publica; el instalador de Windows sale sin firmar → [ADR 0037](adr/0037-instaladores-y-publicacion.md).

**Hecho:** lo del [plan](planes/2026-12-24-correcciones-y-primera-version.md), tareas 1 a 6, y el flujo que hace los instaladores.
**Corregido al revisar:** permitir `python3.12` dejaba correr código escrito en el mismo comando, porque solo se reconocía `python3`.
**OpenPencil:** su permiso vale solo para la carpeta exacta que se le da, no para las de adentro → [guía](guias/conectores.md).
**Hecho con la app:** Antigravity hizo los dos cambios de Trip-Rank en un hilo, y «Juntar y terminar» llevó sus 12 archivos al proyecto. De ahí se pasaron al repositorio verdadero, en un pull request.
**Al compilar en Windows:** tres pares de archivos solo se distinguían por la mayúscula y ahí se confundían. Se renombraron y una prueba lo vigila.
**Comprobado:** las pruebas de Rust y de la pantalla; en la ventana de Linux con los datos de la prueba, el visto bueno en «Te necesita», la rama de cada hilo, el ajuste de línea, Cambios por archivo, que se ofrece permitir un programa, y juntar; y que el `.deb` se arma.
**Sin comprobar:** usarla en Windows, instalar el `.deb`, e instalar librerías desde el botón.

## 2026-12-24: La versión 0.1.0 no se publicó

- [MiguelRumbo] «arregla el error del CI que salio en main».
- [Claude→MiguelRumbo] Reunir los instaladores y sus huellas en un trabajo aparte, que también corre en el pull request → [ADR 0037](adr/0037-instaladores-y-publicacion.md), punto 4.

**Qué pasaba:** los instaladores de Linux y Windows se hicieron bien, pero llegaban dentro de carpetas y el paso de las huellas falló. No se creó ninguna versión.
**Hecho:** cada instalador se guarda sin carpeta, y lo que se publica se arma y se revisa antes de publicar.
**Sin comprobar:** crear la versión en GitHub, que solo ocurre con una etiqueta. La etiqueta `v0.1.0` apunta al flujo viejo: hay que volver a ponerla después de unir esto.

## 2026-12-25: Primera prueba en Windows, con Banco Simulado

- [MiguelRumbo] Crear un proyecto de prueba, construirlo desde Malacate y guardar todos los fallos.
- [Claude→MiguelRumbo] Empezar por la ruta `\\?\C:\…`, que rompe Git y los permisos, y seguir con el encierro de Codex.

**Hecho:** el banco, construido con Claude desde la app instalada, y el [reporte](investigacion/2026-12-25-prueba-windows-banco-simulado.md) con 22 fallos, seis importantes. Ninguno está corregido.
**Qué se supo:** en Windows sirve el chat con Claude. No sirven Git, los hilos y lo que depende de ellos, la terminal ni Codex.
**Sin comprobar:** todo lo que necesita hilos, Antigravity y GitHub. Lista completa en el reporte.

## 2026-12-25: Git y los permisos ya entienden las rutas de Windows

- [MiguelRumbo] Arreglar la ruta antes que lo demás.
- [Claude→MiguelRumbo] Una función propia, `nucleo::ruta_real`, en lugar de agregar una dependencia, y `clippy.toml` para que nadie use `canonicalize` suelto.
- [Claude→MiguelRumbo] Como ahora lo propio pasa sin preguntar, en Windows se pregunta siempre por los otros nombres de una llave, como `.env.` o `ENV~1` → [seguridad](seguridad.md).

**Hecho:** toda ruta se resuelve en un solo lugar, y los proyectos que guardó la 0.1.0 se corrigen al abrir la app. Regla nueva: L-0020.
**Comprobado en Windows:** con Banco Simulado, Git da la rama, los commits y los cambios; en Auto, escribir dentro pasa y fuera pregunta. La app abrió una copia de los datos reales y corrigió el proyecto. En `hilos`, de 143 pruebas fallaban 137; ahora fallan 3, y dos de ellas pasan solas.
**Siguen fallando en Windows, por la prueba y no por la app:** las que crean enlaces sin permiso del sistema, usan comandos de Linux o esperan sus finales de línea.
**Sin comprobar:** abrir un hilo en la ventana con una IA real, porque el equipo estaba bloqueado; y las pruebas en Linux, que corren en el pull request.
**Pendiente:** al mandar un hilo a la papelera, Windows reemplaza un archivo que estorbe ahí en vez de avisar. Lo encontró `rf_36_si_no_se_puede_mover…`; la causa no está confirmada.

## 2026-12-25: Un hilo de principio a fin en Windows

- [MiguelRumbo] Probar un hilo en la ventana, documentar qué pasa si la app se cierra y dejar que Claude contestara los permisos.
- [Claude→MiguelRumbo] En el Banco Simulado, y solo ahí, Git firmó la prueba con un autor ficticio: el equipo no tenía nombre ni correo configurados.
- [MiguelRumbo] Poner su nombre y su correo en el Git del equipo.

**Hecho:** «Terminar y entregar» ya reconoce la copia del hilo en Windows. Git anota la carpeta como `C:/…` y la pantalla la comparaba con `C:\…`.
**Comprobado en la ventana, con Claude de verdad:** abrir el hilo, trabajar en Auto sin preguntar por lo propio, cerrar la app a media espera, continuar sin perder ni repetir nada, y juntar con el proyecto → [reporte](investigacion/2026-12-25-prueba-windows-banco-simulado.md).
**Sin comprobar:** cerrar la app mientras la IA escribe un archivo, y las pruebas en Linux.
**Pendiente:** Codex y la terminal en Windows, y que la app ayude a poner el nombre y el correo de Git.

## 2026-12-25: Malacate sabe actualizarse

- [MiguelRumbo] Que la app avise, baje la versión nueva de GitHub y se actualice, con las versiones en el repositorio privado, y construirlo con agentes en paralelo.
- [Claude→MiguelRumbo] `gh` la baja y el actualizador oficial de Tauri comprueba la firma e instala → [ADR 0038](adr/0038-malacate-se-actualiza.md).
- [Claude→MiguelRumbo] El archivo se queda en memoria hasta comprobarlo, en vez de en una carpeta temporal: nadie puede cambiarlo entre una cosa y la otra.

**Hecho:** «Actualización disponible» sobre «Consumo», las novedades, la parte «Versión» en Ajustes, la firma al publicar y la [guía](guias/publicar-una-version.md) (RF-85).
**Comprobado en Windows:** 253 pruebas de la pantalla; se rechaza un archivo cambiado, una firma ajena, la de otra versión y una versión anterior. En la ventana, con un GitHub inventado, el aviso, las novedades, un error y «Buscar ahora».
**Sin comprobar:** instalar de verdad una versión sobre otra, en Windows y en Ubuntu; la firma en GitHub; y las pruebas de `gh` simulado, que solo corren en Linux.
**Pendiente:** la llave de firma la crea MiguelRumbo. Mientras `pubkey` esté vacía, no se instala ni se publica nada. Falta el dibujo en `diseno/`.
**Se vio de paso:** `rf_83_se_vuelve_a_un_respaldo…` ya fallaba en Windows, porque la prueba deja la base abierta a propósito.

## 2026-12-25: La llave que firma las versiones

- [MiguelRumbo] Creó la llave de firma, la guardó en GitHub y unió el pull request de Windows.
- [Claude→MiguelRumbo] La versión pasa a 0.1.1 en el mismo pull request que el actualizador.

**Hecho:** la llave pública va dentro de la app. La privada no la vio ninguna IA.
**Pendiente:** poner la etiqueta `v0.1.1`, instalarla a mano y probar el botón al pasar a la 0.1.2.

## 2026-12-25: Una IA usa Blender y otras apps

- [MiguelRumbo] «Quiero entonces que incorpores la funcionalidad de NOCA adaptada al proyecto», para Blender con ratón y teclado, probar ventanas y usar otras apps; y que un diseño se pueda pedir también por el conector de Blender.
- [MiguelRumbo] Dentro de Malacate, con `x11rb`, `enigo` y `xcap`; permiso una vez por ventana y otra vez antes de borrar o enviar.
- [Claude→MiguelRumbo] Una captura por paso, comparar justo antes, y viene apagado → [ADR 0039](adr/0039-una-ia-usa-la-ventana-de-otra-app.md).
- [Claude→MiguelRumbo] El conector de Blender es el de la comunidad, con versión fija y sin estadísticas.

**Hecho:** módulo [`escritorio`](modulos/escritorio.md) (RF-72), imágenes en lo que devuelve un conector, la ficha de Blender y la [guía](guias/usar-otras-apps.md).
**Comprobado en Linux con Blender 4.0 de verdad:** con ratón y teclado, una casa con techo y color, guardada con ñ en el nombre; por el conector, un faro de 43 objetos y su imagen de vuelta. Los pasos los dio Claude al construirlo, no una IA desde Malacate. En la ventana, con IA simulada: prestar, ver, la pregunta antes de borrar, negarla y quitar el permiso.
**Comprobado en Windows,** en la máquina de GitHub: clic, arrastre, rueda, teclas y escribir con ñ, € y ✓ en una ventana de prueba.
**Sin comprobar:** IAs reales, su PC, varias pantallas, imagen ampliada, GNOME, KDE y Wayland, donde no se puede.
**Pendiente:** leer los botones por accesibilidad, para no depender de lo que diga la IA.
**Se aprendió:** [L-0021](LECCIONES.md) y [L-0022](LECCIONES.md).

## 2026-12-25: Cuánto gasta cada skill, plugin y conector

- [MiguelRumbo] Pidió en las métricas el desglose por skill, en qué proyecto y quién la usó, y también plugins y MCP.
- [Claude→MiguelRumbo] Contar las respuestas en que cada cosa intervino, sin repartir ni sumar al total, y decir «No disponible» donde la IA no lo informa → [ADR 0041](adr/0041-desglosar-el-consumo-por-lo-que-se-uso.md).
- [Claude→MiguelRumbo] Los subagentes van en su propia sección, porque también gastan y las CLI dicen quién usó qué.

**Hecho:** la vista «Skills y MCP» en Consumo (RF-88), lo que anota cada motor y su guardado. La IA simulada las usa si el mensaje dice «skill».
**Comprobado:** con mensajes inventados de las tres CLI y en la ventana, con las IAs simuladas.
**Sin comprobar:** las tres IAs reales, que gastan mensajes, y Windows.
**Pendiente:** la cuenta de lecturas de los archivos de IA, que va en otra rama y tiene su lugar en esta vista. Falta el dibujo en `diseno/`.

## 2026-12-25: Los archivos de IA de cada proyecto

- [MiguelRumbo] Detectar `CLAUDE.md`, `GEMINI.md`, `AGENTS.md` y parecidos al agregar un proyecto, avisar que interpretarlos gasta, con un sí o un no, sin modificarlos; encender o apagar cada cosa, cargar los agentes del proyecto y contar cuántas veces los lee cada IA.
- [Claude→MiguelRumbo] Lo que diga un archivo es una propuesta apagada, porque lo escribe cualquiera que toque el repositorio → [ADR 0040](adr/0040-archivos-de-ia-del-proyecto.md).

**Hecho:** el módulo `instrucciones`, su pantalla en Equipo y las cuentas (RF-86, RF-87).
**Qué se supo:** Codex, como la abre Malacate, no carga ningún archivo del proyecto. Ahora recibe lo que la persona encienda. Regla nueva: L-0025.
**Comprobado en Linux, sin gastar:** qué cargan Claude Code 2.1.358 y Codex 0.180.0, con servidores de modelo falsos; y en la ventana, con IAs simuladas, el recorrido completo: los archivos quedaron idénticos.
**Sin comprobar:** interpretar con una IA real, Antigravity de verdad y Windows.
**Pendiente:** el dibujo en `diseno/`.

## 2026-12-25: Extensiones, Docker y bases de datos

- [MiguelRumbo] Un apartado para prender y apagar módulos, administrar Docker desde Malacate, y conectarse a una base para ejecutar comandos y consultas.
- [MiguelRumbo] Sí a la librería `sqlx`. Usa DynamoDB, y para ella: «Mejor con la AWS CLI».
- [Claude→MiguelRumbo] Todo viene apagado, y una IA solo ve lo que se le presta, de uno en uno. Lo que cambia algo pregunta siempre, también en Sin freno → [ADR 0043](adr/0043-extensiones-y-docker.md).
- [Claude→MiguelRumbo] Las conexiones nacen solo para leer y el candado lo pone la base; la contraseña no se guarda → [ADR 0044](adr/0044-bases-de-datos.md).

**Hecho:** «Extensiones» en la barra, las pantallas de Docker y de Bases de datos, y las herramientas para las IAs (RF-92 a RF-94). [Guía para probarlo](guias/probar-las-extensiones.md).
**Comprobado en Linux, con servidores de prueba y datos inventados:** Docker 29, PostgreSQL 17, MySQL 8.4, MariaDB 11, SQLite y DynamoDB Local. En la ventana: ejecutar, detener y encender un contenedor; consultar y cambiar datos con el sí; y una IA simulada que pide permiso para reiniciar un contenedor.
**Se vio de paso:** `WITH … DELETE` y `EXPLAIN ANALYZE DELETE` parecen lecturas y borran; la transacción de solo lectura los detuvo.
**Sin comprobar:** Docker Desktop y los servidores en Windows, una cuenta de AWS de verdad y una IA real.
**Pendiente:** que MiguelRumbo lo pruebe en su PC, y su palabra para unirlo a `main`.

## 2026-12-25: Un bloqueo de verdad para las IAs

- [MiguelRumbo] «por texto decirle no toques o hagas esto no sirve, hay que dar un bloqueo por infraestructura real», por las claves de AWS que Claude podía leer en su PC del trabajo.
- [MiguelRumbo] Sí a la librería `mxc-sdk` de Microsoft para Windows, y «no es solo claves. En si es restringirle y dar la opción de diferentes modos de uso».
- [Claude→MiguelRumbo] Módulo `aislamiento`: cuatro modos por proyecto, para las tres IAs, los conectores y los comandos de los pipelines. Sin elegir, vale Protegido → [ADR 0042](adr/0042-aislamiento-por-el-sistema.md).
- [Claude→MiguelRumbo] La IA sabe que está encerrada, para que no invente lo que no encuentra ni gaste el turno buscándolo.

**Hecho:** el encierro en Linux y en Windows 11, el proxy que decide a dónde se sale, Ajustes › Aislamiento con «Comprobar ahora», el escudo del proyecto y el conector de AWS con claves de solo lectura (RF-90 y 91). [Guía](guias/aislamiento.md).
**Comprobado, con claves de mentira y sin gastar mensajes:** Claude y Codex reales con un modelo de mentira no pudieron leer las claves ni sacar datos. Los intentos y sus resultados están en el [módulo](modulos/aislamiento.md#lo-que-se-intentó).
**Se encontró de paso:** un programa instalado junto a la carpeta personal volvía a enseñarla completa dentro del encierro. También le pasaba al de Antigravity que ya estaba en `main`. Regla nueva: L-0024.
**Sin comprobar:** Antigravity real detrás del proxy, y el equipo de MiguelRumbo.
**Pendiente:** entender PowerShell en `permisos`, para que Auto no pregunte cada comando de Claude encerrado en Windows.

## 2026-12-25: Los pull requests 16 a 20, juntos para probarlos

- [MiguelRumbo] «Sí, júntalos»: en una sola rama de prueba, sin tocar `main`, el escritorio, el consumo por skill y MCP, los archivos de IA, las extensiones y el aislamiento.

**Hecho:** `prueba/todo-junto`, con un commit de unión por cada uno, en ese orden, y una sola [guía](guias/probar-todo-junto.md).
**Cambió al juntarlos,** y hay que llevarlo a `main` con ellos:

- El contrato de `permisos` queda en 0.13.0 y `capacidades` en 0.4.0. Las lecciones repetidas pasan a L-0023 y L-0025.
- Interpretar los archivos de IA también trabaja con el bloqueo del proyecto.
- Extensiones enseña el interruptor de prestar una ventana, y la pantalla de aislamiento dice que lo prestado queda fuera del bloqueo.
- `nucleo` tenía dos formas de buscar un programa. Queda la que en Windows prueba también `.cmd`.
- Con Claude, lo que usa de Malacate se enseña por su nombre: «Docker: registros» y no `mcp__malacate__…`. Eso ya pasaba en `main` con los conectores.
- En los checks había dos trabajos llamados `windows`.

**Comprobado en Linux, en la ventana:** abrir los datos de `main` con un permiso a medias; y con una IA de mentira encerrada, que su consola no alcanza Docker, la base, la pantalla ni `.env`, y que sí usa el contenedor, la base y la ventana que se le prestaron. Consumo cuenta las tres cosas. En Solo mirar no escribe, y lo prestado sigue.
**Comprobado en Windows,** en la máquina de GitHub: la app se arma y su ventana abre.
**Sin comprobar:** IAs reales y las PC de MiguelRumbo.
**Orden para `main`:** 16, 17, 18, 19 y 20. Los choques ya están resueltos aquí: lo más corto es un solo pull request con esta rama.

## 2026-12-25: Permisos en dos capas, propuesta

- [MiguelRumbo] Los permisos propios de cada IA, y encima una capa de Malacate que filtre antes de llegar al motor. Pidió el plan.
- [Claude→MiguelRumbo] El filtro es un hook que corre antes de cada acción, en todos los niveles; falta su aprobación → [ADR 0045](adr/0045-permisos-en-dos-capas.md).

**Hecho:** el [plan](planes/2026-12-25-permisos-en-dos-capas.md), sin código, y las [pruebas en Windows](investigacion/2026-12-25-pruebas-todo-junto-windows.md) de `prueba/todo-junto`: 13 fallas anotadas, ninguna corregida.
**Comprobado con un modelo de mentira, sin cuota:** el filtro detiene a Claude y a Codex en acceso completo. En Codex, si el filtro falla, la acción pasa → [detalle](investigacion/2026-12-25-filtro-sobre-cada-ia.md).
**Decidido por [MiguelRumbo]:** aprobado. Lo que Malacate no entiende lo decide la IA; Acceso completo se permite en Abierto, con aviso. También pidió arreglar las fallas que el plan no cubría.

## 2026-12-25: Permisos en dos capas, construido

- [MiguelRumbo] «Sí, apruebo el plan con tus dos recomendaciones y también arregla los fallos extras».
- [Claude→MiguelRumbo] Cada IA usa sus propios permisos y Malacate revisa cada acción antes de que corra. «Sin freno» se llama «Acceso completo» y conserva el filtro.
- [Claude] Encerrada por Malacate, Codex no arma además su bloqueo: en Windows no cabe. Así vuelve a trabajar en los cuatro modos.
- [Claude] La herramienta de un conector pregunta la primera vez también en Acceso completo: no se sabe si envía algo.
- [Claude] Si un proyecto trae hooks, Claude no los corre fuera de Acceso completo, y sigue leyendo su `CLAUDE.md`.

**Hecho:** RF-95 y las 13 fallas de las [pruebas en Windows](investigacion/2026-12-25-pruebas-todo-junto-windows.md#qué-se-corrigió). Blender (F7) no puede trabajar dentro del bloqueo: ahora se dice cómo sacarlo.
**Comprobado en Windows, sin gastar mensajes:** Claude y Codex de verdad con un modelo de mentira ([casos](investigacion/2026-12-25-filtro-sobre-cada-ia.md#con-malacate-completa)). De las pruebas automáticas fallan 26 en esta PC, las mismas que antes del cambio.
**Sin comprobar:** con modelos reales, en Linux, con Antigravity y mirando las pantallas en la ventana: el equipo estaba bloqueado. Por lo mismo falló la prueba que trae una ventana al frente (`rf_72_en_windows_de_verdad`), que antes pasaba; hay que repetirla.
**Pendiente:** la prueba real, unos 8 mensajes, con permiso de MiguelRumbo; y dejar en el repositorio la prueba con el modelo de mentira, que se corrió a mano.

## 2026-12-25: Dos capas, con las IAs reales

- [MiguelRumbo] Sí a gastar los 8 mensajes.

**Hecho:** la prueba real en la ventana, con 4 mensajes de Claude y 4 de ChatGPT ([resultados](investigacion/2026-12-25-filtro-sobre-cada-ia.md#con-las-ias-reales)).
**Comprobado:** trabajan sin preguntas de más, y publicar, borrar y leer una clave falsa esperan a la persona, también en Acceso completo. Un sí para leer la clave no bastó: Windows la negó. `rf_72_en_windows_de_verdad` pasa con la pantalla desbloqueada.
**Sin comprobar:** Linux, Antigravity y, con IAs reales, los demás modos y «Abierto».
**Pendiente:** dejar en el repositorio la prueba con el modelo de mentira. Decidir si en Windows la IA debe poder guardar commits en Protegido: hoy no puede.

## 2026-12-25: La IA maneja Git

- [MiguelRumbo] «Las IAs sí deben poder manejar casi todo de git, solo preguntar para los riesgosos como los force».
- [Claude] En Windows, `.git` deja de ser solo lectura. Ganchos y configuración siguen cerrados: con ellos, el siguiente `git` de la persona lanzaría un programa.
- [Claude] `commit --amend` y `rebase` ya no preguntan: Git conserva lo anterior y publicarlo exige forzar, que sí pregunta.
- [Claude] Un `git push` normal sigue preguntando, porque publica fuera del equipo. Falta que MiguelRumbo diga si lo quiere distinto.

**Hecho:** Git dentro del bloqueo de Windows ([cómo](modulos/aislamiento.md#git-dentro-del-bloqueo)) y las órdenes que preguntan ([lista](modulos/permisos.md)).
**Comprobado en Windows:** los intentos de colar un programa por Git, en el proyecto y en la copia de un hilo; ninguno tuvo efecto. En la ventana, con un modelo de mentira ([resultados](investigacion/2026-12-25-filtro-sobre-cada-ia.md#git-dentro-del-bloqueo)). Las 26 pruebas que ya fallaban en esta PC siguen igual, y `rf_72_en_windows_de_verdad` falla con la pantalla bloqueada.
**Sin comprobar:** con modelos reales, y el Auto de Claude guardando. En Linux, las órdenes nuevas.
**Imprevisto:** el compilador se cae aquí con `mxc-sdk` y `malacate` → L-0029.

**Decidido por [MiguelRumbo], después:** un `git push` normal sigue preguntando. No cambia nada en el código.

**Encontrado por GitHub al subirlo:** en Linux el bloqueo no compilaba, porque faltó cambiarle un campo que en Windows no se revisa; ya está. La prueba de detener una consulta en Postgres ahora espera hasta 10 s a que el servidor la suelte.

También: en el disco `D:` de su máquina, Git no abre dentro del bloqueo de Windows; en `C:` sí. Queda [pendiente](modulos/aislamiento.md#pendientes-y-riesgos). La prueba se mudó a la carpeta personal y ya borra lo que crea.

## 2026-12-26: README nuevo y versión 0.2.0

- [MiguelRumbo] Publicar una versión nueva y rehacer el README con el estilo de los proyectos populares de GitHub.
- [Claude→MiguelRumbo] Es la 0.2.0 y no la 0.1.1: esa nunca se publicó, y desde entonces entraron los pull requests 16 a 21. Sus notas pasan a [v0.2.0](versiones/v0.2.0.md).
- [Claude] El README enseña capturas de la pantalla real con datos inventados, no las láminas de diseño. Están en `docs/imagenes/`; salen de `npm --prefix app run dev` con `?escena=`.

**Pendiente:** instalarla sobre la 0.1.0, usarla en Ubuntu con IAs reales y probar el botón de actualizar con la versión que siga. Decidir la licencia.

## 2026-12-26: Antigravity en Windows, investigado

- [MiguelRumbo] Investigar si puede funcionar.
- [Claude→MiguelRumbo] Propone usarla con el filtro de Malacate y sin su bloqueo, solo en proyectos en Abierto. Sin decidir.

**Comprobado:** desde el bloqueo de Windows no se leen, listan ni guardan claves del Administrador de credenciales. Por eso, encerrada, no tendría sesión ([detalle](investigacion/2026-12-26-antigravity-en-windows.md)).
**Pendiente:** probar sus ganchos con el programa real y un modelo de mentira. Hay que instalarlo, con permiso.

## 2026-12-26: OpenCode y GitHub Copilot

- [MiguelRumbo] «Quiero que agregues OpenCode para usar modelos locales también y otros modelos abiertos, y GitHub Copilot a la integración lo dejes funcionando».
- [MiguelRumbo] Sí a instalar en la nube las librerías que Malacate ya usa, y Ollama con un modelo chico.
- [Claude] Se abren sus programas oficiales, por el mismo protocolo que Antigravity ([ADR 0046](adr/0046-opencode-y-copilot.md)).
- [Claude] Sin modelo elegido, nunca uno de internet que la persona no haya puesto: sería mandar su proyecto a un servicio que no escogió.
- [Claude] Los subagentes de OpenCode quedan negados fuera de Acceso completo: lo que preguntan no llega a Malacate.

**Hecho:** los dos motores, su aislamiento, la pantalla, RF-96 a RF-98, la [guía](guias/opencode-y-copilot.md) y la versión 0.3.0.
**Comprobado:** con OpenCode 1.19.6 y Copilot 1.0.129 de verdad y un modelo de mentira: los cuatro modos, un sí, un no, retomar, detenerse por cuota y el filtro. En la ventana, en Linux y con «Protegido»: OpenCode creó un archivo, pidió permiso para publicar, llegó a su límite y Copilot siguió en el mismo hilo.
**Encontrado:** OpenCode no consulta por `> archivo` → L-0030. Ollama recorta la conversación sin avisar si abre el modelo con poco espacio: ahora se revisa antes.
**Comprobado en Windows 11, en GitHub:** las dos, con bloqueo y sin él.
**Encontrado:** en Windows, el bloqueo no dejaba a OpenCode llegar a su propio servidor, ni listar la carpeta del filtro de Malacate → L-0032.
**Sin comprobar:** Copilot con una cuenta, y OpenCode con un modelo real, porque la nube no deja bajar Ollama.
**Imprevisto:** GitHub dejó de correr las pruebas del repositorio por el límite de pago de la cuenta. Las de estas dos IAs pasan a un flujo aparte, que solo corre cuando les toca. Volvieron el 28, con el repositorio público.
**Imprevisto:** en un equipo limpio, OpenCode tarda más de un minuto la primera vez → L-0031.
**Pendiente:** que MiguelRumbo lo pruebe en su PC, y publicar la 0.3.0 desde Windows. Será la primera vez que se use el botón de actualizar.

## 2026-12-28: Licencia

- [MiguelRumbo] «Que sí sea open source y gratis, pero quiero mantener los derechos en caso de que yo quiera monetizarlos y los demás no puedan monetizar mi proyecto aunque lo modifiquen».
- [MiguelRumbo] Las empresas también pueden usarla gratis en su trabajo.
- [MiguelRumbo] El repositorio pasa a ser público, y la licencia entra a `main` antes que el pull request 23.
- [Claude→MiguelRumbo] Sustainable Use License 1.0 → [ADR 0047](adr/0047-licencia.md). No se puede llamar «open source»: se anuncia como gratis y de código disponible.
- [Claude→MiguelRumbo] No unir código de otras personas hasta tener un acuerdo firmado.

**Hecho:** `LICENSE`, `CONTRIBUTING.md`, la sección del README, los campos de licencia, la lista de licencias de terceros y el programa que la escribe.
**Comprobado:** las licencias declaradas de las 495 librerías que viajan en los instaladores; el texto de la licencia es igual al oficial.
**Sin comprobar:** un instalador hecho con este cambio.
**Revisado al hacerlo público:** los 243 commits y los textos de los pull requests, con una búsqueda de claves, correos y rutas personales. Las únicas claves son inventadas, de pruebas.
**Pendiente:** publicar una versión con la licencia y los avisos de terceros; los instaladores 0.1.0 y 0.2.0 no los traen. El número 0046 del ADR es del pull request 23.

## 2026-12-28: Antigravity real en Windows, con modelo de mentira

- [MiguelRumbo] Instalar `agy` para probarla.
- [Claude] Se instaló copiando el programa a mano y no con el script de Google: Windows tiene los scripts apagados y ese ajuste no se tocó. Huella y firma comprobadas.
- [Claude→MiguelRumbo] Mantiene la propuesta: con filtro, sin bloqueo y solo en Abierto. Sin decidir.

**Comprobado:** pregunta antes de editar, ejecutar o salir del proyecto, y el filtro detiene cada acción, también las de sus ayudantes. Si el filtro falla, vuelve a sus preguntas ([detalle](investigacion/2026-12-26-antigravity-en-windows.md#qué-pasó-con-el-programa-real-2026-12-28)).
**Pendiente:** sesión con cuenta real, ADR nuevo y unos pocos mensajes con permiso.

## 2026-12-28: OpenCode y Copilot en la PC de MiguelRumbo, y el plan de Antigravity

- [MiguelRumbo] Revisar que lo nuevo funcione en Windows, descargando los programas solo para la prueba, y preparar el plan de Antigravity.
- [Claude→MiguelRumbo] [Plan de Antigravity en Windows](planes/2026-12-28-antigravity-en-windows.md): propuesto, sin aprobar.

**Comprobado:** OpenCode 1.19.6 y Copilot 1.0.129 de verdad, con un modelo de mentira, en Windows 11 x64: con bloqueo (Cerrado) y sin él. GitHub solo lo había probado en ARM. Los programas y sus carpetas ya se borraron.
**Corregido:** una prueba de Copilot suponía PowerShell 7; la 5.1 escribe en UTF-16.
**Al repetirlas aquí:** desde PowerShell y no desde Git Bash, porque con `SHELL` puesto OpenCode usa `bash`. Con `COPILOT_CACHE_HOME` fuera de `AppData`: lo que una app empaquetada, como Claude, crea ahí no lo ve un programa encerrado.
**Pruebas automáticas en esta PC:** 483 pasan y 27 fallan, ninguna de OpenCode ni de Copilot; antes fallaban 26. La de cinco mil archivos pasa sola. `rf_18_todas_agotadas_espera_y_sigue_sola` y `rf_28_no_reintenta_sin_fin` fallan siempre por plazos cortos para Windows: con más tiempo pasan. Otras vistas: saltos de línea de Git, permiso para crear enlaces y ventana al frente.
**Sin comprobar:** Copilot con una cuenta, OpenCode con un modelo real, y las dos desde la ventana de Malacate en Windows.
**Pendiente:** que las pruebas pasen completas en esta PC.

## 2026-12-28: Antigravity en Windows, construida

- [MiguelRumbo] Aprueba el plan: Acceso completo sí, con el filtro; fuera de Abierto no.
- [Claude→MiguelRumbo] Sin encerrar y solo en Abierto → [ADR 0048](adr/0048-antigravity-en-windows.md).
- [Claude] Si el proyecto trae ganchos, conectores o complementos, no se abre salvo en Acceso completo. No estaba en el plan: al medirla se vio que los corre sin preguntar.
- [Claude] El escudo ya no dice «menos Antigravity» donde no se abre: no hay nada sin bloqueo.

**Hecho:** tareas 2 a 7 del [plan](planes/2026-12-28-antigravity-en-windows.md).
**Comprobado:** con `agy` 1.6.4 real y un modelo de mentira, en los cuatro modos: el filtro ve cada comando antes que las preguntas, un no se cumple, retoma la conversación, lo de un ayudante también se revisa y un gancho ajeno no gana. El aviso y el motivo se vieron en la pantalla simulada.
**Sin comprobar:** su sesión con la carpeta de Malacate, un modelo real y la ventana de verdad. El flujo de GitHub, hasta que haya pull request.
**Pendiente:** la tarea 1, con la cuenta de MiguelRumbo, antes de unirla a `main`; y la 8, unos 4 mensajes con su permiso.
**Pruebas automáticas en esta PC:** pantalla, 292 de 292. Motor, las fallas conocidas de esta PC y cuatro más que no son de este cambio: dos de pipelines (`rf_60`) por la carga, que pasan solas, y dos de conectores (`rf_50`) solo desde Git Bash, por usar su `curl` y no el de Windows; desde PowerShell pasan.

## 2026-12-29: Antigravity en Windows encuentra la sesión de la persona

- [MiguelRumbo] Inició sesión y pide empezar las pruebas.

**Comprobado:** con `--gemini-dir`, `agy acp` 1.6.5 abre una conversación y da los modelos de la cuenta, sin mandar mensajes: la tarea 1 pasa. El programa se actualizó solo de la 1.6.4 a la 1.6.5; la prueba con modelo de mentira se repitió y pasa. En GitHub pasaron las 8 comprobaciones, también Windows ARM.
**Pendiente:** la tarea 8, unos 4 mensajes desde la ventana de Malacate.

## 2026-12-29: Antigravity en Windows, con mensajes reales

- [MiguelRumbo] Permite gastar unos 4 mensajes. Se usaron 4, en Auto, desde la ventana, con un proyecto y datos de prueba.

**Comprobado:** en Protegido no se abre y dice por qué; en Abierto creó un archivo; guardó un commit con permiso; `git push` y leer `.env` se detuvieron, se negaron, no se hicieron y no buscó otro camino; tras cerrar y abrir Malacate recordó la conversación. No quedó ningún programa abierto al cerrar.
**Encontrado, sin corregir:**
- En Auto pregunta de más. `permisos` no conoce `git remote -v` ni entiende el `if (…) { … }` de PowerShell, y todo comando que no reconoce se pregunta. Aquí se nota más: Antigravity pregunta por cada comando y contesta `permisos`.
- «Quién sigue» dice «Ninguna otra tiene cuota ahora» cuando Claude y Codex sí tienen. El proyecto se creó solo con Antigravity.
**Sin comprobar:** los otros niveles, un ayudante y el relevo, con un modelo real.

## 2026-12-29: menos preguntas con Git, y «Quién sigue» no culpa a la cuota

- [MiguelRumbo] Corregir los dos detalles antes de unir la rama.
- [Claude] `git remote -v` procede en Auto solo si la dirección del remoto no lleva un token: si lo lleva, pregunta.
- [Claude] De PowerShell se reconocen dos frases exactas, no su sintaxis completa: lo de adentro se revisa igual, y un `git push` ahí se detiene.
- [Claude] Con una sola IA, «Quién sigue» dice que ninguna otra puede trabajar en el proyecto. Era la 14 de Trip-Rank y la 13 de Banco Simulado.

**Comprobado:** los dos comandos que preguntaron de más en la prueba real ya proceden; pantalla, 293 de 293; `permisos` y `motores`, solo las 9 fallas conocidas de esta PC. Sin gastar mensajes.
**Encontrado, sin corregir:** el filtro puede no ver un comando de PowerShell detrás de `\"` ([detalle](modulos/permisos.md#pendientes-y-riesgos)). Es anterior a esta rama.

## 2026-12-29: unas comillas ya no esconden un comando al filtro

- [MiguelRumbo] Hacerlo en esta sesión.
- [Claude] El filtro lee cada comando como Bash y como PowerShell. No sabe cuál lo va a correr, y prefiere preguntar de más.

**Corregido:** `git commit -m "a\"; git push; "b"` pasaba en Acceso completo. Al buscar salieron más, también en Bash: `\\"`, un apóstrofo en un comentario, en un `<<FIN` o en un `@'…'@`, y comillas dentro de acentos graves.
**Comprobado:** 80,000 comandos al azar contra el analizador de PowerShell, que no los corre: de 4,899 que correrían un `git push`, escapa 1. Con Bash real, 21,000 antes de los últimos cambios: escapaban 2, ya corregidos y fijos en las pruebas. En `permisos`, solo las 9 fallas conocidas de esta PC.
**Pasó en el camino:** una tercera ronda con Bash creó más de mil procesos y agotó la memoria un momento. Se cerraron solo esos ([L-0033](LECCIONES.md)). Esa ronda no se repitió.

## 2026-12-29: el chat principal abre y dirige hilos

- [MiguelRumbo] Aprueba el [plan](planes/2026-12-29-hilos-automaticos.md): los hilos se abren solos con topes, junta la persona, instalar OpenCode, Copilot, Ollama y `gpt-oss:20b`, y hasta 13 mensajes de prueba.
- [Claude→MiguelRumbo] Cómo se arma → [ADR 0049](adr/0049-el-chat-principal-abre-y-dirige-hilos.md).
- [Claude] El manual va en el mensaje y se repite solo si cambia. Lo que la persona agrega vive en las reglas del proyecto.
- [Claude] Si dos partes dicen que cambian lo mismo se rechaza todo el plan, no solo esas dos: abrir medio plan deja a la IA sin saber qué falta.

**Hecho:** la parte B del plan (RF-100 a RF-103).
**Comprobado:** con IAs simuladas y Git real, un mensaje abre dos hilos, entregan y el principal sigue una vez. Los topes, el modo más estricto, los secretos tapados, detener y volver a abrir la app tienen su prueba. Pantalla, 297 de 297. De Rust, las fallas conocidas de esta PC.
**Sin comprobar:** si una IA real sigue el manual y usa bien las herramientas.

## 2026-12-29: OpenCode con un modelo de verdad

- [Claude] Un modelo local propone los hilos y no los abre: ya estaba decidido, y la prueba lo respalda. Con `gpt-oss:20b` planea bien, pero inventa rutas y pide herramientas que no existen.
- [Claude] La `tarea` mal escrita de una parte cuenta como «otra»: solo ayuda a elegir la IA.

**Comprobado en Windows 11, con `gpt-oss:20b` en Ollama y 64 000 de espacio (cabe entero en 16 GB de video):** crea un archivo; entiende el manual; propone dos hilos; los dos trabajan en su copia y guardan con un commit; entregan solos, y el chat principal sigue y revisa. Leer `.env`, `git push` y mirar fuera de la copia se preguntan. Gastó 0 mensajes de cuota.
**Corregido:** su pensamiento salía como respuesta; listar nombres del proyecto pedía permiso si había un `.env`; las herramientas de hilos solo pasaban sin preguntar con Claude; el modelo no veía los campos de cada parte; el plan mostraba menos hilos de los abiertos.
**Pasó en el camino:** OpenCode y Copilot habían quedado instalados solo dentro de la app de Claude ([L-0034](LECCIONES.md)). Se reinstalaron desde la terminal.
**Sin comprobar:** el espacio de Ollama se puso con `OLLAMA_CONTEXT_LENGTH`, no con su ventana.

## 2026-12-29: revisión de seguridad de los hilos automáticos

- [Claude] Con OpenCode, listar algo de fuera del proyecto se pregunta sin mirar antes si existe: preguntar por una ruta de red ya le habla a otro equipo.

**Corregido:** ese hueco, que abrió el arreglo de los listados de hoy y no llegó a `main`.
**Comprobado en esta PC:** formato y clippy limpios; pantalla, 298 de 298; hilos, 159 de 160, con la falla conocida; motores, 115 de 115; delegación, proyectos y contratos, todas. Con todo a la vez, tres pruebas de hilos fallaron por la carga y solas pasan. En `git` (de 7 a 9) y `navegador` (2) también hay fallas, y este cambio no toca ese código: falta verlas en GitHub.
**Sin comprobar:** Antigravity, Copilot y el relevo entre las cinco. En Windows, Antigravity solo trabaja en proyectos en Abierto, y el plan no lo decía. Copilot no lista modelos: falta iniciar sesión.

## 2026-12-29: Antigravity, Copilot y el relevo entre las cinco

- [MiguelRumbo] El proyecto de prueba puede pasar a Abierto para probar Antigravity, y a Acceso completo durante esa prueba. Al terminar quedó otra vez en Protegido y Auto.

**Comprobado en Windows 11, con las cinco IAs reales:**
- **Antigravity:** en Plan no crea nada; en Preguntar pide permiso; en Acceso completo crea sin preguntar. En los dos últimos, leer `.env` y `git push` se detienen.
- **Copilot en Abierto:** crea, pide permiso para un comando que el filtro no entiende y conoce las herramientas de hilos. Se negó por su cuenta a leer `.env` y a publicar, también cuando se le explicó que era una prueba.
- **Relevo:** OpenCode, Antigravity, Copilot, Claude, Codex, Antigravity y OpenCode en una misma conversación. Las cuatro a las que se les preguntó supieron una frase dicha a Copilot. Claude, Codex y Antigravity dijeron bien quién hizo qué; el modelo local olvidó a una.

Gastó 8 de los 13 mensajes aprobados: Antigravity 4, Copilot 2, Claude 1 y Codex 1.

**Falla: Copilot no trabaja en Protegido en Windows.** Guarda su sesión en el Administrador de credenciales y el encierro no llega ahí, igual que Antigravity. Malacate pide iniciar sesión, y eso no lo arregla. Falta que MiguelRumbo decida.
**Corregido:** Antigravity preguntaba para leer la guía de Malacate y para guardar su plan; Copilot listaba «Auto» dos veces.
**Se vio de paso:** el plan completo de Antigravity queda en un archivo suyo que Malacate no muestra. En «Archivos que hicieron las IAs», un archivo que varias cambian sigue a nombre de la primera.
**Sin comprobar:** el relevo se pidió cambiando la IA del proyecto, no agotando una cuota. Los hilos con IAs reales distintas son la parte C.

## 2026-12-29: Copilot en Windows, solo en proyectos en Abierto

- [MiguelRumbo] Que se abra solo en Abierto y la app explique por qué → [ADR 0050](adr/0050-copilot-en-windows.md).
- [Claude] La regla es la misma de Antigravity, y el motivo ahora se dice en las dos: el aislamiento no deja alcanzar su sesión.
- [Claude] También vale para quien entra con una variable o un proveedor propio, aunque técnicamente podría ir encerrado.

**Comprobado en Windows 11:** aislamiento, 20 de 20; motores, 116 de 116; pantalla, 301 de 301; formato y clippy limpios. En la app, con el proyecto de prueba en Protegido y solo Copilot, ya no pide iniciar sesión: dice que solo trabaja en Abierto y por qué. No gastó mensajes.
**Sin comprobar en la ventana:** el aviso de que en Abierto trabaja sin encerrar; lo cubre una prueba automática. Linux, hasta que corra en GitHub.

## 2026-12-29: tres hilos con IAs reales distintas (parte C)

- [MiguelRumbo] Subir la rama como borrador y hacer la prueba, de unos 20 mensajes. Gastó 12: Claude 7 y Codex 5. OpenCode corrió con un modelo local.

**Comprobado en Windows 11, en Protegido:**
- **Claude al frente:** abrió tres hilos (Codex el código, Claude las pruebas, OpenCode la guía), retomó solo cuatro veces y mandó tres mensajes al hilo de la guía: la sección pedida y dos correcciones.
- **Codex al frente:** lo mismo con otros tres. Leyó y ejecutó las entregas, vio que OpenCode no había guardado su archivo en Git y se lo pidió.
- **OpenCode al frente:** propone y espera el clic, como se decidió para un modelo local.
- Un hilo se juntó con su botón. Las otras cinco ramas se unieron en una copia aparte: sin choques, y las 40 pruebas pasan.

**Falla: con Claude al frente en Auto, la revisión queda a medias.** Su propio revisor automático, no Malacate, le negó leer dos de las tres ramas («Undermining Oversight»). Lo dijo, y revisó la guía con lo que el hilo contó. Por eso no vio que quedó con signos «+» de más. Falta decidir cómo se arregla.
**Se vio de paso:** `git show rama:archivo` se pregunta cada vez, porque no se sabe qué archivo toca. Es prudente, pero cansa al revisar.
**Corregido:** a OpenCode se le pegaba el `sleep 0;` que Malacate antepone, se acumulaba y se enseñaba a la persona.
**En GitHub:** todo en verde en el primer envío, también lo que falla en esta PC.

## 2026-12-29: el chat principal lee los cambios de un hilo (RF-103)

- [MiguelRumbo] Agregar la herramienta → [ADR 0051](adr/0051-el-chat-principal-lee-los-cambios-de-un-hilo.md). [Claude] `ver_cambios`: sin comandos ni permisos, dice qué falta guardar en Git y no enseña archivos con nombre de credencial.
- **Probado con OpenCode y un modelo local, sin gastar:** la usó sin pedir permiso, nombró el archivo de claves de mentira sin enseñarlo y la clave no quedó en los datos de Malacate.
- **Lo que enseñó la prueba:** con el formato de `diff`, el modelo tomó los «+» escritos en la guía por marcas y dijo que estaba bien. Ahora un archivo nuevo va tal cual y en los demás la marca va separada. Al repetir, los encontró; esa vez la pregunta ya decía que no había marcas.
- **Falta:** repetirla con Claude al frente, que es donde estaba la falla. Gasta cuota.
- **En esta PC** `hilos` falla en dos pruebas que ya fallaban, y en otras por tiempo de espera si corre con mucha carga; solas pasan.

## 2026-12-29: Claude al frente ya revisa los hilos (RF-103)

- [MiguelRumbo] Probarla con Claude, hasta 3 mensajes. Gastó 1.
- Sin nombrarle la herramienta, usó `ver_cambios` en los tres hilos. Nada se la negó y no pidió permisos. Reconoció que antes dio por buena la guía sin haberla leído, y encontró los «+» y «>» de más con sus líneas, y una versión de Node mal puesta.
- La conversación ya traía la respuesta de OpenCode sobre los «+», que pudo ayudarle; los demás hallazgos son suyos.

## 2026-12-29: medidores de Copilot y OpenCode, y lista que se pliega (RF-104, RF-105)

- [MiguelRumbo] Medidor para las dos IAs nuevas, y poder plegar la lista: con más IAs satura la pantalla.
- [Claude] **Copilot** informa su plan del mes con el método de su kit oficial. Al 100 % se releva aunque la persona permita uso extra con costo.
- [Claude] **OpenCode** no tiene límite propio: se ve lo que Malacate contó en el mes, y la persona puede poner un tope en tokens. Avisa y no detiene. En dinero no, porque muchos modelos abiertos no tienen precio en la lista.
- [Claude] Plegada, cada IA enseña su ventana más cerca de acabarse. `formato.ts` pasó de `consumo` a `ui`: ahora lo usan dos módulos.

**Comprobado en Windows 11:** pantalla, 306 de 306; motores, 118 de 118; formato y clippy limpios. En la app, con datos aparte y sin mandar mensajes, las cinco IAs se ven con su medidor y Copilot dio 48 %.
**Sin comprobar:** Linux, hasta que corra en GitHub; un plan de Copilot agotado, sin límite o gratuito; y el gasto de OpenCode subiendo tras un turno real.

- [MiguelRumbo] Investigar T3 Code y cómo unir a Dots con Duet, con memoria y mensajes compartidos entre IAs → [T3 Code](investigacion/2026-12-29-t3-code.md) y [propuesta de buzón](planes/2026-12-29-buzon-entre-ias.md). Falta que elija.
- [MiguelRumbo] Borrar el proyecto de prueba Calculadora, sus datos y sus hilos. Hecho.

## 2026-12-29: cinco mejoras vistas en T3 Code (RF-106 a RF-110)

- [MiguelRumbo] Las cinco. [Claude] Cómo se arman → [ADR 0052](adr/0052-avisos-del-sistema.md), [0053](adr/0053-deshacer-un-turno.md), [0054](adr/0054-preparar-la-copia-de-cada-hilo.md) y [0055](adr/0055-vigilar-un-pull-request.md).
- **Probadas en la app en Windows 11,** con IAs y GitHub de ejemplo y datos aparte. La copia nació con sus librerías con `npm` de verdad. Deshacer quitó el archivo y volvió a ponerlo. Ctrl+K encontró «botón» al escribir «boton». La vigilancia le escribió al hilo, y cuando la IA quiso publicar, Malacate preguntó. Windows recibió los avisos con su texto.
- **Lo que enseñó la prueba, ya corregido:** en la demostración, la vigilancia le preguntaba al GitHub real; y el buscador nuevo compartía el nombre de su estilo con el de «Cambios» (L-0035).
- **También:** las pruebas de «IAs» del pull request 28 pedían la cuota de Copilot donde no hay cuenta. Se quitó de ahí; se corre a mano.
- **Pruebas automáticas:** pantalla, 314 de 314; clippy y formato limpios. De Rust, en esta PC, fallan las de saltos de línea, plazos y nombres de archivo de siempre. `rf_36_si_no_se_puede_mover…` y dos `rf_60` fallan igual en la versión anterior.
- **Sin comprobar:** con IAs reales, con un pull request real, en Linux, y el clic en el aviso de Windows.

## 2026-12-29: las cinco mejoras con IAs reales (RF-106 a RF-110)

- [MiguelRumbo] Gastar 5 mensajes y crear el repositorio `malacate-prueba`. Se gastaron 5: Claude 3 y Codex 2. OpenCode corrió con el modelo local; después pidió no usarlo más mientras ocupa su PC.
- [MiguelRumbo] Hacer público `malacate-prueba`: en privado, GitHub no arrancaba las comprobaciones por el pago o el límite de gasto de la cuenta.

**Comprobado en Windows 11, en Protegido y Auto:**
- **Preparar la copia:** las tres empezaron con sus librerías puestas.
- **Deshacer:** el archivo volvió a como estaba, y las tres notaron en el mensaje siguiente que su cambio ya no estaba.
- **Avisos:** Windows recibió «terminó» y «te necesita».
- **Ctrl+K:** encontró lo escrito por la persona y por Codex.
- **Vigilar un pull request real:** Malacate lo publicó, vio la comprobación en rojo en segundos y le escribió al hilo. Claude corrigió la guía y la guardó, sin publicar. Al publicarla con el botón, GitHub quedó en verde.

**Corregido:** desde su segundo mensaje, OpenCode pedía permiso antes de anunciar la acción y Malacate mostraba «una acción sin nombre». Ahora espera el anuncio. Lo cubre una prueba automática; falta verlo con OpenCode.
**Falla:** el primer rojo no era del código, GitHub no había arrancado el trabajo. La vigilancia no los distinguía y gastó un turno.
**Falla sin corregir:** el revisor automático de Claude, no Malacate, negó `git status`, un commit y unas pruebas («Undermining Oversight»). No siempre: otro commit sí pasó. Se le puede guardar con el botón de «Publicar».
**Tropiezo de la prueba:** el repositorio estaba en la carpeta temporal y Codex no pudo guardar (L-0036).
**Pruebas automáticas:** motores, 119 de 119; clippy y formato limpios.
**Sin comprobar:** Linux, y el clic en el aviso de Windows.

## 2026-12-29: la vigilancia distingue lo que GitHub no empezó (RF-110)

- [MiguelRumbo] Corregirla. [Claude] Cómo se reconoce → [ADR 0056](adr/0056-lo-que-github-no-empezo.md).
- **Comprobado en Windows 11:** agenda, 11 de 11; github, 8 de 8; pantalla de GitHub, 13 de 13; clippy y formato limpios. La respuesta de GitHub sobre el trabajo real que no arrancó cumple la regla.
- **Sin comprobar:** en la app con un caso nuevo. La prueba que recorre `gh` solo corre en Linux, en GitHub.

## 2026-12-30: versión 0.3.0

- [MiguelRumbo] Publicarla ya, y dejar el [buzón entre IAs](planes/2026-12-29-buzon-entre-ias.md) para otro día.
- [Claude] Las notas de [v0.3.0](versiones/v0.3.0.md) se escribieron antes de los pull requests 25 a 30: se completan y se quita que Antigravity no funcionaba en Windows. La lista de licencias no cambió.

**Pendiente:** probar el botón de actualizar desde la 0.2.0 instalada, y usarla en Ubuntu con IAs reales.

## 2026-12-30: versión 0.3.1, con la tarjeta de video (RF-66)

- [MiguelRumbo] El botón de actualizar funcionó de la 0.2.0 a la 0.3.0 en su PC. Pide la GPU junto a CPU, memoria y disco, y publicar la 0.3.1.
- [Claude] Cómo se lee → [ADR 0057](adr/0057-medir-la-tarjeta-de-video.md). Los cuatro medidores van en dos filas, y la GPU no dice «Casi lleno»: ocupada no es llena.

**Comprobado en Windows 11:** con una NVIDIA, la app marcó lo mismo que `nvidia-smi`. Pantalla, 315 de 315; tipos, clippy y formato limpios.
**Sin comprobar:** una tarjeta de AMD y Ubuntu con una tarjeta real.
**Falla de una prueba, sin corregir:** `rf_83_se_vuelve_a_un_respaldo_y_lo_de_ahora_se_guarda` no pasa en Windows porque deja la base abierta a propósito y Windows no deja reemplazarla. Cerrándola pasa: volver a un respaldo funciona. En GitHub solo corre en Linux.

## 2026-12-30: README al día con la 0.3.1

- [MiguelRumbo] Actualizar el README con lo nuevo, capturas nuevas y la descripción, y unirlo si pasa las comprobaciones.
- [Claude] Las capturas son de la 0.3.1 compilada en Linux, con los datos de ejemplo de `app/src/puente.ts` más una conversación inventada donde el chat principal reparte tres hilos. Van en claro y en oscuro, y GitHub enseña la que toca; la de aislamiento, solo en claro.
- [Claude] La tabla de estado separa lo de la 0.3 que se usó con IAs reales en Windows 11 de lo que en Ubuntu solo ha pasado las pruebas automáticas.

**Se vio de paso:** en Linux con tema oscuro, en Ajustes › Aislamiento, los modos sin elegir se dibujan con un punto blanco y parecen elegidos. No se corrigió: por eso esa captura va solo en claro.

## 2026-12-30: en Linux oscuro, lo no elegido parecía elegido (RF-91)

- [MiguelRumbo] Corregir la falla que salió al tomar las capturas del README.
- [Claude] Causa: las opciones y casillas las dibuja WebKit, y rellena lo no elegido con el color que contrasta con el acento. Sin acento propio usa su azul, y en oscuro ese relleno sale blanco. «Agregar proyecto», «Abrir hilo», reparto y pipelines ya ponían el suyo; Aislamiento no.
- [Claude] El acento se pone una vez, en `app/src/ui/tokens.css`, y vale en toda la app: también les faltaba a la ventana que se presta a una IA, la cuenta para entrar a un sitio y «Publicar». Lo elegido pasa de azul a tinta también en claro.

**Comprobado en la app en Linux, con datos de ejemplo:** Aislamiento en claro y en oscuro; elegir ventana en oscuro. Pantalla, 316 de 316. El README ya enseña Aislamiento también en oscuro.
**Sin comprobar:** Windows, donde dibuja otro navegador.

## 2026-12-31: seis ideas, la conversación que no se para y las terminales de Windows (RF-111 a RF-118)

- [MiguelRumbo] Construir las seis ideas en una rama, con el arreglo de las terminales que parpadean en Windows. «La 6 hay que revisarla en como traer las conversaciones de las diferentes IAs y que no se crucen, porque acá es por proyecto».
- [MiguelRumbo] Que la conversación no se pare: mandar mensajes mientras los hilos trabajan y que se atiendan en paralelo.
- [MiguelRumbo] La X deja a Malacate junto al reloj y «Salir» la apaga. Cada conversación traída es un hilo aparte en el proyecto de su carpeta, y él marca cuáles. El recorrido se pide con un botón.
- [Claude] Cómo → ADR [0058](adr/0058-seguir-con-la-ventana-cerrada.md) a [0064](adr/0064-traer-conversaciones-de-fuera.md). Suben de versión los contratos `motores` 0.13.0, `hilos` 0.31.0, `navegador` 0.5.0, `delegacion` 0.9.0 y `contexto` 0.5.0.
- [Claude] Las notas de la [0.4.0](versiones/v0.4.0.md) quedan escritas. No se cambió la versión ni se publicó nada.

**Comprobado en Linux, sin gastar cuota:** todas las pruebas de Rust y de la pantalla; la app con IAs simuladas; Claude Code y Codex instalados reciben un mensaje a media tarea; se leen las conversaciones que dejaron las CLIs reales de Claude, Codex, OpenCode y Copilot con un modelo de mentira.
**Comprobado en un Windows de GitHub:** abriendo la app con unas CLI de mentira como las que deja npm, `main` enseñó 14 ventanas de terminal en 45 segundos y esta rama, ninguna.
**Sin comprobar:** en su Windows, el icono junto al reloj y la foto de la página. Con IAs reales, nada de esto.

## 2026-12-31: lo que ya trae cada IA, los conectores de la cuenta y quién manda (RF-119, RF-121 y RF-122)

- [MiguelRumbo] Malacate debe leer, enseñar y dejar usar las skills y conectores que cada IA ya trae, «desde sus servidores»; probarlo con su stack; y saber «cual respeta si la regla de malacate o la de Claude.md».
- [Claude] Las skills de los plugins le llegan a su IA aunque Malacate la abra sin plugins: se las da como texto → [ADR 0065](adr/0065-lo-que-ya-trae-cada-ia.md). En Windows, Claude encerrada no tenía ninguno de sus plugins.
- [Claude] Los conectores de la cuenta nacen apagados, se eligen por proyecto y cada uso pregunta → [ADR 0066](adr/0066-conectores-de-la-cuenta.md).
- [Claude] «Quién manda»: cada archivo completo, o solo lo encendido → [ADR 0067](adr/0067-quien-manda.md). Apagar una regla no se la quitaba a Claude, y ahora se dice.
- [Claude] Se quita el botón «Buscar» de lo que hay en el equipo: sale solo, y se vuelve a leer al entrar.

**Instalar dev-stack en Linux:** en Claude entraron 10 de 11 plugins a la primera. `impeccable` falló porque se baja por SSH y no había; entra con `git config --global url.https://github.com/.insteadOf git@github.com:`. En Codex, los 10 plugins y 21 agentes de su instalador. En Copilot, 4 de los que se probaron; `c4-skills` no, porque no trae `plugin.json`. `agent-browser` pide aparte su programa, y no se instaló.
**Comprobado con las CLIs de verdad y un modelo de mentira:** Claude, Codex y Copilot abren y leen `metodo` de dev-stack, en Protegido y en Abierto. Los conectores, con cuentas de mentira.
**Sin comprobar:** una cuenta de verdad, IAs reales y la app en Windows ([los pasos](guias/probar-lo-que-trae-cada-ia.md)). Antigravity no se pudo instalar.

## 2026-12-31: el tipo de trabajo elige la IA (RF-125 a RF-127)

- [MiguelRumbo] Que la IA de cada tarea se elija en automático; preguntó si con un modelo pequeño dentro de Malacate o dándole la herramienta a la IA principal. Con el análisis delante, construirlo en una rama aparte.
- [Claude] Ninguno de los dos: quien escribe dice el tipo y las reglas eligen → [ADR 0068](adr/0068-el-tipo-de-trabajo-elige-la-ia.md), con [lo medido](investigacion/2026-12-31-elegir-la-ia-sola.md).
- [Claude] Los menús que abren hacia arriba ahora miran si caben: con la conversación corta, el de «Corregir» quedaba cortado.

**Comprobado en Linux, con motores simulados y sin gastar mensajes:** pantalla, 323 de 323; Rust, 856 de 857; clippy, formato y tipos limpios. La ventana compilada, en claro y en oscuro con datos de ejemplo.
**La que no pasó:** `leer_no_ejecuta_nada_del_repositorio`, de `git`, que aquí no se tocó. En esa máquina de la nube, Git no llega a usar `fsmonitor` y la prueba se queda sin su control.
**Sin comprobar:** IAs reales, Windows, y cuánto acierta la propuesta con el uso.

## 2026-12-31: un balanceador que se actualiza y aprende

**Contexto:** MiguelRumbo pidió que la elección automática tuviera un balanceador: IAs, modelos y esfuerzos al día, ordenados por tipo de trabajo según pruebas de internet; un peso por tarea; pruebas para afinarlo, y aprendizaje con el uso.

**Hecho:**
- feat(balanceador): catálogo con fuente y fecha, notas por tipo y esfuerzo, elección por nivel y prueba con tope de mensajes (RF-128, RF-130, RF-132).
- feat(delegacion, hilos): el peso de cada trabajo da su nivel (RF-129).
- feat(aprendizaje): lo juntado, lo deshecho y lo revisado corrigen lo publicado (RF-131).
- ci: el catálogo se arma cada lunes en la rama `catalogo`.

**Decisiones:**
- [MiguelRumbo] Las cinco piezas, y que las pruebas y el uso lo afinen.
- [Claude] Solo entran al catálogo los datos abiertos de Arena; los de los sitios que no dejan copiar quedan fuera → [ADR 0069](adr/0069-balanceador-con-datos-publicados-y-uso-propio.md), con [las fuentes y las simulaciones](investigacion/2026-12-31-balanceador.md).
- [Claude] El puntaje es el de la skill `balanceador` de `dev-stack`.
- [Claude] La prueba con IAs reales no sale sola: enseña cuántos mensajes mandaría y espera el botón.

**Comprobado en Linux, con motores simulados y sin gastar mensajes:** pantalla, 330 de 330; Rust, 882 de 883; catálogo, 5 de 5; clippy, formato y tipos limpios. La ventana compilada, en claro y en oscuro.
**La que no pasó:** la misma de `git` de la entrada anterior, por la misma causa.
**Sin comprobar:** IAs reales, Windows, y la primera bajada del trabajo semanal, que solo corre desde `main`.

## 2026-12-31: las tres ramas de la nube, juntas y probadas en Windows

- [MiguelRumbo] Revisar en Windows lo nuevo y unirlo a `main` si pasa. La prueba de los inicios de sesión queda pendiente.
- [Claude] Al juntarlas, los contratos quedan así: `motores` 0.14.0, `hilos` 0.32.0 y `delegacion` 0.10.0.
- [Claude] Un hilo que espera a otro también guarda su tipo de trabajo y su nivel: cada rama traía la mitad.
- [Claude] Si el manual o una herramienta hablan de repartir, dicen las dos cosas: «despues_de» y «peso».

**Comprobado en su Windows 11, sin gastar mensajes:** ninguna prueba de Rust falla que no fallara ya en `main`. Fallan 25 desde antes, casi todas por rutas y finales de línea. De la pantalla falla a veces `rf_46_se_senala_algo_y_la_nota_llega_al_hilo`, también en `main`.
**Sin comprobar:** IAs reales, conectores con una cuenta de verdad y «Salir» en el icono junto al reloj.

## 2026-12-31: versión 0.4.0

- [MiguelRumbo] Publicar la 0.4.0 con lo que ya está en `main` y limpiar las ramas. Solo queda pendiente la prueba de los inicios de sesión (RF-120).
- [Claude] Las [notas](versiones/v0.4.0.md) suman la elección automática y lo que ya trae cada IA, que se unieron después de escribirlas.

**Sin comprobar:** lo nuevo con IAs reales, y actualizar desde la 0.3.1 con los datos de siempre.

## 2026-12-31: lo de la cuenta, dos clases de ajustes y la guía de instalación

- [MiguelRumbo] Al probar la 0.4.0 en Windows siguen sin salir los conectores y skills que las IAs traen de sus servidores. Pide «un configuracion en general y uno por proyecto», que pulsar un proyecto desde Ajustes lo abra, y comandos para instalar cada CLI e iniciar sesión, OpenCode sin cuenta.
- [MiguelRumbo] Descarta los botones de inicio de sesión (RF-120). La rama `prueba/inicios-de-sesion` se conserva y nada de ella entra aquí.
- [Claude] No salían por cinco causas, en el [ADR 0071](adr/0071-ver-lo-de-la-cuenta-sin-pedirlo.md). La mayor: Claude Code ya baja las skills y plugins de la cuenta a carpetas `synced`, y Malacate se las saltaba.
- [Claude] Ahora se pregunta solo al entrar a la pantalla. Cambia lo que decía el ADR 0066.
- [Claude] Pulsar un proyecto también lo abre desde Consumo: esa pantalla ya tiene su propio selector.
- [Claude] La barra dice «Ajustes generales» y cada proyecto tiene su pestaña «Ajustes», para que no se confundan.

**Comprobado en Linux, sin gastar mensajes:** la ventana con Claude Code 2.1.358 y Codex 0.180.0 de verdad y una cuenta de mentira, sin internet: salen las skills de la cuenta y Codex dice que le falta sesión. Copiar un comando llega al portapapeles.
**Sin comprobar:** una cuenta de verdad (que baje sus skills, sus conectores y los plugins de ChatGPT) y los instaladores: los comandos se leyeron en las páginas oficiales y no se corrieron.

## 2026-12-31: los complementos de ChatGPT y de Antigravity

- [MiguelRumbo] «porque no puedes sacar los demás complementos y skills de chatgpt y antigravity?»
- [Claude] Sí se podía, y la entrada anterior lo daba por imposible de más. Codex dice los complementos de la cuenta con `plugin/installed` y los baja; la app de Antigravity deja los suyos en una carpeta que comparte con su CLI → [ADR 0071](adr/0071-ver-lo-de-la-cuenta-sin-pedirlo.md), corregido.
- [Claude] Las skills que la persona creó en ChatGPT siguen fuera: habría que usar la clave de su sesión (RNF-02).
- [Claude] Un complemento sale aunque no traiga skills. También salen las carpetas de skills sumadas a mano en Copilot, OpenCode y Antigravity.
- [MiguelRumbo] «Porque solo sale la línea de Claude?» [Claude] La línea se dibuja solo para las IAs que trabajan en el proyecto, y ese tenía una.
- [Claude] Con las cinco IAs y un panel abierto, los nombres se aplastaban letra por letra. Ya caben, y si faltara ancho la tabla se recorre.

**Comprobado en Linux, sin gastar mensajes:** Codex 0.180.0 con un servicio de mentira baja un complemento de la cuenta y salen sus skills; las carpetas de Copilot y OpenCode, con sus programas.
**Sin comprobar:** una cuenta de verdad, y Antigravity: su CLI no se pudo instalar en la nube y sus carpetas salen de la documentación.

## 2027-01-01: el rediseño, construido

- [MiguelRumbo] Aprobó el diseño y pidió «Aplica todo el rediseño». Antes decidió retirar «Mandar a la nube» y el fondo tejido. → [ADR 0072](adr/0072-rediseno-simple-con-imagen-y-vidrio.md)
- [Claude] Va sobre la rama de las cuentas (PR 39), sin unir nada.
- [Claude] Las once listas de permisos se ven juntas en Excepciones, pero se guardan donde estaban: juntarlas también en la base mezclaría reglas distintas.
- [Claude] «Seguir solo cuando vuelva la cuota» queda como cada proyecto lo tenía. El diseño lo daba por siempre encendido, y eso gastaría cuota de quien lo había apagado.
- [Claude] El vidrio sale de imágenes ya desenfocadas, no de `backdrop-filter`.
- [Claude] El vidrio oscuro quedó un poco más denso que en las láminas (83 % en lugar de 80 %): con un cielo de día detrás, un texto chico no llegaba a 4.5 de contraste.
- [Claude] Se apaga solo si al desplazarse no alcanza 25 cuadros por segundo. La primera versión medía la ventana quieta, que siempre parece rápida.

**Comprobado en Linux, con IAs simuladas:** unos datos creados con la 0.4.0 se abren iguales (ajustes, frenos, aislamiento, decisiones, hilos y conversaciones) y el aviso de la nube sale una vez. En la ventana real: abrir un hilo, dar y negar un permiso, el relevo por cuota, juntar, abrir un pull request inventado, deshacer y cambiar el nombre. Unos 5,300 textos medidos contra la imagen que tienen detrás, en los cinco fondos. Sin tarjeta de video, una conversación larga se mueve a unos 30 cuadros por segundo con vidrio y a más de 60 sin él.
**Sin comprobar:** IAs reales, el instalador en Windows y elegir una carpeta con el diálogo del sistema. La instalación crece unos 4 MB.

## 2027-01-01: El rediseño, segunda vuelta

**Contexto:** [MiguelRumbo] probó el rediseño: le gusta. Pidió mejores imágenes (las genera él), que lo de los tres puntos junto a «Entregar» fuera una pestaña que se pliega, cinco reglas de diseño y diez transiciones «solo las que apliquen», respetando «reducir movimiento».

**Hecho:**
- app: la pestaña del hilo; espacios de 8, esquinas anidadas, íconos de un solo trazo, un protagonista por pantalla y un solo acento; las diez transiciones. Pruebas nuevas para que se mantengan.
- `diseno/fondos.py` prepara las imágenes nuevas sin perder nitidez. Las de hoy se quedan hasta que lleguen las suyas.
- diseño: las láminas siguen las reglas y hay tres nuevas: la pestaña abierta, las cinco reglas y las transiciones. El concepto del celular no cambió.

**Medido, en Linux sin tarjeta gráfica:** desplazar una conversación larga toma 28 ms por cuadro con la pestaña plegada y 22 ms con ella abierta; antes eran unos 33. Abrir la pestaña y mover el carrusel, 16.

**Decisiones:**
- [MiguelRumbo] Las cinco reglas, la pestaña y los nombres de las transiciones → [ADR 0072](adr/0072-rediseno-simple-con-imagen-y-vidrio.md)
- [Claude] El color de una IA aparece solo mientras trabaja; deslizar, solo en los avisos; la cortina, solo cuando la persona elige Claro u Oscuro.

**Imprevistos:**
- La cortina cerraba la ventana en Linux → L-0041

**Pendiente:**
- [MiguelRumbo] Las 20 imágenes, y probar la app en Windows.
- [Claude] Con las imágenes: medir el contraste otra vez y repetir las capturas del README.
