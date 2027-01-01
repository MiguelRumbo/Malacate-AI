# Lecciones aprendidas de Malacate AI

Errores, supuestos que fallaron y detalles que no estaban previstos, con la regla que los
evita. Reglas en `metodo:lecciones`. Al iniciar sesión se inyecta la **Regla** de cada lección
activa, así que escríbela en una línea que se pueda seguir sola.

Este archivo se edita (subir **Veces**, cambiar **Estado**); la historia queda en git y en
`docs/BITACORA.md`. Estados: `activa` · `promovida → <dónde>` · `obsoleta (<por qué>)`.


## L-0001 · Una carpeta pertenece a un solo proyecto
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** proyectos
- **Qué pasó:** El prototipo aceptaba dos proyectos sobre la misma carpeta, cada uno con reglas distintas.
- **Causa:** La unicidad no estaba en la base de datos.
- **Regla:** Haz única la ruta real en la base de datos, no solo en la pantalla.
- **Cómo detectarlo:** Prueba que registra la carpeta directa y por un enlace simbólico.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0002 · Los mensajes en espera son una cola
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** hilos
- **Qué pasó:** Un mensaje que esperaba cuota se perdía al enviar otro.
- **Causa:** Solo se miraba el último mensaje.
- **Regla:** Guarda los mensajes pendientes en una cola en disco y atiéndelos en orden.
- **Cómo detectarlo:** Prueba que envía tres mensajes sin cuota y espera tres respuestas.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0003 · Leer un repo ajeno puede ejecutar código
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** git
- **Qué pasó:** El prototipo corría `git status` con la configuración del repo.
- **Causa:** `core.fsmonitor` y otros ajustes ejecutan programas.
- **Regla:** Desactiva monitores, ganchos y programas externos en toda lectura de Git.
- **Cómo detectarlo:** Prueba con un repo cuyo `core.fsmonitor` crea un archivo testigo.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0004 · No sigas enlaces simbólicos al escribir
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** git
- **Qué pasó:** El prototipo escribía su historial siguiendo enlaces que podía poner el repo.
- **Causa:** Se usó la ruta sin resolver.
- **Regla:** Resuelve la ruta real y rechaza escribir fuera de la carpeta esperada.
- **Cómo detectarlo:** Prueba con un enlace que apunta fuera del proyecto.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0005 · El contexto ajeno se delimita
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** contexto
- **Qué pasó:** El texto de una acción entraba sin limpiar al paquete y podía crear secciones falsas.
- **Causa:** Se mezclaron datos e instrucciones.
- **Regla:** Delimita como dato todo texto que no escribió la persona.
- **Cómo detectarlo:** Prueba con una acción que contiene un encabezado del paquete.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0006 · El encierro de una CLI se prueba, no se supone
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 2 · **Alcance:** proyecto · **Módulo:** motores
- **Qué pasó:** El modo de Codex «solo la carpeta» leía todo el disco y dejaba publicar en un remoto local.
- **Causa:** Se confió en el nombre del modo y no se midió qué permitía.
- **Regla:** Comprueba con comandos reales qué deja leer, escribir y publicar cada modo antes de ofrecerlo. Pruébalo en dos turnos seguidos y con enlaces: lo que la IA escribe en uno puede abrirle algo en el siguiente.
- **Cómo detectarlo:** `codex sandbox` con lecturas y escrituras fuera de la copia, sin gastar cuota.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0007 · Se protege la carpeta entera, no la lista de archivos que hoy importan
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 2 · **Alcance:** proyecto · **Módulo:** motores
- **Qué pasó:** Con `.git/config` y `.git/hooks` en solo lectura, se podía mover `.git` o crear `.git/commondir`, y Git ejecutó un programa ajeno.
- **Causa:** Se protegieron los archivos conocidos y no lo que se puede crear a su lado o mover por encima.
- **Regla:** Ante una carpeta que da permisos o lanza programas, monta entera en solo lectura y prueba a moverla, reemplazar su carpeta de arriba y crear archivos nuevos dentro.
- **Cómo detectarlo:** Las pruebas de `encierro.rs` corren esos tres ataques con `bwrap` de verdad.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0008 · Un doble de prueba no define lo que significa un evento
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** hilos, motores
- **Qué pasó:** Detener pronto a Codex y continuar perdía el mensaje, con todas las pruebas en verde.
- **Causa:** `hilos` leía `Sesion` como «mensaje recibido»; Codex la mandaba al abrir la conversación. El motor de prueba copiaba la suposición de `hilos`.
- **Regla:** Escribe en el contrato qué garantiza cada evento y pruébalo en cada adaptador, no solo en quien lo usa.
- **Cómo detectarlo:** Interrumpir cada adaptador entre abrir la conversación y enviar el mensaje.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0009 · Un ciclo que gasta cuota lleva un tope propio
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** hilos, reparto
- **Qué pasó:** Con una IA que no decía cuándo volvía y otra que sí, el relevo las probaba por turnos sin fin.
- **Causa:** La lista de IAs ya intentadas se borraba al terminar la espera. Las pruebas cubrían cada caso, no la mezcla.
- **Regla:** Pon un tope a todo ciclo que gaste cuota sin la persona y prueba las combinaciones de respuestas, no cada una sola.
- **Cómo detectarlo:** Una prueba con un motor que siempre llega a su límite y cuenta los intentos.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0010 · Lo pendiente se guarda, no se deduce
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** hilos
- **Qué pasó:** Al reabrir la app en plena espera podía seguir un mensaje viejo en vez del que esperaba.
- **Causa:** El mensaje pendiente se deducía del historial, y varios historiales distintos se veían igual.
- **Regla:** Guarda en disco qué se va a hacer y con qué condiciones; no lo reconstruyas a partir de lo que ya pasó.
- **Cómo detectarlo:** Cerrar y reabrir en cada estado de espera, con un mensaje anterior sin terminar.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0011 · Lo que se cuenta a otra IA lleva su resultado
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** hilos, contexto
- **Qué pasó:** Codex dijo que unas pruebas habían corrido; la persona había negado el permiso.
- **Causa:** El paquete listaba las acciones intentadas sin decir cómo acabaron, y la IA supuso que bien.
- **Regla:** Al pasar trabajo a otra IA, di de cada acción si falló, se negó o quedó a medias.
- **Cómo detectarlo:** Negar un permiso, cambiar de IA y preguntarle si se hizo.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0012 · Lo que se le dice a una IA se comprueba en lo que recibe el modelo
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** motores
- **Qué pasó:** El aviso corregido para Codex no servía al retomar una conversación: el modelo seguía viendo el viejo.
- **Causa:** Codex acepta instrucciones nuevas en `thread/resume` sin error y no se las pasa al modelo. Las pruebas miraban lo que Malacate envía.
- **Regla:** Comprueba con la CLI de verdad y un modelo falso local qué le llega al modelo, en una conversación nueva y en una retomada.
- **Cómo detectarlo:** Un `CODEX_HOME` temporal cuyo `model_provider` apunte a un servidor local que guarde las peticiones. No gasta cuota.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0013 · Que una IA termine no quiere decir que acabó
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** motores, hilos
- **Qué pasó:** Codex no pudo escribir un archivo, no pidió permiso y la app mostró el turno como terminado.
- **Causa:** `Fin` se tomaba del aviso de la CLI, sin mirar si quedó una acción bloqueada.
- **Regla:** Si el encierro bloqueó algo y la IA no pidió permiso, el turno no termina con `Fin`.
- **Cómo detectarlo:** Un motor simulado que choca con el encierro y cierra el turno sin preguntar.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0014 · Lo que no se puede probar en otro sistema, al menos se compila
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** todos
- **Qué pasó:** La app no habría compilado en Windows: faltaba un icono y tres pruebas usaban enlaces de Unix. Nadie lo notó en dos cortes.
- **Causa:** Todos los controles corren en Linux y el soporte de Windows se daba por escrito.
- **Regla:** Al cerrar un corte, revisa los tipos para Windows y di con claridad que eso no es haberlo probado.
- **Cómo detectarlo:** `cargo check --workspace --all-targets --target x86_64-pc-windows-gnu`; pide el compilador de `mingw-w64`.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0015 · Al decidir con dos datos que cambian juntos, el orden de lectura importa
- **Estado:** activa
- **Fecha:** 2026-12-24 · **Veces:** 2 · **Alcance:** proyecto · **Módulo:** hilos
- **Qué pasó:** Borrar un hilo podía mover su carpeta justo cuando la IA empezaba a trabajar en ella. Lo delató una prueba que falló una de cada cinco veces.
- **Causa:** Se leía el estado y después la cola. Si el mensaje salía entre las dos lecturas, ninguna lo mostraba.
- **Regla:** Lee primero el dato de donde sale algo y después el dato a donde llega, o los dos en la misma transacción. Una prueba que falla a veces se investiga; no se repite hasta que pase.
- **Cómo detectarlo:** Una prueba que intenta la acción sin parar mientras el otro lado avanza (`rf_36_nunca_mueve_una_carpeta_donde_empieza_un_turno`).
- **Origen:** docs/BITACORA.md (2026-12-24) · [Claude]

