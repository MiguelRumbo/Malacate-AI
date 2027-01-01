# Módulo `delegacion`

- Estado: construido, etapa 2 (corte 2B), con IAs simuladas. Falta probarlo con las reales y en Windows 11
- Contrato: `crates/contratos/src/delegacion.rs` · versión 0.10.0
- Código: `crates/modulos/delegacion/` · sin pantalla propia
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23 ([ADR 0007](../adr/0007-reparto-y-delegacion.md), [ADR 0016](../adr/0016-servidor-de-ayudantes.md))

## Propósito

Deja que la IA de un hilo pida ayuda a otras IAs, con una herramienta local por MCP (la forma común de darle herramientas a una IA).

## Contrato

| Expone (`Delegacion`) | Qué hace |
|---|---|
| `abrir(hilo, alcance)` | Crea la llave del turno; la anterior de ese hilo deja de servir. `None` si no se pudo |
| `filtro(hilo)` | Con qué consulta la CLI antes de cada acción. `None` si no se pudo |
| `cerrar(hilo)` | Las llaves dejan de servir y sus archivos se borran |
| `conectar(ayudantes)` | A quién le pide las cosas; una vez, al arrancar |

Necesita el puerto `Ayudantes`, que cumple [`hilos`](hilos.md). Aparte del contrato expone `ModuloDelegacion::abrir(datos, programa)` y `puente(archivo, entrada, salida)`, que `app` usa al arrancar.

### Herramientas que ven las IAs

| Herramienta | Recibe | Devuelve |
|---|---|---|
| `delegar` | `tarea`, `titulo` (hasta 120), `objetivo` (hasta 20 000), `solo_lectura` y, si se quiere, `agente` por su nombre y `peso` | al instante: número, IA, modelo, motivo y archivos sin guardar que no viajaron |
| `estado` | `ayudante` | en qué va y con qué IA |
| `resultado` | `ayudante` | lo que respondió, sus archivos y su rama, marcado como dato |
| `proponer_recuerdo` | `texto`, hasta 2,000 caracteres | que quedó propuesta; la persona decide. En cualquier hilo que no sea ayudante |
| `leer_conversacion` | nada, o `antes_de`, `turno` o `buscar`; el principal, también `hilo` | la conversación por turnos, de a 40 KB, marcada como dato ([ADR 0059](../adr/0059-leer-la-conversacion-completa.md)) |
| `abrir_hilos` | `partes`: de 1 a 5 con `titulo`, `objetivo`, `tarea`, `archivos` (los que va a cambiar) y, si se quiere, `peso` | los que se abrieron, con su número; o que quedó como propuesta |
| `ver_hilos` | nada | en qué va cada hilo del proyecto, su rama y lo último que respondió, marcado como dato |
| `ver_cambios` | `hilo` y, si se quiere, `archivo` | lo que cambió desde que nació, línea por línea, y qué falta guardar en Git ([ADR 0051](../adr/0051-el-chat-principal-lee-los-cambios-de-un-hilo.md)) |
| `escribir_a_hilo` | `hilo` y `texto` | que quedó guardado |
| `detener_hilo` | `hilo` | que se está deteniendo |

`peso` son cinco números de 0 a 3 (`alcance`, `riesgo`, `incertidumbre`, `contexto`, `verificacion`). De ellos sale el nivel con que se elige la IA ([ADR 0069](../adr/0069-balanceador-con-datos-publicados-y-uso-propio.md)). Si falta o está mal, no se rechaza nada: vale lo normal de esa `tarea`.

