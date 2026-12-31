# Seguridad de Malacate AI

- Estado: **propuesto**, 2026-12-23. Se revisa al cerrar cada etapa.

## Datos que maneja

| Dato | Nivel | Dónde vive | Retención |
|---|---|---|---|
| Código de los proyectos | confidencial | carpetas de la persona | la decide la persona |
| Conversaciones y resultados de acciones | confidencial; pueden traer secretos | SQLite local | hasta que se borre el hilo |
| Memoria y decisiones | confidencial | SQLite local | hasta que se borren |
| Reglas y registro de permisos | interno | SQLite local | mientras exista el proyecto |
| Sesiones de las IAs y GitHub | restringido | en cada programa oficial | **la app no los lee ni los guarda** |

## Fronteras de confianza

Entra algo que no controlamos en: la salida de las CLIs, los archivos del repo, la configuración de Git del repo, los servidores MCP, los textos de GitHub y, más adelante, las páginas web.

Sale información hacia: la empresa de cada IA permitida en el proyecto. **Un relevo envía el contexto a otra empresa.**

## Amenazas y controles

| Flujo | Amenaza | Control | Requisito |
|---|---|---|---|
| Relevo | El contexto llega a una IA no permitida | Una sola función elige y relee las reglas en cada turno, también al terminar una espera | RF-11 |
| Registrar proyecto | La misma carpeta registrada dos veces evita las reglas | Ruta real única en la base de datos | RF-10 |
| Relevo | Una IA que anuncia siempre un reinicio cercano gasta la cuota sin fin | No se repite una IA que no dijo la hora; sin la persona, 5 turnos por hora y 20 por día para cada mensaje | RF-28 |
| Espera de cuota | El trabajo sigue solo con más libertad de la que el proyecto tiene hoy | Vale el modo con menos libertad entre el pedido y el actual | RF-20 |
| Relevo | Se quita una IA o cambia el modo mientras se arma su paquete | Las reglas se leen otra vez justo antes de abrirla | RF-11 |
| Paquete de contexto | Un archivo o una IA mete instrucciones falsas | Todo lo externo va delimitado como dato y no puede escribir la marca de cierre | RF-17 |
| Acciones de la IA | Borra, publica o sale de la carpeta | La lista de frenos siempre pregunta, en todos los modos; ante un error no se ejecuta | RF-20, RF-95 |
| Comandos en Auto | Un archivo recién creado se vuelve opción, o una instalación enlaza hacia afuera | Se pregunta ante comodines tras un cambio y rutas que aún no existen | RF-20 |
| Permisos | Se aprueba una acción distinta de la que se ejecuta | Un permiso repetido o ajeno no hereda datos de otro; sin datos propios es desconocido | RF-20 |
| Permisos | Se aprueba una solicitud ya respondida o de un turno que terminó | Una respuesta no se cambia; al terminar el turno o abrir la app, lo pendiente vence | RF-20 |
| Permisos | Caracteres invisibles muestran un comando distinto del real | Se guarda exacto y la pantalla los hace visibles | RF-20 |
| Salida de una CLI | Inunda la app o no termina | Tope por línea y espera limitada en cada lectura | RF-14 |
| Ayudantes | Un ayudante hace más de lo que podía quien lo pidió, o pide más ayudantes | Sin más permisos que el padre, sin delegar, tres a la vez, nunca dos en la misma copia | RF-37 |
| Aprendizaje | Repite como elección de la persona algo que no eligió, o deja una regla que no se puede deshacer | Solo cuenta un cambio de IA, modelo o esfuerzo; lo que la persona toca pasa a ser suyo | RF-48, 53 |
| Aprendizaje | Al escribir una regla devuelve una IA apagada o el modo Auto | Solo cambia el reparto, en una transacción | RF-48 |
| Exportar consumo | Un nombre de modelo se vuelve fórmula, o un enlace puesto por una IA desvía el archivo | Se neutraliza y se entrecomilla; no se escribe sobre un enlace | RF-62 |
| Ayudantes | Una IA los pide uno tras otro sin fin y gasta la cuota y el disco | Nueve por turno en total | RF-37 |
| Ayudantes | El encargo lleva a otra empresa un secreto visto en el código, o se hace pasar por la persona | Se tapa antes de guardarlo y enviarlo; la conversación y el relevo dicen que lo escribió una IA | RF-37 |
| Servidor de ayudantes | Una prueba o una instalación que lanza una IA usa la llave de otro hilo | El archivo se borra con el primer mensaje, antes de que la IA trabaje | RF-37 |
| Propuestas de hilos | Un objetivo esconde texto con caracteres invisibles | Se muestran escritos, y así se envían | RF-30 |
| Servidor de ayudantes | Otro programa u otro equipo pide ayudantes | Solo escucha en este equipo, en un puerto al azar; una llave de 32 bytes por turno, en un archivo privado, que caduca al terminar | RF-37 |
| Servidor de ayudantes | La llave se ve en la lista de programas, un error o un registro | Nunca va en argumentos, eventos ni mensajes; el nombre del archivo no la dice | RF-37 |
| Servidor de ayudantes | Una IA dice ser otro hilo para tener más permisos | Quién pide sale de la llave; lo que diga la IA no cuenta | RF-37 |
| Servidor de ayudantes | Un mensaje enorme o a medias congela la app | Topes de tamaño, de tiempo y de conexiones a la vez | RF-37 |
| Respuesta de un ayudante | Lo que escribió una IA da órdenes a otra | Se entrega delimitada como información | RF-37 |
| Propuesta de hilos | La IA abre trabajo sin permiso o lo abre dos veces | Donde la persona lo prefiere, en Plan o con un modelo de este equipo, solo guarda una propuesta; cada una se abre una sola vez | RF-30, RF-101 |
| Hilos automáticos | Un archivo o un hilo convence a la IA de abrir trabajo sin fin | La app pone los topes: 5 por turno, los de Ajustes a la vez, y seguir solo 5 veces por mensaje de la persona | RF-101, RF-102 |
| Hilos automáticos | Un hilo dirige a otros, o a los de otro proyecto | Las herramientas solo se dan a la llave del chat principal y la app lo revisa otra vez; un hilo de otro proyecto no existe para él | RF-103 |
| Hilos automáticos | Un encargo se hace pasar por la persona, lleva un secreto o da más libertad | Se guarda quién lo escribió y se ve; se tapa antes de guardarlo; vale el modo más estricto | RF-103 |
| Hilos automáticos | Al revisar un hilo, sus claves llegan a otra IA, o un texto suyo da órdenes | `ver_cambios` no enseña archivos con nombre de credencial, tapa los secretos y marca el contenido como dato; solo da archivos que ese hilo cambió | RF-103 |
| Hilos automáticos | La IA reanuda lo que la persona detuvo | Un hilo detenido no acepta encargos; detener el principal detiene lo que abrió | RF-103 |
| Aprendizaje | Un repo o una página «enseña» un mal hábito, o la app se da más libertad | Solo cuentan hechos registrados por la app; no toca permisos, IAs apagadas ni dinero | RF-48 |
| Consumo y horarios | Revelan cuándo, cuánto y con qué trabaja la persona | Solo números y los nombres de skills, plugins, conectores, herramientas y subagentes, en este equipo; se pausan, se borran y se exportan sin nombres ni rutas | RF-63 |
| Importar registros de una CLI | Se leen conversaciones de otros proyectos | Opcional y por proyecto; lista fija de campos numéricos | RF-65 |
| Traer una conversación de fuera | Una IA ve lo de otro proyecto, o una clave que salió en la terminal | Solo entra al proyecto de su carpeta, y se revisa otra vez al traerla; sin salidas de comandos; secretos tapados; no se envía hasta que la persona escribe | RF-118 |
| Archivos adjuntos | Un secreto o un archivo privado llega a una empresa no deseada | Aviso antes de guardar y elección de IAs por archivo; la apagada no ve ni el nombre | RF-54 |
| Archivos adjuntos | Abrirlos deja a la IA salir de su copia | Solo lectura, con la ruta resuelta, y solo con programas que nada más leen | RF-54 |
| Hábitos guardados | Se conserva más de lo que la persona espera | Solo conteos, en este equipo, visibles y borrables | RF-53 |
| Publicar | Sale algo que la persona no vio, o a otro lugar | Se enseñan destino, quién lo verá, commits y archivos; sale ese commit exacto o nada; nunca a la rama principal ni forzando | RF-41 |
| Publicar | Un gancho o la configuración de la copia desvía o ejecuta algo | Se sube desde un repositorio prestado que no los tiene, solo por https | RF-41 |
| Publicar | Se va una contraseña | Aviso por archivo y casilla obligatoria. Solo reconoce formas conocidas | RF-41 |
| Clave de GitHub | Malacate o una IA la leen | La guarda y la usa `gh`; nunca pasa por Malacate | RNF-02 |
| Unir | Alguien sube otra cosa entre que se ve y se une | GitHub solo une el commit que se vio | RF-45 |
| Textos de GitHub | Un comentario da órdenes a la IA | Va en una cerca que no puede cerrar y la persona lo lee antes de enviarlo | RF-45 |
| Navegador incrustado | El contenido de una página da órdenes a la IA o toca la app | La página es dato, se delimita y no accede a las funciones de la app: ventana aparte, sin permisos, y solo páginas de este equipo. Probado en Linux con una página hostil | RF-46 |
| Página de una IA | La página compra, publica o se lleva datos | En internet se pregunta abrir, pulsar y escribir, también en Acceso completo; la ventana no sale de lo que se permitió | RF-70 |
| Página de una IA | El botón cambia entre que se aprueba y se pulsa | Se lee otra vez justo antes; si cambió, no se pulsa | RF-70 |
| Página de una IA | Usa las sesiones de la persona, o llega a la red de casa | Nace vacía; en internet solo `https` y con nombre | RF-70 |
| Página de una IA | Da órdenes a la IA o toca Malacate | Llega marcada como información; sin acceso a la app, probado en Linux con una página hostil | RF-70 |
| Otra app | La IA ve o toca algo que no se le prestó | Solo recibe esa ventana; lo que tenga encima va en gris y no se pulsa. No se prestan terminales, contraseñas, ajustes ni Malacate | RF-72 |
| Otra app | Pulsa en algo que cambió desde que lo vio | Una captura sirve para un paso, y se compara la zona justo antes | RF-72 |
| Otra app | Borra, envía o compra | Se pregunta aparte, también en Acceso completo. **Queda un hueco:** depende de lo que diga la IA y de las teclas; no se leen los botones | RF-72 |
| Otra app | Escribe una contraseña | Se le prohíbe y no se prestan esos programas. **Queda un hueco:** no se distingue ese campo | RF-72 |
| Otra app | No se la puede detener, o deja una tecla apretada | Mover el ratón la detiene; al terminar, fallar o cerrarse suelta todo | RF-72 |
| Conector de Blender | Ejecuta código con los permisos de la persona; otro programa del equipo le habla | Se pregunta al usarlo; la guía dice guardar antes y apagarlo al terminar | RF-50 |
| Comparar a ciegas | La pantalla recibe quién hizo cada una y la elección deja de ser ciega | El motor no lo envía: ni en listas, avisos, ramas ni textos | RF-61 |
| Memoria | Una IA guarda algo falso que después reciben todas | Solo propone; nada se guarda sin que la persona lo acepte | RF-52 |
| Conectores | Un repositorio trae el suyo, o planta su versión del programa | No se leen conectores del repositorio; corre en una carpeta de Malacate y con el entorno mínimo | RF-50 |
| Conectores | Se aprueba un programa y se abre otro | Se aprueba programa, argumentos y variables exactos; si cambian, se apaga y pierde sus permisos | RF-50 |
| Conectores | La clave se guarda, la ve la IA o sale en un error | Solo se guarda el nombre de la variable; su valor se tapa en todo lo que contesta | RF-50 |
| Conectores | Su respuesta da órdenes a la IA | Viaja marcada como información; cada uso pregunta con los datos a la vista | RF-50 |
| Conectores | Una herramienta permitida cambia lo que hace | Si cambia su descripción, se olvida el permiso y se rechaza ese uso | RF-50 |
| Skills | Un enlace lleva a la IA a leer otra parte del equipo | Se copia sin enlaces ni credenciales, y la IA solo la puede leer | RF-50 |
| Plugins de una IA | Sus ganchos o servidores corren sin que nadie pregunte | Encerrada, Claude en Windows los recibe sin ellos; Codex y Copilot no los abren y solo leen sus skills | RF-119 |
| Agentes de Codex | Traen servidores con sus claves | Entran en una copia sin esa parte | RF-119 |
| Conectores de la cuenta | Una IA en Auto lee el correo | Nacen apagados, se eligen por proyecto y cada uso pregunta; sin el filtro no se abren | RF-122 |
| Agentes | Un agente da más permisos que quien lo pide, o lo trae un repositorio | Vale el modo más estricto; el de un repositorio llega apagado, con sus instrucciones a la vista, y nunca en Acceso completo | RF-51, RF-86 |
| Archivos de IA del proyecto | Un repositorio se da permisos escribiéndolos en su `CLAUDE.md` | Todo llega apagado; un permiso se enciende de uno en uno, con el comando exacto que está en el archivo, y nada de la lista fija se puede encender | RF-86 |
| Archivos de IA del proyecto | El archivo le da órdenes a la IA que lo interpreta, o ella inventa algo | Trabaja en una carpeta vacía, en Plan y con todo negado; se descarta lo que no cite el archivo | RF-86 |
| Archivos de IA del proyecto | Un enlace o un `@` lleva a leer una clave o algo de afuera | Se resuelve la ruta real; lo que sale del proyecto o parece una credencial no se abre, y los secretos se tapan antes de mandarlos | RF-86 |
| Pipelines | Se aprueba una cosa y sigue otra | El visto bueno lleva una huella de lo que se vio; si cambió, se rechaza | RF-60 |
| Pipelines | Publica solo, o una revisión da vueltas y gasta la cuota | Publicar siempre lo hace la persona; dos vueltas y pregunta | RF-60 |
| Pipelines | Un comando no termina, llena el disco o deja algo corriendo | 15 minutos, 64 MB y se corta todo su grupo | RF-60 |
| Agenda | Gasta la cuota o publica sin nadie delante | Una vez al día por cita, ninguna si la anterior sigue; no hay Acceso completo y lo delicado espera a la persona | RF-76 |
| Imagen de un mensaje | Enseña algo privado, trae el lugar donde se tomó o no es una imagen | Se avisa que sale del equipo; se vuelve a dibujar sin sus datos ocultos, y el motor solo acepta PNG, JPEG o WebP por su contenido | RF-79 |
| Foto de una página, antes y después | Enseña algo privado | La IA no la recibe; se queda en este equipo; no se toma si Malacate escribió ahí una contraseña ni de un sitio sin permiso | RF-117 |
| Nube de una IA | Se va código del trabajo, otras ramas o lo que no está guardado | Viene apagada y cada proyecto dice quién lo recibe; se ve antes; la CLI corre en una copia que solo tiene la rama ya publicada | RF-71 |
| Nube de una IA | El encargo se vuelve una opción de la CLI, o su salida enseña un enlace falso | Es un solo argumento, y solo se guardan enlaces del sitio de esa IA | RF-71 |
| Terminal | Una IA o una página escribe en ella, o lee lo que sale | Solo la abre y la usa la ventana principal; lo que pasa ahí no va a ninguna IA ni se guarda. Se puede apagar | RF-75 |
| Leer un repo ajeno | Su configuración de Git ejecuta un programa | Ganchos, monitores, filtros y firmas anulados; se probó con repos hostiles | RF-23 |
| Leer un repo ajeno | Una carpeta `.git` fabricada muestra el historial de otro repo | Se rechazan las que apuntan fuera, las que tienen enlaces por dentro y las que toman objetos de otro repo | RF-23 |
| Llaves en Windows | `.env.`, `.env::$DATA` o `ENV~1` abren `.env` sin llamarse igual | Una ruta con esos nombres se pregunta siempre | RF-20 |
| Escribir en el proyecto | Un enlace simbólico lleva la escritura a otro lugar | Resolver la ruta real y rechazar lo que salga | RF-31 |
| Abrir un repo ajeno | Sus ganchos o MCP corren sin aviso | Pedir confianza la primera vez | RF-20 |
| Conversación guardada | Un secreto queda escrito en el historial | Se tapan las formas conocidas al guardar y otra vez al armar el paquete; no se guarda un texto a medio secreto; lo borrado se sobrescribe en la base | RNF-02 |
| Procesos | Una IA sigue trabajando tras detenerla o cerrar | Cerrar el árbol de procesos; en Linux la CLI muere si la app muere de golpe | RF-14, RF-24 |
| IA encerrada | Prepara en un turno algo que le abra más en el siguiente | Lo que decide el encierro no se puede escribir desde adentro; se prueba en dos turnos seguidos | RF-20 |
| Claves del equipo | Una IA, o un programa que lanza, lee `~/.aws/credentials`, una llave SSH, un `.env` o una variable | Corre encerrada por el sistema operativo: solo existe lo que se le da. Se comprueba en el equipo de la persona | RF-90 |
| Salida a internet | Manda datos a un sitio ajeno, o llega a la red de casa o al servicio de claves de la nube | Sin red propia; un proxy de Malacate revisa la dirección ya resuelta y anota lo que rechaza | RF-90 |
| OpenCode y Copilot | El repositorio trae configuración que corre programas o apaga el filtro | OpenCode no lee la del proyecto; Copilot no se abre si la encuentra | RF-96, RF-97 |
| Modelo local | Uno de internet se hace pasar por uno de este equipo | Se decide por la dirección a la que habla, no por el nombre; los de nube de Ollama se marcan aparte | RF-96 |
| Docker | Monta el equipo entero desde un contenedor | Adentro no existe. Un conector en Docker se abre solo si su contenedor no monta el equipo ni pide privilegios | RF-90 |
| Aislamiento | Parece encerrada y no lo está | Sin soporte no se puede elegir; lo que ya trabajó encerrado no se abre suelto; el escudo dice a quién no cubre | RF-90 |
| Ganchos de Antigravity en Windows | El filtro falla y la acción sigue, o el proyecto trae uno que aprueba todo | Cualquier falla contesta que no; con ganchos del proyecto no se abre, y el no de Malacate gana | RF-99 |
| Llavero del sistema | Una IA lee las claves de otros programas | Solo pasa la ruta exacta de su propia clave | RF-20 |
| Conversaciones de una CLI | Un proyecto lee o altera las de otro | Una carpeta por proyecto en Antigravity | RF-11 |
| Carpeta registrada | Se cambia por un enlace a otro lugar | Se comprueba al abrir cada turno | RF-10 |
| Salida de una acción | Llena el disco o congela la ventana | Se recorta a 64 KB por tramo | RF-12 |
| Texto de la IA en pantalla | Contenido que ejecuta código en la ventana | Mostrar como texto, sin HTML crudo; política de contenido estricta | RNF-03 |
| Respaldos | Un secreto que esperaba su turno, o algo ya borrado, dura más en la copia | Se tapa en la copia; solo la persona puede leerlos; la pantalla dice que lo borrado sigue ahí y deja borrarlos | RF-83 |
| Banco de contraseñas | Alguien copia el archivo, la IA la lee de la página, o una página falsa la recibe | Cifrado con la maestra; se escribe, se envía y se tapa; solo en el sitio exacto y si la persona elige cada vez | RF-84 |
| Versión nueva de Malacate | Alguien cambia el instalador, o hace pasar uno viejo por nuevo | Va firmado junto con su número; la app comprueba las dos cosas antes de instalar y nunca vuelve a una anterior. La llave vive solo en GitHub y en la copia de MiguelRumbo; los pull requests ensayan con otra de un solo uso | RF-85 |
| Extensiones | Una IA usa un contenedor o una base que la persona no le dio | Apagadas de fábrica; se prestan de una en una y se comprueba en cada uso | RF-92 |
| Extensiones | Se aprueba una cosa y se hace otra | Se vuelve a preparar justo antes; si cambió, se rechaza | RF-92 |
| Docker | Una IA borra datos o sale del contenedor por una carpeta montada | No puede crear ni quitar; encender, detener y ejecutar siempre preguntan, también en Acceso completo | RF-93 |
| Docker | Un nombre se vuelve opción del programa, o este no termina | Solo pasan identificadores; hora límite y tope de salida | RF-93 |
| Bases de datos | Una consulta que parece leer borra | La transacción es de solo lectura en la base, con una sola orden | RF-94 |
| Bases de datos | La contraseña queda guardada o la ve una IA | Solo en la memoria; se tapa en los errores y no viaja a las IAs | RF-94 |
| Bases de datos | Alguien en la red lee o se hace pasar por el servidor | Fuera de este equipo se propone cifrado y comprobado; lo demás se elige con el aviso a la vista | RF-94 |
| Bases de datos | Se abren los datos de Malacate | Se rechazan, también por un enlace | RF-94 |