## L-0016 · Lo que mide su hueco no puede ensancharlo
- **Estado:** activa
- **Fecha:** 2026-12-24 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** terminal
- **Qué pasó:** La terminal se achicaba columna por columna, unas 40 veces al abrir, y se comía letras de lo que se escribía.
- **Causa:** Sus columnas ensanchaban el panel del que se calculan las columnas.
- **Regla:** Saca del acomodo lo que se dibuja según el tamaño de su hueco, y mide la letra una sola vez.
- **Cómo detectarlo:** Contar cuántas veces cambia de tamaño al abrir en la ventana de verdad: debe ser una.
- **Origen:** docs/BITACORA.md (2026-12-24) · [Claude]

## L-0017 · Un comando que protege datos se comprueba en cada sistema
- **Estado:** activa
- **Fecha:** 2026-12-24 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** app
- **Qué pasó:** La guía separaba los datos de prueba con `XDG_DATA_HOME`, que en Windows y macOS no se toma en cuenta. Sin el modo simulado, la rama habría abierto y actualizado los datos de siempre.
- **Causa:** Solo se probó en Linux y se escribió como si valiera en todos.
- **Regla:** Lo que decide dónde se guardan los datos lo lee Malacate, y si no lo entiende no abre.
- **Cómo detectarlo:** `rnf_04_unos_datos_aparte_nunca_abren_los_de_siempre`, y leer de dónde saca cada sistema la carpeta.
- **Origen:** docs/BITACORA.md (2026-12-24) · [Claude]