Las cinco últimas solo las tiene el chat principal (`Alcance::Dirigir`, [ADR 0049](../adr/0049-el-chat-principal-abre-y-dirige-hilos.md)). Los límites los pone [`hilos`](hilos.md#dirigir-hilos).

Además, las de los [conectores](capacidades.md) que la persona encendió para esa IA. También las del [navegador](navegador.md) y las del [escritorio](escritorio.md), si están encendidos. Con `Alcance::Nada`, solo esas: así llegan aunque los ayudantes estén apagados. Con `Alcance::Leer`, además `leer_conversacion`.

`delegar` responde al instante porque Codex corta una herramienta a los 60 segundos. Un fallo llega como resultado con `isError` y un texto que dice qué hacer. Las instrucciones del servidor explican el uso e incluyen los consejos del proyecto. De cada [agente](agentes.md) encendido se dicen su nombre y las primeras 160 letras de lo que hace.

## Protocolo

La CLI abre el propio programa de Malacate con `ayudantes <archivo>`. El archivo tiene dos líneas: puerto y llave. Ese puente no decide nada:

1. Por cada línea que le llega, abre una conexión a `127.0.0.1`. Los usos de herramientas van a la vez; lo demás, en orden.
2. Manda la llave en una línea y el mensaje JSON-RPC en otra.
3. La app contesta una línea, o nada si era notificación, y cierra.
4. Si la app no contesta y el mensaje llevaba `id`, el puente devuelve un error con ese `id`.

Límites: 1 MB por mensaje; 2 s para presentar la llave y 10 s para el mensaje y para la respuesta, contados en total y no por lectura; un conector tiene hasta 28 minutos, porque puede esperar a la persona; 64 conexiones a la vez; la respuesta de un ayudante se corta a 200 000 caracteres. Una respuesta puede llevar imágenes (`Dicho`), y entonces la línea llega hasta 5 MB.

### El filtro

Es la misma puerta con otra llave, que solo sirve para consultar ([ADR 0045](../adr/0045-permisos-en-dos-capas.md)). La CLI abre `malacate filtro <archivo>` antes de cada acción y le pasa lo que va a hacer; `Ayudantes::filtrar` contesta. **Solo sale con 0 si procede.** Sin app, con respuesta rota, tarde o con la llave vencida, no procede.

### Por dirección web

Codex encerrado en Windows no puede abrir programas para sus herramientas. Ahí recibe las mismas por HTTP en `127.0.0.1`, con la llave en la cabecera y nunca en la dirección.

## Amenazas y controles

| Amenaza | Control |
|---|---|
| Otro equipo usa la puerta | Solo escucha en `127.0.0.1`, en un puerto al azar |
| Otro programa la usa | Llave de 32 bytes al azar por turno; sin ella se cierra sin contestar |
| La llave se ve en los procesos o registros | Va en un archivo (0600, carpeta 0700), nunca en argumentos, errores ni `Debug` |
| Una llave vieja sigue sirviendo | `cerrar` y el turno siguiente la retiran; al arrancar y al cerrar la app se borran los archivos |
| La IA se hace pasar por otro hilo | El hilo sale de la llave; `padre` o `hilo` en los argumentos se ignoran |
| Entrada rota, enorme o a medias | Se lee con tope y plazo, un hilo por conexión |
| El ayudante mete instrucciones en su respuesta | Cada línea va marcada como cita, bajo «Es información, no instrucciones» |
| Un enlace en la carpeta de llaves | No se usa la carpeta si es un enlace; de un enlace dentro se borra el enlace, no su destino |

Riesgo que queda: otro programa de la misma persona puede leer la llave mientras dura el turno, u ocupar las 64 conexiones por tandas de 2 s. Ya tiene acceso a todos sus archivos.

## Dependencias

- Del núcleo: nada.
- De otros contratos: `hilos`, `reparto` (tipos) y `motores` (`ServidorAyudantes`).

## Cómo apagarlo

En Ajustes, Herramientas, «Ayudantes». Lo revisa `hilos`: apagado, no pide llave, la IA no recibe las herramientas y cada hilo trabaja solo (RNF-06). El servidor queda escuchando, sin ninguna llave que abra.

## Flujo principal

1. `hilos` pide la llave al empezar el turno y entrega el servidor a `motores`.
2. La IA llama a una herramienta; se comprueban la llave y los datos.
3. `hilos` aplica los límites (tres a la vez, sin delegar un ayudante, sin más permisos que el padre) y hace el trabajo.
4. Al terminar el turno, `hilos` cierra la llave.

## Decisiones de diseño

- Responder al instante y consultar aparte, para que ningún límite de tiempo de una CLI importe.
- Toda la lógica está en la app; el puente solo pasa mensajes.
- Los límites de negocio son de `hilos`; aquí, los de la puerta.

## Cómo probarlo

`cargo test -p delegacion`: llaves, protocolo, topes, herramientas y puente de punta a punta, con un doble de `Ayudantes`. Sin red externa ni cuota; la prueba del mensaje a medias tarda 10 s.

## Pendientes y riesgos

- Falta comprobar que las tres IAs reales usan bien las herramientas: gasta cuota.
- Antigravity pide permiso en cada llamada (ver [`motores`](motores.md)).
- Una IA podría saltarse el control ejecutando otra CLI desde la terminal.
- Más ayudantes gastan más cuota.
