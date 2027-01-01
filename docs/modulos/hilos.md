# Módulo `hilos`

- Estado: construido hasta el corte 2A; del 2B, ayudantes, propuestas y reparto con datos reales (con dobles, sin pantalla ni IAs reales)
- Contrato: `crates/contratos/src/hilos.rs` · versión 0.33.0 (`nombrar`, RF-138; `Envio`, `Parte` e `Inicio` llevan el nivel del trabajo, [ADR 0069](../adr/0069-balanceador-con-datos-publicados-y-uso-propio.md); `Inicio` guarda el tipo de trabajo y un hilo propio lo recuerda, [ADR 0068](../adr/0068-el-tipo-de-trabajo-elige-la-ia.md); `Uso` se guarda en la conversación y no se pinta ni viaja en el relevo, [ADR 0041](../adr/0041-desglosar-el-consumo-por-lo-que-se-uso.md); además cumple `delegacion::Ayudantes`, 0.5.0)
- Código: `crates/modulos/hilos/` · pantalla: `app/src/modulos/hilos/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; aprobado con el plan de la etapa 1

## Propósito

Es el corazón: guarda la conversación, dirige cada turno y, si una IA se queda sin cuota, hace que otra siga o que el hilo espere. Cada proyecto tiene su chat principal, los hilos que la persona abre o retoma, cada uno en su copia, y los **ayudantes** que pide una IA.

## Contrato

Se construye con `ModuloHilos::abrir(base, avisos, servicios)`, donde `Servicios` reúne lo que pide a otros módulos, e implementa `contratos::hilos::Hilos`.

| Método | Qué hace | Errores propios |
|---|---|---|
| `principal(proyecto)` | El chat del proyecto; lo crea si falta | `NoExiste` |
| `de_copia(proyecto, copia)` | El hilo que trabaja en esa copia del repositorio; lo crea si falta | `CopiaInvalida`, `NoExiste` |
| `abrir(proyecto, nuevo)` | Crea la copia y el hilo, y le envía su objetivo. Con `pull`, la copia nace de lo que trae ese pull request. Dice cuántos archivos sin guardar no viajaron | `TextoVacio`, `IaNoPermitida`, `ModoNoDisponible`, `Git`, `CopiaInvalida` |
| `manual(proyecto)` | Lo que se le explica a la IA del chat principal | `NoExiste` |
| `abrir_propuesta(hilo, propuesta, partes)` | Abre las partes como las dejó la persona, una sola vez | `NoExiste`, `TextoVacio`, `YaAbierta`; las de cada parte van en `fallas` |
| `ensayar(proyecto, tarea, nivel)` | Quién haría esa tarea ahora. No guarda ni envía nada | `NoExiste` |
| `balance(proyecto, tarea)` | Las mejores combinaciones en cada nivel | `NoExiste` |
| `juntar(hilo)` | Lleva lo de su copia a la carpeta del proyecto, en este equipo. No lo termina. Espera a que ni él ni el chat del proyecto estén trabajando | `Git`, `CopiaInvalida`, `EsAyudante`, `Ocupado`, `EsPrincipal`, `EnPapelera` |
| `terminar(hilo)` | Deja su entrega en el principal. Si ya no estaba abierto, no hace nada | `NadaQueEntregar`, `Ocupado`, `EsPrincipal`, `EnPapelera` |
| `archivar(hilo)` | Lo saca de la vista; no toca su carpeta | `Ocupado`, `EsPrincipal`, `EnPapelera` |
| `borrar(hilo)` | Mueve su carpeta a la papelera | los de `archivar`, `Git`, `CopiaInvalida` |
| `restaurar(hilo)` | Lo deja abierto, con su carpeta en su lugar | `Git`, `CopiaInvalida`, `NoExiste` si ya se vació |
| `vaciar(hilo)` | Borra su carpeta para siempre. Quedan la rama y la conversación | `FueraDePapelera`, `Git` |
| `todos(proyecto)` | El principal, si ya existe, y los demás, menos los vaciados | |
| `enviar(hilo, envio)` | Guarda el mensaje y vuelve; el turno corre aparte | `TextoVacio`, `MuyLargo` (más de 512 KB), `ModeloInvalido`, `IaNoPermitida`, `ModoNoDisponible`, `EnPapelera` |
| `cola(hilo)` | Mensajes que la IA todavía no recibe, en orden | `NoExiste` |
| `retirar(mensaje)` | Quita uno de la cola | `YaEnviado`, `NoExiste` |
| `detener(hilo)` | Vuelve cuando el turno terminó de cerrar | `SinTurno` |
| `continuar(hilo, ia)` | Retoma un hilo interrumpido, con la IA indicada o la que toque | `NadaQueContinuar`, `IaNoPermitida`, `ModoNoDisponible`, `EnPapelera` |
| `historia(hilo, antes_de, cuantos)` | Los últimos eventos (tope 500), del más viejo al más nuevo | `NoExiste` |
| `entorno(hilo)` | Su carpeta, la rama y cuántos archivos faltan de guardar en Git | `NoExiste` |
| `resultados(proyecto)` | Los archivos que aparecieron en los turnos y siguen ahí, con su IA; hasta 200 | `NoExiste` |
| `desglose(hilo, ia)` | Qué ocupa la sesión de esa IA; `None` si no lo ha informado | `NoExiste` |
| `liberar(hilo, ia)` | Olvida la sesión de esa IA; la conversación no se borra | `Ocupado`, `NadaQueLiberar`, `NoExiste` |
| `visto(hilo)` | Quita «sin ver» | `NoExiste` |
| `cambios(hilo, periodo)` y `detalle(…, ruta, antes)` | Qué cambió sin guardar, en el último turno o en todo el hilo | `SinPunto`, `Git`, `CopiaInvalida` |
| `buscar(que)` | Lo que se dijo en cualquier proyecto, lo más nuevo primero. Hasta 40 resultados o 2 segundos: en una historia muy larga, lo más viejo puede no salir | |
| `Prepara` y `Preparada` | En la historia: el comando que dejó lista la copia y, si falló, su salida ([ADR 0054](../adr/0054-preparar-la-copia-de-cada-hilo.md)) | |
| `avisar_de_github(hilo, texto)` | Malacate le escribe con lo que ya llevaba puesto, sin pasar de `Auto` ([ADR 0055](../adr/0055-vigilar-un-pull-request.md)) | `Ocupado`, `EnPapelera`, `NoExiste` si es el principal, un ayudante o compara a ciegas |
| `deshacible(hilo)`, `deshacer(hilo, turno)` y `rehacer(hilo, turno)` | Regresa los archivos a como estaban antes del último turno que dejó cambios, y se puede arrepentir ([ADR 0053](../adr/0053-deshacer-un-turno.md)) | `SinPunto`, `Ocupado`, `EsAyudante`, `EnPapelera`, `Git` |
| `archivos(hilo)` y `archivo(hilo, ruta)` | Los de su carpeta, solo para leer. `None`: sin repositorio | `Git`, `CopiaInvalida` |
| `ciegos`, `descubrir`, `resumen` | Los hilos de una comparación: no salen en ningún otro lado hasta descubrirlos ([ADR 0024](../adr/0024-comparar-a-ciegas.md)). Uno puede llevar una regla en ensayo, que se olvida al descubrirlo | |
| `mapa(proyecto)` | Uno por repositorio: cada copia con su rama, su hilo, quién trabajó y si choca con lo publicado | `Git` |
| `notas`, `anotar`, `cambiar_nota`, `quitar_nota` | Lo que la persona señaló y todavía no envía | `TextoVacio`, `NoExiste` |
| `enviar_notas(hilo, envio)` | Todas en un mensaje, con las fotos de lo señalado (hasta 6 imágenes), y se quitan al quedar en la cola | `TextoVacio` si no hay ninguna |
| `cerrar()` | Detiene todo y espera a que no quede ningún proceso | |

Todos pueden dar `Base`.

Avisos que publica, siempre después de guardar: `Hilo` (uno nuevo, cambió su situación, terminó un turno o la persona lo vio), `HiloEvento`, `HiloEstado` y `HiloCola`. Los de permisos los publica `permisos`.

Errores nuevos: `EsAyudante` (terminar un ayudante, borrar uno que comparte carpeta, o retomar la copia de uno) y `YaAbierta`. Quien arma la app llama a `delegacion.conectar` con un `Weak` de `ModuloHilos`.

## Dependencias

- Del núcleo: base de datos, avisos, reloj.
- De otros contratos: `proyectos`, `motores`, `permisos`, `cuotas`, `reparto`, `contexto`, `git`, `consumo`, `delegacion`, `capacidades` y `extensiones`.
- Del núcleo también `tapar`, que quita los secretos.

## Cómo apagarlo

No se apaga: es parte del corazón de la app.

## Flujo principal

1. `enviar` valida, guarda el mensaje en la cola y arranca un hilo del sistema si el hilo de conversación no tiene uno.
2. Al abrir cada turno se leen de nuevo las reglas del proyecto; `reparto` elige la IA con ellas, con lo que dice `cuotas` y con la IA que venía trabajando.
3. En una sola transacción: el mensaje pasa a enviado, se crea el turno, se agregan `Mensaje` e `Inicio` (y `Espero` o `Relevo` si los hubo) y el hilo pasa a `Trabajando`. Solo después se llama a la IA.
4. La respuesta se guarda cada 500 ms y al cambiar de evento. Cada evento se guarda conforme llega.
5. Si la IA pide permiso, decide `permisos`: permitir, negar o preguntar. Al preguntar el hilo queda en `EsperaPermiso`; puede haber varias a la vez. La decisión se guarda antes de contestar a la IA, y todo error cuenta como no.
   El uso de un conector lo pide quien atiende a la CLI y lo decide el turno, igual que un permiso; tiene 22 minutos. El de uno de la cuenta lo pide el filtro, porque la CLI lo usa sin pasar por Malacate. Al acabar el turno, lo que seguía esperando se niega.
6. Al terminar bien sale el siguiente mensaje de la cola. Con error o `detener` queda `Interrumpido` y la cola no avanza sola: la reactivan `enviar` (al final de la cola) o `continuar`.
7. Si la IA no recibió el mensaje interrumpido, `enviar` lo saca antes que la cola. Si la persona lo detuvo, no: escribir otra cosa no revive lo que canceló.

`continuar` retoma la sesión guardada de la IA con «Continúa donde quedaste. Revisa primero qué quedó hecho.» y el modelo, esfuerzo y modo del último envío; si la IA nunca recibió ese mensaje (lo dice `EventoMotor::Sesion`), manda otra vez el original para no perderlo. Si el último turno sí había acabado, solo saca la cola.

Si la app se cerró a medias, al abrir todo turno en marcha queda `Interrumpido(AppCerrada)`, sus permisos vencen y no se reenvía nada. La cola se conserva; un hilo quieto con cola también queda `Interrumpido`, para poder continuarlo.

Si dos turnos seguidos fallan sin que la IA reciba el mensaje, se olvida su sesión guardada y el error lo dice: el siguiente empieza sin memoria, pero el hilo tiene salida.

## Cuando una IA se queda sin cuota

1. El turno se cierra con `Interrumpido(SinCuota)` y `cuotas` anota hasta cuándo.
2. `reparto` decide con el mismo mensaje:
   - **otra IA sigue:** se guarda el nudo (`Relevo`) y se abre otro turno;
   - **se espera:** el hilo queda en `EsperaCuota`, con la IA, la hora y desde cuándo;
   - **se detiene:** si el proyecto no releva solo, si no espera o si nadie sabe la hora. La persona continúa con la IA que elija.
3. Si alguna IA ya había recibido el mensaje, la siguiente recibe «Continúa donde quedaste…», y también el pedido completo cuando ella no lo vio; si nadie lo había recibido, el original. En los dos casos, con los secretos tapados. La conversación no muestra un mensaje que la persona no escribió.
4. Un error que no sea de cuota nunca releva solo: hay que verlo.
5. No se reintenta sin fin. Una IA que llegó a su límite sin decir la hora no se prueba otra vez con ese mensaje, y un mensaje tiene como mucho 5 turnos por hora y 20 por día sin que la persona intervenga. «Continuar» empieza la cuenta de nuevo.
6. Lo que sigue solo, y la cola que sale después de una espera, usan el modo con menos libertad entre el que se pidió y el que tiene hoy el proyecto.
7. Justo antes de abrir la IA se leen otra vez las reglas: si ya no está en la lista o cambió el modo, el hilo se detiene y lo dice. Quitarla no detiene un turno que ya está en marcha.

**Qué ocupa una sesión** (`espacio.rs`): el total es lo último que informó la IA en `Contexto`. Las partes se estiman con lo guardado desde que empezó la sesión, a 4 bytes por token: mensajes, acciones y paquetes. Lo que falta para el total es lo que la IA carga por su cuenta. Siempre suman el total; si la estimación se pasa, se encoge en proporción. Sin un paquete guardado no hay partes, solo total.

**Liberar espacio** borra la sesión de esa IA y anota `EspacioLiberado`. Su próximo mensaje abre otra con un paquete, igual que en un relevo. No le pide a la IA un resumen: eso gastaría cuota.

**Dónde trabaja:** el chat principal, en la carpeta del proyecto; los demás, en su copia. Antes de cada turno se comprueba que esa carpeta siga siendo la misma y, si es una copia, que `git` la reconozca y no esté dentro de otro proyecto. Si no, el turno no empieza y el mensaje queda en cola. La primera IA de una copia recibe el paquete con el estado de Git, aunque nadie haya hablado antes.

**La espera** está en disco (`hilos.espera`): qué mensaje es, si seguía en la cola y qué se intentó ya. Cada segundo vuelve a preguntar a `reparto`, porque la cuota o las reglas pueden cambiar, y sigue 5 segundos después de la hora anunciada. Al cerrar la app se queda como está y al abrirla continúa. `detener` la cancela. Lo que se escriba mientras tanto espera en la cola.

**El paquete** se arma en `paquete.rs` solo si hace falta: la IA no vio turnos que otra recibió, no tiene sesión o cambiaron las decisiones del proyecto. Va antes del mensaje, separado por «Mensaje actual:». Lleva lo que esa IA no vio y se guarda antes de enviarse. Si Git no contesta, viaja sin su estado.

**La IA elegida a mano** se intenta aunque parezca agotada, si ya lo parecía cuando la persona la eligió (`mensajes.insiste`). Si se agotó mientras el mensaje esperaba en la cola, decide el relevo. El modelo y el esfuerzo solo valen para la IA con la que se eligieron.

## La vida de un hilo

`vida.rs`, con las decisiones del [ADR 0015](../adr/0015-hilos-en-paralelo-y-papelera.md). `Abierto` → `Terminado` o `Archivado` → `EnPapelera` → `Vaciado`. Escribir en uno terminado o archivado lo abre otra vez.

- **Objetivo:** es el primer mensaje del hilo. La IA recibe además las decisiones y los adjuntos del proyecto, nunca la charla del principal.
- **Entrega:** título, IA, última respuesta, hasta 100 archivos cambiados desde que nació, cuántos son en total y su rama. Se guarda en el principal en la misma transacción que marca el hilo como terminado, así que no se repite. Si no se sabe qué cambió, `total` es `None`.
- **La IA del principal se entera** en su siguiente mensaje: la entrega viaja en el paquete, entre lo que no vio, como dato. `sesiones.entregas` guarda la última que recibió cada sesión.
- **Borrar** anota primero y mueve después. La carpeta queda en `~/Malacate/.papelera/<número del hilo>`: como el lugar se deduce, un cierre a la mitad no la pierde, y `restaurar` y `vaciar` la encuentran en cualquiera de los dos sitios.
- **Con un turno en marcha, una espera o un mensaje por salir**, terminar, archivar y borrar responden `Ocupado`.

## Revisar (`cambios.rs`)

Decisiones en el [ADR 0019](../adr/0019-revisar-lo-que-hizo-cada-hilo.md).

- Antes de cada turno que no es Plan se guarda una marca (`turnos.punto`). Quedan las diez últimas; vaciar el hilo las suelta.
- `hilos.visto` recuerda el último turno que la persona vio. Un turno que acaba después deja el hilo `sin_ver`.
- Las notas (`notas`) sobreviven a cerrar la app. Al enviarlas, lo señalado va delimitado y como dato (L-0005).
- El mapa compara hasta 20 segundos; las copias que no alcancen salen sin comparar.

## Ayudantes (`ayudantes.rs`)

Un ayudante es un hilo con `padre` ([ADR 0016](../adr/0016-servidor-de-ayudantes.md)). En cada turno de un hilo que no es ayudante, y con Ajustes, Herramientas, «Ayudantes» encendido, se abre una llave (`delegacion.abrir`; solo el principal puede además proponer) que se cierra al salir del turno por cualquier vía.

- **Delegar** exige que el padre tenga un turno en marcha. Se cuenta y se crea con el candado `mudanza`: nunca pasan de tres trabajando o esperando por padre, ni de nueve por turno. El objetivo se tapa antes de guardarlo. Guarda el hilo, su mensaje y el evento `Ayudante` del padre, y contesta sin esperar.
- **Modo:** en cada turno suyo, el más estricto entre el de su envío, el del proyecto hoy y el del último turno del padre.
- **Carpeta:** en Plan, la del padre, y ahí nunca deja de estar en Plan. Si no, una copia propia creada desde la carpeta del padre, con el pedido de guardar su trabajo en un commit sin publicarlo.
- **Lugares:** no toman ni esperan.
- **Detener:** `detener` al padre los detiene y espera a que cierren, también si el padre ya estaba quieto. Si el padre queda interrumpido por error o sin cuota, se detienen. Si acaba bien, siguen.
- Al reabrir la app, uno que esperaba cuota o lugar no sigue solo si su padre está interrumpido.
- No se archiva, borra ni vacía un padre con ayudantes trabajando (`Ocupado`). `terminar` al padre sí se permite.
- `resultado` es su última respuesta, con sus archivos y rama; avisa si quedaron cambios sin commit.

## Dirigir hilos

`dirigir.rs` y `manual.rs`, con las decisiones del [ADR 0049](../adr/0049-el-chat-principal-abre-y-dirige-hilos.md).

- **Manual:** `preparar` lo pone al principio del mensaje, entre `<malacate>` y `</malacate>`. `sesiones.manual` guarda el que recibió cada sesión, y solo se repite si cambió. Hay uno para el principal y otro para un hilo. No lo reciben los ayudantes, quien compara a ciegas ni nadie con los ayudantes apagados.
- **Abrir:** guarda la propuesta y, si procede, abre las partes por el mismo camino que la persona. Si detiene el principal mientras se crean las copias, se detiene lo que ya se abrió.
- **`hilos.dirigido`:** salió de una propuesta en un proyecto en `Solo`; al quedar quieto entrega por su cuenta. **`hilos.debe`:** el principal espera lo que haga, por haberlo abierto o haberle escrito.
- **Seguir:** al quedar quieto cualquier hilo del proyecto se mira si alguno de los que `debe` sigue ocupado. Si no, y el principal está listo y sin cola, se le manda `Retoma`. Si el principal trabajaba, se mira cuando acabe. Lo que ya viajó en un mensaje suyo no se avisa otra vez.
- **Leer los cambios** (`revisar.rs`, [ADR 0051](../adr/0051-el-chat-principal-lee-los-cambios-de-un-hilo.md)): la misma comparación de «Cambios», en texto. No enseña archivos con nombre de credencial, tapa los secretos con forma conocida y se corta a 40 000 caracteres o 20 segundos; lo que no cabe se nombra.
- **Modo:** el de un encargo es el más estricto entre el del principal, el del proyecto hoy y el último del hilo.

## Hilos encadenados (`encadenar.rs`)

Un hilo puede esperar a otros ([ADR 0060](../adr/0060-hilos-encadenados.md)). Mientras espera vive en la tabla `encadenados` y no en `hilos`; `Encadenado.parado` dice por qué no va a empezar solo.

| Método | Qué hace |
|---|---|
| `encadenar(proyecto, nuevo)` | Lo guarda y empieza cuando acaben los de `despues_de`. `SinAnterior` si alguno no está o no se puede esperar |
| `encadenados(proyecto)` | Los que esperan, con a quién |
| `abrir_encadenado(id)` | Lo abre ya, sin los que falten |
| `quitar_encadenado(id)` | No se abrirá. Los que lo esperaban a él quedan parados |

`abrir_propuesta` acepta lo mismo con `Tras::Parte` y el título. Dos hilos que acaban a la vez no lo abren dos veces: se reclama en la base antes de crear nada.

## Mensajes a media tarea

`ofrecer` y `agregado`, en `turno.rs` (RF-116, [ADR 0062](../adr/0062-la-conversacion-no-se-para.md)). Con un turno en marcha se mira la cola dos veces por segundo; si lo primero cabe en ese turno se le manda a la IA. `ofrecidos` guarda cuál tiene cada una sin tomar: `retirar` contesta `YaEnviado`. Al tomarlo se guarda `Agregado` en la historia y sale de la cola en la misma operación.

`retomar` separa los que ya acabaron de los que siguen. Con `contar_cada_hilo` avisa de los primeros y deja el último aviso para cuando acaben todos.

## Recorrido (`recorrido.rs`)

RF-117, [ADR 0063](../adr/0063-recorrido-de-los-cambios.md).

| Método | Qué hace |
|---|---|
| `pedir_recorrido(hilo)` | Se lo pide a su IA, en Plan. `NadaQueContar` si no hay cambios |
| `recorrido(hilo)` | El último, y si la IA trabajó después (`viejo`) |
| `capturas(hilo)` | La última foto de cada nombre, antes y después |

En la conversación el pedido se ve corto; `preparar` le agrega los archivos y las fotos de ese momento. `tomar_captura` corre después de que `navegador` dejó mirar la página y ata la imagen al mensaje del turno, para que no se borre con las que nadie mandó.

## Traer de fuera (`traer.rs`)

RF-118, [ADR 0064](../adr/0064-traer-conversaciones-de-fuera.md).

| Método | Qué hace |
|---|---|
| `de_fuera(proyecto)` | Las que pueden entrar, de quién es cada una, cuántas son de otros y qué CLI no se pudo leer |
| `asomarse(proyecto, cual)` | Cómo empezó y en qué quedó |
| `traer(proyecto, cuales)` | Un hilo `Traido` por cada una. Las que no entran dicen por qué |

`traidas` guarda de dónde vino cada hilo; `sesiones_suyas`, toda sesión que abrió Malacate. `enviar` a un `Traido` crea su copia antes de guardar el mensaje: si no se puede, el mensaje sigue en la caja.

## Propuestas

Sin permiso para abrir, `abrir_hilos` guarda las partes en el chat principal y no abre nada. `abrir_propuesta` la reclama en la tabla `propuestas` (clave única) antes de crear nada. Si no se abrió ninguna parte, la suelta. Si la app muere a medias, al abrirla: con algún hilo que ya tenga mensaje queda abierta (las partes que faltaban hay que pedirlas otra vez, mejor que repetirlas a ciegas); sin ninguno, se puede volver a abrir. Puede quedar una copia vacía en «Trabajo».

## Reparto

Cada turno pasa a `reparto` la tarea del envío, las reglas del proyecto, lo gastado de la ventana más llena de cada IA y, para un ayudante que revisa, la empresa que construyó. La lista de modelos se le pregunta a cada IA del proyecto la primera vez que hace falta, a todas a la vez, y se recuerda. No se le pregunta al [balanceador](balanceador.md) si está apagado o si ya decide una regla de la persona o una aprendida.

- **Nivel:** el del envío; si no lo dice, el que recuerda el hilo; si no, el que suele pedir su tipo. Tras dos fallos seguidos sube uno.
- **Cómo quedó** (`calificar.rs`): al cerrar un turno, deshacerlo, rehacerlo o juntar el hilo se le dice a `aprendizaje` qué trabajo quedó bien o mal. Los hilos a ciegas no cuentan.

- `pedida` es solo lo que la persona eligió (o forzó): lo que pide quita el modelo de las reglas. A mitad de un mensaje que una IA ya recibió, sigue la misma y no se vuelve a la primera.
- El modelo y esfuerzo de la regla valen solo si la persona no eligió los suyos para esa IA. `Inicio.regla` guarda el texto de la regla.

## Varios a la vez

`lugares.rs` (RF-32). Trabajan a la vez los que diga `Ajustes.hilos_a_la_vez` (de 1 a 8, inicial 3), en toda la app. Los demás quedan en `EsperaLugar`, con su mensaje en disco, y salen en orden de llegada; al reabrir la app conservan el orden.

- El chat principal no cuenta ni espera: ahí está la persona.
- Quien espera permiso conserva su lugar. Quien espera cuota lo suelta y vuelve a la fila.
- Entre un mensaje y el siguiente de su cola, un hilo cede el lugar al que esperaba. Un relevo no.
- El tope se lee en cada intento. Bajarlo no detiene a nadie. `detener` saca de la fila y no pierde el mensaje.

### Turnos para lo pesado

`pedir_turno` (RF-115, [ADR 0061](../adr/0061-turnos-para-lo-pesado.md)). Antes de compilar o probar, la acción espera en el filtro a que quepa. `EsperaTurno` y `TuvoTurno` lo cuentan en la historia; quien no esperó no escribe nada. Se suelta con `AccionTermina`, al cerrar la ventanilla y mientras hay un permiso pendiente de ese comando.

## Conversaciones largas

RNF-09, medido el 2026-12-24 en la ventana de Linux, compilada para desarrollo, con motores simulados y sin tarjeta gráfica. 10,024 eventos en 500 turnos, todos cargados:

| Qué | 10,024 eventos | 204 eventos |
|---|---|---|
| Traer 200 eventos anteriores | 95 a 212 ms | 64 ms |
| Escribir en la caja, por cuadro (95 %) | 24 ms | 20 ms |
| Un turno nuevo, el cuadro más lento | 148 ms | 118 ms |
| Desplazarse, por cuadro (95 %) | 57 ms | 24 ms |

Al abrir solo se cargan los últimos 200. Los turnos que no cambian no se vuelven a dibujar, y una respuesta solo se vuelve a leer como Markdown si cambió su texto. `content-visibility` no mejoró nada en WebKitGTK, así que no se usa.

## Archivos de IA del proyecto

Al abrir una sesión nueva, `hilos` pide a [`instrucciones`](instrucciones.md) lo que la persona encendió y esa IA no carga sola, y lo pone al principio del mensaje. En la misma sesión solo se repite si cambió. También le avisa de cada archivo que la IA leyó.

## Decisiones de diseño

- El relevo es otro turno con el mismo mensaje, no un camino aparte ([ADR 0013](../adr/0013-relevo-entre-ias.md)).
- La IA actual es la del último turno: no se guarda en otro lugar que pueda contradecirlo.
- Los secretos se tapan en un solo sitio, al escribir eventos. El mensaje original queda intacto hasta que una IA lo recibe. Una solicitud de permiso se guarda exacta, porque es lo que se aprueba.
- El texto que va llegando no se corta donde partiría un secreto: a la mitad no se reconocería. Para saberlo se le agrega un valor de prueba y se mira si `tapar` lo cubre. Tras 2 segundos de silencio se guarda completo, salvo que termine a medio secreto. Al llegar a 64 KB se guarda siempre; si había una llave privada abierta, lo que falta de ella también se tapa.
- El consumo se deduce de los eventos con una sola función (`medir.rs`), al cerrar cada turno y al abrir la app. `medido` marca los que ya pasaron. La tarea de la medición es la del mensaje guardado; si no traía, es `Documentar` solo en modo Preguntar y cuando todos los archivos anotados (los nuevos y los que se permitió escribir) están en `docs/` o son `.md`; si no, queda sin dato. En los otros modos una IA puede cambiar código sin que quede anotado.
- Justo antes de medir se le pasa a `aprendizaje` un `Hecho`: IA, modelo, tarea, regla y cómo acabó. Ningún texto. Si falla, el turno y su medición siguen igual.

- Registro de eventos: solo se agrega, no se edita. Evento y cambio de estado van en la misma transacción. Ver ADR 0004.
- Un hilo del sistema por conversación con trabajo, sin ejecutor asíncrono. El cierre de cada turno se guarda con el candado de turnos activos puesto, para que un `enviar` simultáneo no quede olvidado en la cola.
- Si la base falla, se suelta la sesión (eso cierra la CLI). Si tampoco se puede guardar el cierre, el hilo se repara en el siguiente `enviar`, `detener` o `continuar`, o al abrir la app.
- Las reglas del proyecto no se copian: se leen al abrir cada turno.
- El historial se lee por páginas.
- Cada tramo de texto y cada salida se recortan a 64 KB, con una nota. Solo se buscan secretos en lo que se va a guardar, porque una salida puede medir megas. Las solicitudes de permiso nunca.
- Antes de cada turno se comprueba que la carpeta siga siendo la registrada y no un enlace.

Archivos: `lib.rs` (servicio), `turno.rs` (el ciclo, el relevo y la espera), `paquete.rs`, `medir.rs`, `vida.rs` (abrir, entregar y borrar), `lugares.rs`, `ayudantes.rs`, `cambios.rs`, `repositorio.rs` (todo el SQL). Tablas: `hilos` (con `padre` y `propuesta`; la copia solo es única sin padre), `mensajes`, `turnos`, `sesiones`, `eventos`, `propuestas`, `notas`.

## Cómo probarlo

`cargo test -p hilos`: RF-11 a RF-16, RF-18, RF-20, RF-22, RF-24, RF-25, RF-28 y RF-57, dos permisos a la vez, fallos de la base, pánico y cierre, con dobles de los demás módulos en `tests/comun/`. Las del relevo están en `tests/relevo/` las de RF-31, 33, 34, 36 y 43 en `tests/vida/` y las de RF-30, 37, 38 y 39 en `tests/ayudantes/`. Con Git real: `cargo test -p malacate`. Sin red ni cuota.

## Pendientes y riesgos

- Si algo falla justo después de crear la copia, su primer mensaje se pierde; la copia queda en «Trabajo» para retomarla.
- Si la app muere mientras vacía una carpeta, puede quedar borrada a medias en la papelera y hay que quitarla a mano.
- El paquete cuenta cada entrega como un turno.
- La IA que entra puede repetir una acción que la anterior dejó a medias. El mensaje le pide revisar primero.
- Si dos hilos trabajan a la vez en la misma carpeta, o la persona crea un archivo durante un turno, se le anota a la IA de ese turno.
- Si la app muere a mitad de un turno, lo creado se anota al abrirla, comparando con la lista de archivos que se guardó al empezar (`turnos.antes`, que se borra al cerrar el turno). Lo que la persona cree en ese rato también se le anota a esa IA.
- Un archivo que la IA renombra aparece como nuevo. Un turno anota hasta 100.
- Una acción que `permisos` permite sin preguntar no deja un evento de decisión propio.
- Detener puede tardar unos 13 segundos si la IA no responde; la pantalla no lo explica.
- Falta probar con IAs y Git reales, incluida una copia creada desde otra copia.
- Si falla la base justo después de crear un ayudante, queda con su mensaje en cola hasta reabrir la app.
- Si la IA no informa la lista de modelos, se le vuelve a preguntar en cada intento que la necesite.