## L-0018 · Lo que da el sistema se prueba con el sistema
- **Estado:** activa
- **Fecha:** 2026-12-24 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** app
- **Qué pasó:** Pegar una captura no hacía nada en Linux, con sus pruebas en verde.
- **Causa:** La prueba inventaba un aviso de pegado completo; el de la ventana de Linux llega vacío.
- **Regla:** Pegar, arrastrar, elegir archivos y abrir ventanas se ven en la ventana de verdad antes de darse por hechos.
- **Cómo detectarlo:** Copiar una imagen de verdad y pegarla en la caja, en cada sistema.
- **Origen:** docs/BITACORA.md (2026-12-24) · [Claude]

## L-0019 · Lo que solo corre al publicar falla al publicar
- **Estado:** activa
- **Fecha:** 2026-12-24 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** app, CI
- **Qué pasó:** La etiqueta `v0.1.0` hizo los dos instaladores y no publicó nada: el paso de las huellas encontró carpetas donde esperaba archivos.
- **Causa:** Al guardar con dos rutas, GitHub conserva las carpetas `deb/` y `nsis/`. Ese paso solo corría con una etiqueta, así que el pull request pasó en verde sin probarlo.
- **Regla:** En un flujo que publica, todo menos el último comando corre también en el pull request.
- **Cómo detectarlo:** El trabajo «Reunir» de `release.yml` debe listar un `.deb` y un `.exe` con su huella en el pull request.
- **Origen:** docs/BITACORA.md (2026-12-24) · [Claude]