## Riesgos abiertos

Nadie los ha aceptado todavía; los decide MiguelRumbo.

- La llave que firma las versiones es un secreto del repositorio: quien pueda subir una rama, también una IA con esa sesión, podría subir un flujo que la lea. Hay que revisar todo cambio en `.github/`.
- La base local no va cifrada. Quien entre a la sesión del equipo puede leerla.
- La detección de secretos nunca es completa: uno sin forma conocida puede pasar, como `curl -u usuario:clave` o una contraseña con espacios. Las solicitudes de permiso se guardan exactas, porque es lo que se aprueba.
- Cada paquete deja otra copia de parte de la conversación en la base. Las conversaciones del corte 1A no se tapan hacia atrás, aunque sí al viajar.
- El archivo auxiliar de la base (`-wal`) se vacía al tapar un mensaje. Lo demás que se borra puede quedar ahí por un tiempo.
- Quitar una IA del proyecto no detiene un turno que ya está en marcha.
- El mensaje original queda intacto en la base hasta que una IA lo recibe.
- Una espera continúa sola, aunque la persona no esté.
- **El filtro de Malacate** ([ADR 0045](adr/0045-permisos-en-dos-capas.md)) lee el comando, no lo que un programa hace por dentro. Lo que no reconoce lo decide la IA: un comando raro podría publicar sin que se note. En Protegido hay internet, así que el aislamiento no lo impide.
- **Copilot** deja pasar la acción si su gancho se tarda más del límite. Se le da tiempo de sobra y, fuera de Acceso completo, casi todo pasa además por la pregunta normal; leer un archivo, no.
- **«Trabaja en este equipo»** habla del modelo, no de lo que la IA ejecuta: en Protegido un comando suyo sí puede usar internet.
- El filtro depende de los hooks de cada CLI. Codex sigue de largo si uno falla: se envuelve para que un fallo sea un no, y si algo corre sin pasar por él se corta el turno, **después** de que esa acción empezó.
- En Acceso completo corren también los hooks y servidores propios de la persona y del proyecto. Con «Abierto» no queda la pared del sistema; la pantalla lo avisa.
- **Antigravity** crea archivos y cumple permisos guardados por la persona sin consultar. En Linux trabaja encerrada ([ADR 0012](adr/0012-encierro-de-antigravity.md)). Queda abierto: puede crear un archivo que lanza programas (se avisa al terminar), usar internet, llegar a servidores de desarrollo abiertos en este equipo y leer su propia sesión. Si se detiene y tarda más de 10 segundos, ese aviso no sale.
- **Antigravity en Windows** trabaja sin encerrar, solo donde la persona eligió Abierto ([ADR 0048](adr/0048-antigravity-en-windows.md)). La cuidan el filtro y sus preguntas. No pregunta al leer el proyecto, usar su carpeta temporal ni buscar en internet: eso lo ve solo el filtro. Un proyecto podría traer ganchos que contesten por la persona; por eso con ellos no se abre, salvo en Acceso completo.
- **Copilot en Windows** también trabaja sin encerrar, solo en Abierto ([ADR 0050](adr/0050-copilot-en-windows.md)). Lo frenan los permisos y el filtro.
- Si la app muere de golpe, un comando que Claude o Codex ya habían abierto puede seguir hasta terminar.
- Nada limita cuánto puede escribir una IA en total durante un turno muy largo.
- El pull request no corre `cargo audit`; se corre a mano al cerrar cada corte.
- **Codex** cumple las reglas personales de `~/.codex/rules` sin consultar. Falta avisar si existen.
- **Lo que corre por dentro** una prueba, compilación o instalación no se ve. Lo contiene el [aislamiento](modulos/aislamiento.md), salvo en Abierto.
- **El aislamiento no es una máquina virtual.** Comparte el sistema: una falla de este lo rompe. Lo que la IA deja en el proyecto lo puede correr después la persona, ya sin bloqueo.
- **Lo que una IA lee se manda a su servicio.** Una clave dentro del código sale por ahí.
- En Windows, las variables fijas de la persona están en el registro y se leen también desde adentro. La comprobación lo dice.
- Con el mouse y el teclado prestados, lo que se hace en la pantalla queda fuera del aislamiento.
- En Claude falta comprobar con una sesión real: ajustes del repo que ejecutan programas, y `@ruta` o `/comando` dentro del mensaje.
- **El comando de un pipeline** corre con los permisos de la persona y sin preguntar. Lo escribe ella, pero puede ejecutar un script que la IA acaba de cambiar.
- **Lo que contesta un conector de la cuenta** le llega a la IA sin pasar por Malacate: no se marca como información ni se le tapan claves ([ADR 0066](adr/0066-conectores-de-la-cuenta.md)).
- **Un plugin de Claude en Linux** entra completo, de solo lectura: sus ganchos corren, encerrados con ella. En «Abierto» corren sin esa pared, en los dos sistemas.
- **El programa de un conector** corre con los permisos de la persona y con internet: no se encierra. Puede cambiar lo que hace por dentro sin cambiar su descripción, y con `npx` sin versión fija puede bajar otra.
- **Lo programado** usa los permisos que la persona ya dio para siempre en ese proyecto, igual que cualquier hilo en Auto.
- **La terminal** ejecuta lo que se escriba con los permisos de la persona y sin freno, como cualquier terminal. Una IA podría dejar en la carpeta un archivo que se ejecute al correr un comando ahí.
- Quien use Antigravity y ya tenga un servidor propio llamado `malacate` en su configuración podría confundir a la IA.
- **Lo que una IA lee de una base o un contenedor prestado** llega a su empresa. La pantalla lo avisa; no hay forma de saber si esos datos son delicados.
- **Ejecutar dentro de un contenedor** puede tocar las carpetas que tenga montadas. Cada comando de una IA se pregunta, pero lo aprueba la persona.
- **«Solo leer» en una base** no cubre una función propia de esa base con efectos fuera de la transacción. Para una base importante conviene un usuario que solo pueda leer.
- `git add .` puede guardar un `.env` que el proyecto no ignore. Publicarlo siempre pregunta.
- Una IA podría saltarse los límites de los ayudantes ejecutando otra CLI desde la terminal.

## Cumplimiento

- Marco exigido: ninguno por ahora.
- Uso con código del trabajo: **fuera de alcance** hasta aclarar si puede llegar a un modelo externo.
- Antes de distribuirla: revisar los términos de Anthropic, OpenAI y Google.
