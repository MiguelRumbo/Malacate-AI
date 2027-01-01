# Requisitos

- Estado: **propuesto**, 2026-12-23
- `RF`: lo que la app hace. `RNF`: cómo debe comportarse.
- Cada requisito tiene un módulo dueño. Su prueba se nombra con el mismo código, por ejemplo `rf_12_…`.

## Etapa 0: prueba real

| Código | Requisito | Módulo | Se cumple cuando… |
|---|---|---|---|
| RF-01 | Enviar un mensaje real a cada CLI y leer su respuesta conforme llega | motores | Las tres responden y se guarda una muestra sin datos privados para las pruebas |
| RF-02 | Reconocer el fin de turno, el error y el límite de cada CLI | motores | Un texto que solo *menciona* un límite no se confunde con uno real |

## Etapa 1: continuidad

| Código | Requisito | Módulo | Se cumple cuando… |
|---|---|---|---|
| RF-10 | Registrar un proyecto a partir de una carpeta | proyectos | Dos proyectos no pueden usar la misma carpeta, ni por un enlace simbólico |
| RF-11 | Elegir qué IAs puede usar cada proyecto | proyectos | Una IA no permitida nunca recibe nada, ni en un relevo |
| RF-12 | Conversar en el chat principal | hilos | La respuesta se ve conforme llega y queda guardada |
| RF-13 | Conservar todo mensaje enviado | hilos | Si la IA está ocupada o sin cuota, queda en cola y nunca se pierde |
| RF-14 | Detener una respuesta | hilos | Se conserva lo hecho y no quedan procesos vivos |
| RF-15 | Pasar el hilo a otra IA al llegar al límite | reparto | La siguiente continúa sin que la persona escriba nada |
| RF-16 | Pasar el hilo a otra IA a petición | reparto | Funciona igual que el automático |
| RF-17 | Mostrar qué recibió la IA que entra | contexto | Desde el nudo se abre el paquete exacto que se envió |
| RF-18 | Esperar si ninguna IA permitida tiene cuota | reparto | Se ve la hora del reinicio y el hilo sigue solo |
| RF-19 | Mostrar cuota por cuenta, ventana y grupo de modelos | cuotas | Distingue dato informado, estimado y no disponible, y dice su antigüedad |
| RF-20 | Trabajar en Auto por defecto y detenerse siempre, en todos los modos, en las acciones delicadas de la [lista](modulos/permisos.md#lo-que-en-auto-siempre-se-detiene) | permisos | Cada acción de la lista no ocurre hasta que se aprueba y no ofrece «recordar»; el resto lo decide la IA con su modo |
| RF-21 | Guardar reglas de permiso por proyecto: más frenos o comandos permitidos | permisos | Aplican igual a cualquier IA; se ven y se quitan; ninguna permite algo de la lista |
| RF-22 | Guardar decisiones que toda IA debe conocer | contexto | Aparecen en cada paquete y se pueden editar |
| RF-23 | Encontrar y retomar worktrees a medias | git | Los lista con su estado y abre un hilo sobre el elegido |
| RF-24 | Recuperarse de un cierre inesperado | hilos | Al abrir, todo turno interrumpido queda marcado y se puede continuar |
| RF-25 | Elegir modelo, esfuerzo y modo | motores | Las opciones son las que informa cada CLI y el siguiente turno usa las elegidas |
| RF-26 | Ver cuánto contexto lleva usado un hilo | motores | Un medidor aparte de la cuota; sin dato dice «no disponible» |
| RF-27 | Ver las ventanas de 5 horas y semanal de cada IA | cuotas | Se ven, con su reinicio, las que el motor informe; no se inventan las que no |
| RF-28 | Seguir solo al volver la cuota, con opción de cancelar | hilos | Se ve la hora; el hilo continúa solo y, si se cancela, no continúa |
| RF-29 | Cambiar los ajustes desde una pantalla | nucleo | Un cambio sigue ahí al cerrar y abrir la app |
| RF-54 | Adjuntar archivos, carpetas y enlaces al proyecto y elegir qué IAs los reciben | contexto | Una IA apagada para un archivo no lo recibe ni ve su nombre |
| RF-55 | Fijar lo que viaja siempre y ver cuánto ocupa | contexto | Lo fijado llega en cada hilo nuevo; el tamaño aparece antes de fijarlo |
| RF-56 | Ver qué ocupa la conversación y liberar espacio | contexto | Las partes suman el total; lo estimado se marca; si no hay desglose se ve solo el total |
| RF-64 | Ver el entorno y los resultados del proyecto | hilos | Se ven carpeta, rama, conectores y archivos creados, con la IA que los hizo |
| RF-57 | Medir tokens de entrada, salida y caché por turno, IA y modelo | consumo | El mismo turno nunca se cuenta dos veces; un dato ausente dice «No disponible» |
| RF-59 | Medir cuánto trabaja cada IA, cuánto tarda y cuánto espera | consumo | Trabajo más esperas suman el turno; el tiempo de reloj cuenta una vez lo simultáneo |
| RF-47 | Animaciones que respetan «reducir movimiento» | app/src/ui | Con esa opción del sistema activa, nada se mueve solo |

## Etapa 2: hilos

| Código | Requisito | Módulo | Se cumple cuando… |
|---|---|---|---|
| RF-30 | Proponer hilos desde el chat principal | hilos | La persona ve y ajusta objetivo e IA antes de abrirlos |
| RF-31 | Dar a cada hilo su worktree y su rama | git | Dos hilos nunca escriben en la misma carpeta |
| RF-32 | Trabajar en varios hilos a la vez | hilos | Hay un tope configurable; lo que excede espera su turno |
| RF-33 | Compartir el contexto principal con cada hilo | contexto | El hilo recibe objetivo, decisiones y memoria, no toda la charla |
| RF-34 | Entregar un resumen al terminar | hilos | Aparece en el chat principal con enlace a sus cambios |
| RF-35 | Reunir en Inicio lo que necesita a la persona | permisos | Una sola lista junta permisos y preguntas de todos los hilos, aparte de lo que trabaja solo |
| RF-36 | Cerrar un hilo sin perder trabajo | git | No se borra un worktree con cambios sin guardar |
| RF-37 | Que la IA principal pida ayudantes de otras IAs y se vea por qué se eligió cada una | delegacion | Cada ayudante muestra IA, modelo y motivo; no puede delegar ni tener más permisos que quien lo pidió |
| RF-38 | Editar, ordenar y apagar las reglas de reparto | reparto | Cambiar una regla cambia la siguiente elección, y se ve cuál se aplicó |
| RF-39 | Detener un ayudante o cambiar su IA | hilos | Al detenerlo no quedan procesos; al cambiarlo queda un nudo |
| RF-43 | Archivar, borrar con copia de seguridad y restaurar un worktree | git | Lo borrado se restaura con los mismos archivos |
| RF-48 | Aprender del uso y ajustar solo el reparto donde las IAs empatan | aprendizaje | Con Antigravity encendida y cuota libre, pasa a documentar; se avisa el motivo; apagada en el proyecto, nunca recibe nada |
| RF-49 | Preguntar una vez antes de un ajuste que pueda bajar la calidad | aprendizaje | Sin respuesta no cambia nada; aceptado, sigue solo |
| RF-53 | Ver, deshacer, pausar y borrar lo aprendido | aprendizaje | Al deshacer vuelve la conducta anterior; al borrar no queda ningún conteo del proyecto |
| RF-58 | Comparar el consumo con su equivalente por API | consumo | Usa el precio de la fecha del turno, aclara que no es lo pagado y dice qué quedó sin precio |
| RF-62 | Ver el consumo global, por proyecto o hilo, y por IA, modelo, esfuerzo, tarea y horario | consumo | Las partes de cada agrupación suman el total; se exporta sin nombres de hilos ni rutas |
| RF-63 | Pausar y borrar lo medido | consumo | En pausa no se guarda nada; al borrar no queda ninguna fila |

## Lo que se agregó con la etapa 3

Salen de lo que [MiguelRumbo] pidió el 2026-12-24 al ver otra app: estados en la lista de hilos, panel derecho con pestañas y comparar IAs (ya era RF-61). El teléfono queda al final de todo el desarrollo.

| Código | Requisito | Módulo | Se cumple cuando… |
|---|---|---|---|
| RF-66 | Ver qué tan ocupada está la computadora | nucleo | CPU, tarjeta de video, memoria y disco se leen solo con el panel a la vista; lo que el sistema no informa dice «No disponible» |
| RF-67 | Ver en la lista cómo va cada hilo | hilos | Cada uno lleva marca y palabras; lo que urge va primero, nada se mueve bajo el cursor y «sin ver» sobrevive a reiniciar |
| RF-68 | Ver en cada hilo su conversación, sus cambios, la vista previa y la terminal | app | Se maneja con teclado, y cada hilo abre en su conversación |

## Etapas 3 a 6: en grandes rasgos

El detalle está en los planes de la [etapa 3](planes/2026-12-24-etapa-3-git-y-github.md), la [4](planes/2026-12-24-etapa-4-capacidades.md), la [5](planes/2026-12-24-etapa-5-pipelines.md) y la [6](planes/2026-12-24-etapa-6-alcance.md).

| Código | Requisito | Módulo | Etapa |
|---|---|---|---|
| RF-40 | Ver cambios, ramas, commits y worktrees | git | 3 |
| RF-41 | Ver, crear y actualizar pull requests, revisiones e issues | github | 3 |
| RF-42 | Mapa visual de worktrees y ramas. Se cumple cuando cada worktree aparece con su rama, hilo y estado | git | 3 |
| RF-44 | Varios repositorios en un proyecto. Se cumple cuando dos repositorios se ven y se trabajan dentro del mismo | proyectos | 3 |
| RF-45 | GitHub con veredicto. Se cumple cuando cada pull request dice «listo para unir» o qué falta | github | 3 |
| RF-46 | Vista previa con notas sobre elementos. Se cumple cuando la IA recibe el elemento señalado y su nota | navegador | 3 |
| RF-65 | Importar el consumo anterior a Malacate. Se cumple cuando se eligen los proyectos, solo se leen números y se dice qué falta | consumo | 3 |
| RF-50 | Administrar MCP, skills y plugins de todas las IAs en una vista | capacidades | 4 |
| RF-51 | Definir agentes reutilizables que funcionen con varias IAs | agentes | 4 |
| RF-52 | Buscar, corregir y borrar la memoria compartida | contexto | 4 |
| RF-60 | Definir y correr pipelines con pasos y aprobaciones | pipelines | 5 |
| RF-61 | Comparar dos IAs en la misma tarea sin ver cuál es cuál | comparaciones | 5 |
| RF-73 | Guardar por qué se eligió un trabajo, con lo que se vio | contexto | Nada se guarda sin que la persona lo pida, ni sin decir qué se vio |
| RF-74 | Ensayar una regla antes de dejarla fija | comparaciones | La misma IA trabaja con y sin ella, se elige sin saber cuál la llevaba y ninguna otra la recibe |
| RF-75 | Escribir en una terminal dentro del hilo | terminal | Abre en la carpeta del hilo solo cuando la persona lo pide, las IAs no la ven y al cerrar no queda nada corriendo |
| RF-76 | Programar trabajo que empieza solo | agenda | Empieza una vez a su hora con la app abierta, nunca publica ni acepta permisos, y dice por qué se saltó una vez |
| RF-77 | Contestar con botones lo que una IA pregunta | permisos, motores | La respuesta llega a la IA en el mismo turno; en ningún modo se contesta sola, y una pregunta secreta se niega |
| RF-78 | Leer la respuesta mientras se escribe | motores, hilos | El texto aparece a pedazos, una sola vez, y nunca se guarda un secreto partido |
| RF-79 | Mandar imágenes con un mensaje | hilos, motores | Llegan a la IA que contesta y a la que releva, sin los datos ocultos de la foto; si una no puede verlas, se dice |
| RF-80 | Pedir la respuesta con una forma fija | motores, hilos, pipelines | La revisión de un pipeline trae su veredicto y su lista sin leerlos del texto; la IA que no sabe hacerlo sigue sirviendo |
| RF-81 | Seguir una conversación por otro camino | hilos, git | El hilo nuevo trae la conversación y los archivos de ese turno, el original no cambia y lo gastado no se cuenta dos veces |
| RF-82 | Usar el revisor que trae una CLI | motores, hilos | Solo empieza cuando la persona lo pide, no cambia archivos ni toca la conversación de esa IA, y lo que dijo llega a la que sigue |
| RF-83 | Respaldar los datos y volver a un respaldo | nucleo, app | Hay uno al día y otro antes de actualizar; al volver, lo de ahora se guarda; una base dañada no impide abrir |
| RF-84 | Entrar a una página con una contraseña guardada que la IA no ve | credenciales, navegador, permisos | Va cifrada; la persona elige cada vez, solo para el sitio exacto; no aparece en la conversación, la base ni los registros aunque la página la repita |
| RF-85 | Avisar de una versión nueva de Malacate e instalarla con un botón | github, app | Solo se instala si la persona lo pide; un archivo cambiado, con otra firma o de una versión anterior no se instala; sin red o sin sesión no molesta |
| RF-86 | Detectar los archivos de IA de un proyecto e interpretarlos | instrucciones, permisos, agentes | Al agregarlo se enseñan sin gastar; interpretarlos pide un sí y dice cuánto; los archivos no cambian, y nada vale hasta que la persona lo enciende |
| RF-87 | Contar cuántas veces lee cada IA esos archivos | instrucciones, motores, hilos | Se separa lo que cargó sola, lo que abrió y lo que le dio Malacate; lo que una IA no informa se dice y nunca es cero |
| RF-88 | Desglosar el consumo por skill, plugin, conector (MCP) y subagente | consumo, motores, hilos, app | Dice en qué proyecto y quién lo usó; aclara que las filas no suman el total; si la IA no informa los tokens dice «No disponible» y no los reparte; solo guarda nombres |
| RF-90 | Encerrar a las IAs, sus conectores y sus comandos con un bloqueo del sistema | aislamiento, motores, capacidades, pipelines | Con claves de mentira, ninguna forma conocida de leerlas o sacarlas pasa en Linux ni en Windows; donde no hay bloqueo, la pantalla lo dice |
| RF-91 | Elegir por proyecto hasta dónde alcanzan | aislamiento | Hay cuatro modos, cada uno hace lo que dice, y la persona abre solo la carpeta, el sitio, el puerto o la variable que nombra |
| RF-70 | Dejar que una IA use un navegador dentro de la app. Se cumple cuando abre, lee, pulsa y escribe en una ventana vacía a la vista, fuera de este equipo pregunta cada paso y la persona puede tomar el control | navegador | 6 |
| RF-71 | ~~Mandar un trabajo a la nube de una IA~~. Retirado por [MiguelRumbo] el 2027-01-01 ([ADR 0072](adr/0072-rediseno-simple-con-imagen-y-vidrio.md)); lo que ya se mandó se dice una vez, con su enlace | nucleo | 6 |
| RF-72 | Dejar que una IA use la ventana de otra app. Se cumple cuando la persona elige cuál, la IA solo ve esa, pregunta otra vez antes de borrar, enviar, comprar o cerrar, no actúa sobre algo que cambió y mover el ratón la detiene | escritorio | 6 |

## Extensiones

| Código | Requisito | Módulo | Se cumple cuando… |
|---|---|---|---|
| RF-92 | Prender y apagar extensiones, y decidir qué puede usar una IA | extensiones, permisos | Vienen apagadas; apagada no hace nada aunque se le pida; una IA solo ve lo prestado, y todo cambio pregunta, también en Acceso completo |
| RF-93 | Administrar los contenedores de Docker | docker | Se ven, encienden, detienen y leen, y se ejecuta un comando dentro; quitar pregunta y nunca borra volúmenes; sin Docker, dice qué falta |
| RF-94 | Conectarse a una base de datos y ejecutar consultas | bases | PostgreSQL, MySQL, MariaDB, SQLite y DynamoDB; en «solo leer» la base impide cambiar algo aunque la consulta lo disimule; la contraseña no queda en ningún archivo |
| RF-95 | Dejar que cada IA use sus propios permisos y poner encima un filtro que no se apaga | permisos, motores, delegacion | Con la CLI de verdad y un modelo de mentira: publicar y leer una clave no ocurren en ningún modo sin un sí; crear un archivo en Auto no pregunta; con el filtro roto, nada corre |
| RF-96 | Usar OpenCode, con modelos de este equipo o de internet | motores, aislamiento, app | Cada modelo dice si trabaja aquí o manda lo que lee a internet; sin elegir uno, nunca usa por su cuenta uno de internet; si el modelo no tiene espacio para trabajar, lo dice antes de empezar |
| RF-97 | Usar GitHub Copilot con la sesión de la persona | motores, aislamiento | Trabaja en los cuatro modos con el filtro puesto; en Windows, solo en proyectos en Abierto, y dice por qué; si algo del proyecto lo apaga o corre programas por su cuenta, no se abre y dice qué es |
| RF-98 | Decir de una IA sin límite propio por qué no se ve su cuota | cuotas, app | Lo explica, sin mostrarlo como una falla |
| RF-99 | Usar Antigravity en Windows | motores, aislamiento, hilos, app | Trabaja en los cuatro modos en un proyecto en Abierto, con el filtro puesto; en los demás no se abre, se dice por qué y el relevo se la salta; si el filtro falla, la acción no se hace |
| RF-100 | Que cada IA sepa qué puede hacer con Malacate | hilos, proyectos, app | La recibe la primera y la que releva, una vez por conversación; la persona la lee y agrega lo suyo por proyecto |
| RF-101 | Que el chat principal planee y abra los hilos solo | delegacion, hilos, proyectos, app | Hasta 5 por turno, cada uno en su copia; dos partes no cambian el mismo archivo; en Plan, con un modelo de este equipo o si la persona lo prefiere, solo propone |
| RF-102 | Que los hilos entreguen solos y el chat principal siga | hilos, app | Una vez por tanda y hasta 5 veces por mensaje de la persona; luego se detiene y lo dice; cerrar la app no repite nada |
| RF-103 | Que el chat principal vea, corrija y detenga hilos | delegacion, hilos, app | Solo los de su proyecto; se ve quién escribió; nunca con más libertad que él; lo que detuvo la persona no lo reanuda |
| RF-104 | Ver en la barra cómo van tus IAs, en un solo lugar | app | Enseña la que va más llena; si alguna se quedó sin cuota, lo dice |
| RF-105 | Ver lo que lleva en el mes una IA sin límite propio, con un tope que pone la persona | app, consumo | Es lo que contó Malacate y lo dice; sin dato no hay medidor; el tope avisa y no detiene |
| RF-106 | Un aviso del sistema si un hilo termina, se detiene o falta la persona, con Malacate detrás | app | Al frente no avisa; lo que llega junto sale en uno; no lleva lo que dijo la IA; se apaga |
| RF-107 | Deshacer los cambios de archivos del último turno, y rehacerlos | git, hilos | Antes enseña cuáles; no toca commits ni lo ignorado; si falla, todo queda como estaba; la IA se entera |
| RF-108 | Buscar con Ctrl+K un proyecto, un hilo o algo que se dijo, y llegar a ese turno | hilos, app | Sin distinguir acentos ni mayúsculas; lo más nuevo primero; no busca en hilos a ciegas ni en la papelera; no gasta |
| RF-109 | Un comando por proyecto deja lista la copia de cada hilo nuevo | proyectos, hilos | Lo escribe la persona; corre una vez, antes de la IA y con su bloqueo; si falla, el hilo sigue y se dice; nunca en un hilo que nace de un pull request |
| RF-110 | Un hilo queda encargado de su pull request y corrige si algo falla | agenda, github, hilos | Mira cada 5 minutos; una vez por problema y hasta 3 veces; no interrumpe, no publica y no une; no escribe por lo que GitHub no empezó; lo de GitHub va como dato, y en un repositorio público lo que escriben lo lee la persona |
| RF-111 | Que ningún programa que abre Malacate muestre una ventana de terminal | nucleo, motores | En Windows, abrir la app, consultar las IAs y trabajar no hacen parpadear ninguna consola |
| RF-112 | Que las IAs sigan con la ventana cerrada | app | Con la X siguen los turnos, la agenda y la espera de cuota; un icono junto al reloj dice qué pasa, trae la ventana y cierra del todo; abrir Malacate otra vez trae la que ya estaba; se apaga en Ajustes |
| RF-113 | Que la IA que releva pueda leer la conversación completa | delegacion, contexto, hilos | El paquete lo dice; lee por partes, un turno con lo que respondió cada acción, o busca; sin secretos ni lo que no recibe; una a ciegas no la tiene |
| RF-114 | Que un hilo empiece solo cuando acaben otros, desde lo que dejaron | hilos, delegacion, app | Lo pide el plan o la persona; si chocan o uno no termina no empieza y se dice; sigue al cerrar y abrir la app; el principal despierta una vez, al final |
| RF-115 | Que compilar y probar vaya por turnos entre hilos y pipelines | nucleo, hilos, pipelines, ajustes, app | En orden de llegada, visible en la conversación, hasta 15 minutos; se suelta al acabar o mientras la persona contesta; se ajusta de 0 a 4 |
| RF-116 | Que la persona pueda seguir escribiendo mientras las IAs trabajan, y se le cuente cada hilo que acaba | motores, hilos, ajustes, app | El mensaje entra al turno en marcha si la CLI lo permite y si no, le toca al acabar; no se pierde ni se repite; el principal cuenta cada hilo, con tope y ajuste |
| RF-117 | Que la IA cuente los cambios de un hilo paso a paso, con fotos de antes y después | hilos, navegador, app | Se pide con un botón y solo lee; dice qué, por qué, cómo probarlo y qué falta; compara las fotos del mismo nombre; avisa si quedó viejo |
| RF-118 | Traer las conversaciones que ya tuviste con cada IA, sin que se crucen entre proyectos | motores, hilos, app | Cada una se ofrece solo en el proyecto de su carpeta; la que no es clara la asigna la persona; las de otro solo se cuentan; entra como hilo aparte, sin salidas de comandos; la original no cambia; no entra dos veces |
| RF-119 | Ver y usar lo que cada IA ya trae en el equipo: skills, agentes, plugins y conectores | capacidades, aislamiento, hilos | De cada cosa se dice de dónde viene y si le llega a su IA; la que su CLI no carga se la da Malacate; ningún plugin lanza programas fuera de los permisos; «Traer» la comparte con las demás |
| RF-121 | Decidir quién manda si `CLAUDE.md` y lo encendido en Malacate se contradicen | instrucciones, motores | Con «Solo lo que enciendas aquí», Claude no recibe los archivos del proyecto; lo apagado que una IA lee de todos modos lo dice; en permisos gana lo más estricto |
| RF-122 | Elegir por proyecto qué conectores de su cuenta usa cada IA | capacidades, motores | Nacen apagados; buscarlos no gasta; cada uso pregunta, también en Auto; ninguna clave pasa por Malacate |
| RF-125 | Al abrir un hilo a mano, Malacate propone el tipo de trabajo y enseña quién lo haría | reparto, hilos, app | Lo propone por lo escrito, sin red ni gastar; si no está claro no propone; la persona lo cambia o lo quita; el hilo lo recuerda en los mensajes que siguen |
| RF-126 | Ver bajo el último turno de un hilo por qué trabajó esa IA, y corregirlo | reparto, app | Otra IA u otro trabajo desde el próximo mensaje; «Siempre» deja una regla de la persona; no repite lo hecho ni gasta |
| RF-127 | Tras dos fallos seguidos de una IA en un hilo, sigue otra | reparto, hilos | Cuentan un error, un turno deshecho y una revisión en contra; no cuenta lo que detuvo la persona ni quedarse sin cuota; nunca cambia a la que ella eligió, y no reintenta sola |
| RF-128 | Un catálogo de modelos y esfuerzos que se actualiza solo | balanceador, github, app | Uno viaja con la app y sirve sin red; se baja el nuevo con la búsqueda de versiones o con un botón; uno raro o más viejo no entra; cada dato dice su fuente y su fecha |
| RF-129 | Cada trabajo tiene un peso, y de él sale cuánto pide | balanceador, delegacion, hilos, app | El puntaje de 0 a 18 da cuatro niveles; con riesgo máximo nunca baja de exigente; lo pone la IA que reparte o se propone por palabras; la persona lo cambia; sin peso vale lo normal de su tipo |
| RF-130 | El balanceador elige IA, modelo y esfuerzo | balanceador, reparto, hilos, app | De las que dan el nivel, la que menos gasta, contando la cuota; lo crítico, a la mejor; dice por qué; lo elegido a mano y las reglas de la persona o aprendidas ganan; Fable solo si se pide; se apaga por proyecto |
| RF-131 | El uso propio corrige lo publicado | aprendizaje, balanceador, hilos | Cuenta lo juntado, lo deshecho y lo que dijo la revisión; no los errores del programa ni la cuota; con menos de 3 casos no cambia nada; se pausa y se borra con el aprendizaje |
| RF-132 | Probar las combinaciones con las IAs de la persona | balanceador, app | Enseña qué mandaría y cuántos mensajes antes de mandar; nunca pasa del tope ni sale sola; las mismas preguntas para todas; descarta pronto; se detiene; lo aprendido se puede olvidar |
| RF-133 | Ver los complementos, conectores y skills que cada IA ya trae de su cuenta, sin pedirlo | capacidades, motores, app | Salen al entrar a la pantalla, de todas las IAs instaladas; no gasta mensajes; si no se sabe, dice qué falta: instalarla, iniciar sesión o volver a revisar |
| RF-134 | Ajustes para toda la app y otros para cada proyecto | app | Permisos, conectores y skills viven en los ajustes del proyecto; lo demás, en Ajustes; ninguna opción sale en dos lados |
| RF-135 | Pulsar un proyecto en la barra lo abre | app | Desde cualquier pantalla, también desde Ajustes y Consumo, y también el que ya estaba elegido |
| RF-136 | Una guía para instalar cada IA e iniciar sesión | app | Comando oficial de instalación y de sesión para Windows y Linux, y su página; OpenCode, también sin cuenta; se copian y Malacate no corre ninguno |
| RF-137 | Elegir la imagen de fondo, su hora y qué tan denso es el vidrio | ajustes, app | Cinco imágenes o ninguna; sigue la hora del equipo o la que se fije; lo que ya estaba elegido se conserva; con «Menos transparencia» no hay vidrio |
| RF-138 | Cambiar el nombre de un hilo | hilos, app | Su carpeta, su rama y su conversación siguen igual; el chat principal no lo tiene |

## Cómo debe comportarse

| Código | Requisito | Se comprueba con… |
|---|---|---|
| RNF-01 | **Local primero:** conversación, memoria y configuración viven en la computadora | Prueba sin red: todo se puede consultar |
| RNF-02 | **Sin credenciales:** la app no lee, guarda ni transmite claves de las IAs | Revisión de seguridad por etapa |
| RNF-03 | **Fallo cerrado en lo delicado:** una acción de la lista de frenos, o una comprobación con error, no se ejecuta sin aprobación | Pruebas negativas en `permisos` |
| RNF-04 | **Nada se pierde:** se guarda antes de actuar | Pruebas que cierran el proceso a mitad del turno |
| RNF-05 | **Módulos aislados:** ninguno depende de las tripas de otro | Revisión automática de dependencias |
| RNF-06 | **Módulos apagables:** los opcionales se apagan sin romper la app | La app arranca con cada uno apagado |
| RNF-07 | **Pruebas sin gastar cuota:** todo se prueba con motores simulados | Las pruebas pasan sin CLIs instaladas |
| RNF-08 | **Linux y Windows:** primero Ubuntu, después Windows 11 | Compilación y pruebas en ambos |
| RNF-09 | **Conversación larga fluida:** 10,000 eventos sin trabarse | Con todo cargado: 200 eventos más o uno nuevo, menos de 250 ms; escribir y desplazarse, menos de 100 ms por cuadro en el 95 % ([medición](modulos/hilos.md#conversaciones-largas)) |
| RNF-10 | **Accesible:** se usa con teclado, contraste AA y sin depender solo del color | Revisión de cada pantalla |
| RNF-11 | **Español primero:** los textos quedan en un solo lugar para traducirlos | Sin textos sueltos en los componentes |
| RNF-12 | **Datos que evolucionan:** cada cambio de base de datos lleva migración | Prueba que abre una base de la versión anterior |