## L-0020 · Una ruta se resuelve en un solo lugar
- **Estado:** activa
- **Fecha:** 2026-12-25 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** nucleo, git, permisos
- **Qué pasó:** En Windows no funcionaba Git en ningún proyecto y Auto pedía permiso para cada archivo propio. Las pruebas estaban en verde: solo corrían en Linux.
- **Causa:** `canonicalize` devuelve ahí `\\?\C:\…`, que Git no abre y no es igual a `C:\…`. Se llamaba suelta en más de 30 lugares.
- **Regla:** Toda ruta se resuelve con `nucleo::ruta_real`. La que escribe otro programa, como Git con `C:/…`, se reescribe con el separador del sistema antes de darla a la pantalla.
- **Cómo detectarlo:** `clippy.toml` rechaza `canonicalize`. Correr `cargo test -p hilos` en Windows antes de publicar.
- **Origen:** docs/BITACORA.md (2026-12-25) · [Claude]

## L-0021 · Una pantalla se mira cuando ya terminó de cambiar
- **Estado:** activa
- **Fecha:** 2026-12-25 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** escritorio
- **Qué pasó:** Tras un clic en Blender, la captura enseñaba el menú de antes y el paso siguiente caía en otro lugar. Las pruebas estaban en verde.
- **Causa:** El programa tarda en empezar a dibujar. «Dos capturas iguales» se cumplía antes de que cambiara nada.
- **Regla:** Después de actuar, primero se le da tiempo de reaccionar y luego se espera a que se quede quieto.
- **Cómo detectarlo:** Abrir un submenú en un programa pesado y ver si la captura que vuelve ya lo trae.
- **Origen:** docs/BITACORA.md (2026-12-25) · [Claude]

## L-0022 · La ventana no enseña imágenes escritas como texto
- **Estado:** activa
- **Fecha:** 2026-12-25 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** app
- **Qué pasó:** La vista de lo que ve la IA salía en blanco, y en las pruebas sí estaba.
- **Causa:** La política de seguridad de la ventana solo acepta imágenes propias o `blob:`, no `data:`. Las pruebas no la aplican.
- **Regla:** Una imagen llega a la pantalla como bytes, por un comando, y se dibuja con `ui/Imagen`.
- **Cómo detectarlo:** Verla en la ventana de verdad.
- **Origen:** docs/BITACORA.md (2026-12-25) · [Claude]

## L-0023 · Un aviso llega después de lo que anuncia
- **Estado:** activa
- **Fecha:** 2026-12-25 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** hilos
- **Qué pasó:** `rf_12_guarda_la_respuesta_conforme_llega` falló en GitHub tras un cambio de documentos: faltaba el aviso de `Fin`.
- **Causa:** La app guarda y luego avisa. La prueba esperaba a ver «Listo» en la base y vaciaba los avisos en ese hueco.
- **Regla:** Una prueba que revisa avisos espera a que llegue el último, no a que cambie el estado guardado.
- **Cómo detectarlo:** Una pausa de 20 ms antes de `publicar` la hace fallar siempre.
- **Origen:** pull request 17 (2026-12-25) · [Claude]

## L-0024 · Un encierro se prueba desde adentro, no leyendo sus argumentos
- **Estado:** activa
- **Fecha:** 2026-12-25 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** aislamiento, motores
- **Qué pasó:** Dentro del encierro se veía la carpeta personal completa, con las pruebas en verde.
- **Causa:** Se montaba la carpeta del programa que se abre, y si esa contenía la personal la volvía a enseñar. Las pruebas revisaban lo que se tapaba, no lo que quedaba a la vista.
- **Regla:** Cada cosa nueva que se deja ver adentro pasa por `abre_de_mas`, y el encierro se comprueba intentando leer una clave de mentira desde adentro.
- **Cómo detectarlo:** `rf_90_cada_forma_de_saltarselo…` en Linux y en Windows, y «Comprobar ahora» en el equipo.
- **Origen:** docs/BITACORA.md (2026-12-25) · [Claude]

## L-0025 · Lo que carga una CLI se mide, no se supone
- **Estado:** activa
- **Fecha:** 2026-12-25 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** motores, instrucciones
- **Qué pasó:** Codex nunca recibió el `AGENTS.md` de ningún proyecto abierto con Malacate, y nadie lo sabía.
- **Causa:** Malacate la abre sin confiar en la carpeta, para que el repositorio no le cambie la configuración. Con eso tampoco carga sus instrucciones.
- **Regla:** Antes de contar con que una CLI lee algo por su cuenta, se comprueba con los argumentos exactos de Malacate y un servidor de modelo falso, que no gasta.
- **Cómo detectarlo:** `instructionSources` en Codex y `memoryFiles` en Claude dicen qué cargaron.
- **Origen:** docs/BITACORA.md (2026-12-25) · [Claude]

## L-0026 · Un aviso de la CLI no es un no
- **Estado:** activa
- **Fecha:** 2026-12-25 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** motores, permisos
- **Qué pasó:** El filtro sobre Codex parecía puesto y la acción corría igual: sin marca de confianza no corre, y si falla se ignora. En PowerShell, un programa de ventana ni siquiera se espera.
- **Causa:** Se dio por hecho que un hook que falla detiene. Cada CLI y cada consola lo resuelven distinto, y casi siempre a favor de seguir.
- **Regla:** Todo control que dependa de una CLI se prueba también roto, ausente y tarde, con la orden exacta que corre Malacate. Solo un sí explícito deja pasar.
- **Cómo detectarlo:** las pruebas `rf_95_…` de `motores`, que corren la orden de verdad.
- **Origen:** docs/BITACORA.md (2026-12-25) · [Claude]

## L-0027 · Dentro del bloqueo de Windows, un error puede no ser del programa
- **Estado:** activa
- **Fecha:** 2026-12-25 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** aislamiento, motores
- **Qué pasó:** Todo comando de Claude «fallaba» con 5 aunque saliera bien, y Codex no abría.
- **Causa:** `cmd` se cae al terminar ahí dentro (`0xC0000005`, que recortado es 5), y Node no puede recorrer `AppData`.
- **Regla:** Antes de creer un código de salida desde adentro, se compara con el mismo programa afuera. Las CLI se abren por su ejecutable, no por el guion que las busca.
- **Cómo detectarlo:** un comando que hace su trabajo y aun así dice que falló.
- **Origen:** docs/BITACORA.md (2026-12-25) · [Claude]

## L-0028 · En Windows, las pruebas necesitan la carpeta temporal con su nombre largo
- **Estado:** activa
- **Fecha:** 2026-12-25 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** hilos
- **Qué pasó:** Unas 150 pruebas de `hilos` fallaron sin que nada estuviera roto.
- **Causa:** Git Bash da `TEMP` con el nombre corto (`MIGUEL~1`), y no coincide con la ruta real.
- **Regla:** Al correr pruebas desde Git Bash se fijan `TEMP` y `TMP` con la ruta larga.
- **Cómo detectarlo:** fallan muchas pruebas de rutas a la vez y el mensaje enseña `~1`.
- **Origen:** docs/BITACORA.md (2026-12-25) · [Claude]

## L-0029 · Si el compilador se cae en Windows, compila esa pieza de una en una
- **Estado:** activa
- **Fecha:** 2026-12-25 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** aislamiento, app
- **Qué pasó:** `rustc` se cayó una y otra vez con `mxc-sdk` y `malacate`, y una vez se quedó trabado.
- **Causa:** Falla de `rustc` en esa PC al generar varias partes a la vez. El código estaba bien.
- **Regla:** Si `rustc` termina con `0xc0000005` o `0xc0000409`, agrega `--config 'profile.dev.package.<pieza>.codegen-units=1'` en vez de repetir.
- **Cómo detectarlo:** «could not compile» sin ningún error del código.
- **Origen:** docs/BITACORA.md (2026-12-25) · [Claude]

## L-0030 · Preguntar por un comando no es preguntar por todos
- **Estado:** activa
- **Fecha:** 2026-12-26 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** motores, permisos
- **Qué pasó:** Con todo en «preguntar», OpenCode vació un archivo sin consultar: el comando era `> a.txt`.
- **Causa:** Pide permiso por cada programa del comando. Uno que solo redirige no tiene ninguno.
- **Regla:** Los permisos de una CLI nueva se prueban también con comandos raros: solo una redirección, vacío, con varias líneas.
- **Cómo detectarlo:** `la_cli_de_verdad_con_un_modelo_local`, que corre ese comando con el programa real.
- **Origen:** docs/BITACORA.md (2026-12-26) · [Claude]

## L-0031 · Lo que ya se usó en un equipo esconde fallas de la primera vez
- **Estado:** activa
- **Fecha:** 2026-12-26 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** motores
- **Qué pasó:** OpenCode pasaba las pruebas aquí y en GitHub no contestaba en 90 segundos.
- **Causa:** La primera vez baja 64 MB antes de cargar un plugin. Aquí ya los tenía.
- **Regla:** Una CLI se prueba también con una carpeta personal recién hecha.
- **Cómo detectarlo:** la prueba pasa en el equipo de siempre y se queda esperando en uno limpio.
- **Origen:** docs/BITACORA.md (2026-12-26) · [Claude]

## L-0032 · Una regla de red se mide en el sistema que la aplica
- **Estado:** activa
- **Fecha:** 2026-12-28 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** aislamiento
- **Qué pasó:** En Windows, abrir un puerto en el proxy no alcanzó para que OpenCode llegara a su propio servidor. Permitir puertos con las reglas de la librería abría todos los del equipo.
- **Causa:** Con un proxy puesto, Windows cierra también la vuelta a uno mismo. Sus reglas por puerto no valen para esa vuelta.
- **Regla:** Antes de diseñar sobre una regla de red, un programa encerrado intenta lo propio, lo permitido, lo prohibido e internet, y se anota qué pasó de verdad.
- **Cómo detectarlo:** `rf_96_un_programa_encerrado_llega_a_su_propio_servidor_y_no_a_otro`, en Windows.
- **Origen:** docs/BITACORA.md (2026-12-28) · [Claude]

## L-0033 · Un comando al azar se analiza, no se corre
- **Estado:** activa
- **Fecha:** 2026-12-29 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** permisos
- **Qué pasó:** Para comparar el filtro con Bash real se corrieron comandos al azar, sin programas a la mano. Aun así se multiplicaron los procesos: más de mil, y la PC se quedó sin memoria un momento.
- **Causa:** Causa exacta sin encontrar. Quitar los programas no limita cuántas copias de sí misma abre una consola.
- **Regla:** Compara con el analizador de la consola, que no corre nada; si hay que correrlos, dentro de un contenedor con tope de procesos.
- **Cómo detectarlo:** la prueba usa `eval` o `-c` con texto que nadie escribió.
- **Origen:** docs/BITACORA.md (2026-12-29) · [Claude]

## L-0034 · Lo que se instala desde la app de Claude puede no existir fuera de ella
- **Estado:** activa
- **Fecha:** 2026-12-29 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** motores
- **Qué pasó:** OpenCode y Copilot se instalaron con `npm -g` desde la app de escritorio de Claude y contestaban su versión. Encerrado, OpenCode daba «Acceso denegado», y la persona no los habría encontrado al abrir Malacate.
- **Causa:** Windows guarda aparte lo que esa app escribe en `AppData`, y solo ella y lo que ella abre lo ven.
- **Regla:** En Windows, instala programas y abre la app que se prueba desde la terminal de la persona, no desde la consola del agente.
- **Cómo detectarlo:** la ruta real del archivo pasa por `AppData\Local\Packages`.
- **Origen:** docs/BITACORA.md (2026-12-29) · [Claude]

## L-0035 · Una clase de estilo con nombre común ya puede tener dueño
- **Estado:** activa
- **Fecha:** 2026-12-29 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** app
- **Qué pasó:** El buscador nuevo usó la clase `buscar`, que ya era del buscador de «Cambios» y del de «Contexto». El campo salió angosto y al centro, y sus reglas tocaban a los otros dos.
- **Causa:** Los estilos de todos los módulos valen en toda la pantalla, y las pruebas no los miran.
- **Regla:** Antes de estrenar una clase, búscala en `app/src`. Si existe, usa otra con el nombre del componente.
- **Cómo detectarlo:** `grep -rn "\.nombre\b" app/src --include=*.css` da más de un archivo.
- **Origen:** docs/BITACORA.md (2026-12-29) · [Claude]

## L-0036 · Un repositorio de prueba en la carpeta temporal no deja guardar en Git
- **Estado:** activa
- **Fecha:** 2026-12-29 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** aislamiento
- **Qué pasó:** Codex no pudo guardar un commit y parecía una falla de Malacate. El repositorio de prueba estaba en `AppData\Local\Temp`.
- **Causa:** Desde el bloqueo de Windows, Git no guarda ahí. Ya estaba escrito en `docs/modulos/aislamiento.md`.
- **Regla:** Crea los proyectos de prueba en la carpeta de la persona, no en la temporal.
- **Cómo detectarlo:** `unable to write file … .git/objects … Permission denied`.
- **Origen:** docs/BITACORA.md (2026-12-29) · [Claude]

## L-0037 · Lo que dibuja el sistema cambia de un sistema a otro
- **Estado:** activa
- **Fecha:** 2026-12-30 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** app
- **Qué pasó:** En Linux con tema oscuro, los modos de aislamiento sin elegir parecían elegidos. Las pruebas de la pantalla no lo ven: no dibujan.
- **Causa:** Cada pantalla ponía, o no, el color de acento de sus opciones, y WebKit rellena lo no elegido según ese color.
- **Regla:** El color de opciones y casillas sale de `ui/tokens.css`, no de cada módulo. Una pantalla con controles del sistema se mira en Linux, en claro y en oscuro.
- **Cómo detectarlo:** `lo no elegido no parece elegido en oscuro`, en `reglas.test.ts`, y una captura en cada tema.
- **Origen:** docs/BITACORA.md (2026-12-30) · [Claude]

## L-0038 · Que la app compile no dice que su instalador se arme
- **Estado:** activa
- **Fecha:** 2026-12-31 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** app
- **Qué pasó:** Con el icono junto al reloj, todo pasaba en Linux menos el instalador, que se detuvo al final.
- **Causa:** Al armar el `.deb`, Tauri busca la librería del icono con `pkg-config`. La app la carga al abrirse, y compilarla no la pide.
- **Regla:** Un cambio en las funciones de Tauri se prueba también con `tauri build --bundles`, y lo que pida va en `release.yml`.
- **Cómo detectarlo:** El trabajo «Instalador» corre en cada pull request.
- **Origen:** docs/BITACORA.md (2026-12-31) · [Claude]

## L-0039 · Simplificar una pantalla también quita funciones sin querer
- **Estado:** activa
- **Fecha:** 2027-01-01 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** app
- **Qué pasó:** Al juntar pantallas se perdieron cuatro funciones que nadie pidió quitar: seguir por otro camino desde un turno anterior, entregar un hilo sin cambios, el aviso de «sin bloqueo» y el problema de una IA que sí funciona.
- **Causa:** Las láminas enseñan lo principal, no todo lo que la pantalla ya hacía.
- **Regla:** Al rehacer una pantalla, adapta cada prueba que tenía en lugar de borrarla. Si una función no cabe, va a «Más» o se anota como decisión.
- **Cómo detectarlo:** Una prueba que se quita en un rediseño lleva su porqué en el ADR.
- **Origen:** docs/BITACORA.md (2027-01-01) · [Claude]

## L-0040 · Una ventana quieta siempre parece rápida
- **Estado:** activa
- **Fecha:** 2027-01-01 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** app
- **Qué pasó:** La medida que apaga el vidrio en equipos lentos nunca se habría disparado.
- **Causa:** Contaba cuadros sin que nada se dibujara.
- **Regla:** El rendimiento se mide mientras pasa lo que cuesta: aquí, al desplazarse.
- **Cómo detectarlo:** `rf_137_si_desplazarse_va_lento_el_vidrio_se_apaga_solo`.
- **Origen:** docs/BITACORA.md (2027-01-01) · [Claude]

## L-0041 · `startViewTransition` cierra la ventana en Linux
- **Estado:** activa
- **Fecha:** 2027-01-01 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** app
- **Qué pasó:** Al cambiar de claro a oscuro, la ventana se quedaba en blanco en Linux. Las pruebas de la pantalla no lo ven: su navegador no trae esa función.
- **Causa:** `document.startViewTransition` existe en WebKitGTK 2.52, pero ahí detiene el proceso que dibuja.
- **Regla:** Lo que dibuja el motor web se prueba en la ventana de Linux antes de usarlo, aunque exista. La cortina la hace `barrer`, en `ui/movimiento.ts`.
- **Cómo detectarlo:** `reglas.test.ts` no deja usar `startViewTransition`.
- **Origen:** docs/BITACORA.md (2027-01-01) · [Claude]
