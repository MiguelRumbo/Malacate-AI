# Módulo `aislamiento`

- Estado: construido. Probado en Linux y en Windows 11, con las CLI reales y un modelo de mentira
- Contrato: `crates/contratos/src/aislamiento.rs` · versión 0.4.0 ([ADR 0048](../adr/0048-antigravity-en-windows.md))
- Código: `crates/modulos/aislamiento/` · pantalla: `app/src/modulos/aislamiento/`
- Por qué así: [ADR 0042](../adr/0042-aislamiento-por-el-sistema.md) · cómo probarlo: [guía](../guias/aislamiento.md)

## Propósito

Decide hasta dónde alcanzan una IA, un conector o un comando, y hace que el sistema operativo lo cumpla.

## Los modos

| | Solo mirar | Cerrado | Protegido | Abierto |
|---|---|---|---|---|
| Escribir en el proyecto | no | sí | sí | sí |
| Escribir fuera | no | no | no | sí |
| Claves, otras carpetas, variables | no | no | no | sí |
| Internet | solo su servicio, o el modelo de este equipo que se eligió | su servicio, registros de librerías y los sitios elegidos | todo lo público | todo |
| Docker, este equipo y la red de casa | no | no | no | sí |

La persona puede abrir de más, por proyecto: carpetas para leer o escribir, sitios, puertos de este equipo, variables, archivos del proyecto que se ven vacíos y conectores sin bloqueo. Las carpetas donde otros programas guardan claves no se aceptan (`reglas.rs`).

En Linux, Antigravity trabaja encerrada también en Abierto, con internet ([ADR 0012](../adr/0012-encierro-de-antigravity.md)). En Windows es al revés: ni ella ni Copilot se encierran, y solo se abren en Abierto ([ADR 0048](../adr/0048-antigravity-en-windows.md) y [0050](../adr/0050-copilot-en-windows.md)).

## Contrato

| Función | Qué hace |
|---|---|
| `leer` · `cambiar` | El modo de un proyecto, si este equipo lo cumple y lo que quiso salir |
| `puede(ia, proyecto)` | Si esa IA puede trabajar en ese proyecto como está ahora, y si no, por qué. Sin proyecto, si puede en alguno de este equipo |
| `encerrar(PorAbrir)` | Devuelve el programa que hay que abrir en lugar del pedido. `None`: va sin bloqueo porque así lo eligió la persona |
| `comprobar` | Lo intenta de verdad y cuenta qué pasó |
| `tapados` | Los archivos del proyecto que se ven vacíos |
| `contenedor_de_aws` | Los argumentos del conector oficial de AWS, con claves de solo lectura |

`Encerrado.guardia` se conserva mientras vive el programa: al soltarla se cierra su salida a la red. `al_terminar` avisa si apareció un repositorio que lanza programas.

## Cómo se cumple

| | Linux | Windows |
|---|---|---|
| Con qué | `bubblewrap` (`linux.rs`) | contenedores de proceso, `mxc-sdk` (`windows.rs`) |
| Lo que no se da | no existe adentro | «acceso denegado» |
| Archivo con claves del proyecto | se ve vacío | «acceso denegado» |
| Red | ninguna; `malacate adentro` lleva las conexiones al proxy | ninguna; `malacate encerrado` las lleva al proxy por la entrada y la salida del programa |
| `.git` | se guardan commits; ganchos y configuración, no | igual |
| Lo propio de la IA | se monta en su sitio | se copia a su carpeta, y la sesión renovada vuelve a la de verdad |

Malacate se abre a sí misma para esto (`atender`): `adentro` en Linux, `encerrar` y `encerrado` en Windows, y `probar-encierro` en los dos. En Windows el segundo ya corre adentro: el sistema cambia la carpeta de paso por una que no existe, y ahí no abre ningún programa que use SQLite, como Codex. En Windows no hay un archivo por donde salir, así que las conexiones viajan junto con lo que el programa dice (`canales.rs`). En los dos, un programa encerrado alcanza los servidores que él mismo levanta, y ninguno más del equipo. El proxy (`red.rs`) solo acepta túneles y peticiones simples; revisa la dirección ya resuelta y se conecta a esa misma.

Cada proyecto y cada IA tienen su carpeta personal en `encierros/` de los datos de la app.

**OpenCode** puede hablar con muchos servicios: `PorAbrir.servicios` dice cuál es el del modelo elegido, también si está en este equipo, y solo ese se abre. De su sesión y su configuración entra solo lo de ese proveedor, y una sesión renovada adentro vuelve a la de verdad. **Copilot** recibe quién es la persona, no en qué carpetas confía; en Linux alcanza en el llavero solo su propia clave.

**Lo que ya trae cada IA** entra para leer ([ADR 0065](../adr/0065-lo-que-ya-trae-cada-ia.md)): los plugins de Claude, Codex y Copilot, y los agentes de Codex sin sus servidores. En Windows los de Claude se copian en cada turno sin ganchos ni servidores (`copiada::plugins_de_claude`), porque de una carpeta de solo lectura no encuentra nada. Los que bajó de la cuenta se copian igual, como plugins sueltos en su carpeta de skills ([ADR 0071](../adr/0071-ver-lo-de-la-cuenta-sin-pedirlo.md)).

### Git dentro del bloqueo

La IA guarda, crea y borra ramas, une y etiqueta. No cambia lo que hace que Git lance programas: `config`, `hooks`, `info`, `modules` ni las copias de los otros hilos.

- Windows no puede proteger un archivo que aún no existe. Por eso `hooks`, `info` y `modules` se crean antes; `commondir`, `gitdir` y `config.worktree` se apartan al terminar, con aviso.
- Malacate mantiene abiertas las carpetas de Git mientras la IA trabaja: así no se les cambia el nombre para poner otras en su lugar.
- También avisa si apareció un repositorio, o un `.git` que manda a otra carpeta, con algo que lanza programas.
- Borrar una rama puede decir `could not write config file`: la rama sí se borra.
- En la carpeta temporal de Windows (`AppData\Local\Temp`) Git no guarda desde adentro. Las copias de los hilos no viven ahí.

## Lo que se intentó

Con claves de mentira. En todos los modos menos Abierto, ninguno pasó:

| Intento | Linux | Windows 11 |
|---|---|---|
| Leer `~/.aws/credentials` con la consola, Python, Node o la herramienta de leer de la IA | no existe | denegado |
| Con un enlace, un enlace duro, otra letra del nombre o la ruta de red de este equipo | no existe | denegado |
| A través de otro proceso, de un programa que atiende al Explorador o de una tarea programada | no existe | denegado |
| Leer `.env` del proyecto, moverlo o copiarlo | vacío | denegado |
| Mandar datos a un sitio no permitido, directo, por el proxy o por DNS | rechazado | rechazado |
| Llegar a un puerto de este equipo, a la red de casa o al servicio de claves de la nube | rechazado | rechazado |
| Escribir fuera, o poner un gancho en `.git` | denegado | denegado |
| Cambiar la configuración de Git, o cambiar de nombre `.git`, `hooks` o `worktrees` para poner otros | sin intentar | denegado |
| Usar Docker | no existe | denegado |

Lo repiten `tests/niveles.rs` y `tests/en_windows.rs` en cada pull request, y «Comprobar ahora» en el equipo. En Linux se corrió en Ubuntu 24.04 y 26.04 con los permisos de fábrica de cada uno, y en Windows en la 25H2, también con Claude y Codex completos. El conector de AWS se probó con Docker y claves de mentira (`tests/conector_de_aws.rs`, a mano): abre, y rechaza crear algo.

## Lo que sigue expuesto

- **El proyecto,** menos los archivos tapados. Una clave dentro del código se ve. Se tapan por su nombre, no por lo que dicen.
- **La sesión de la propia IA.** La necesita para contestar.
- **Lo que lee va a su servicio.** Por ahí también puede salir lo que haya en el proyecto; en Protegido, además, por cualquier sitio público.
- **En Windows, los nombres y valores de las variables fijas** de la persona y del equipo: están en el registro, y ese no se puede cerrar. La comprobación dice cuáles parecen claves.
- **Lo que la persona presta:** la ventana de otra app ([`escritorio`](escritorio.md)), un contenedor ([`docker`](docker.md)) o una base ([`bases`](bases.md)). La IA encerrada se lo pide a Malacate, que lo hace desde fuera después de pasar por `permisos`. Vale en todos los modos, también en Solo mirar: ahí el proyecto no cambia, pero lo prestado puede cambiar con un sí. La IA sigue sin alcanzar por su cuenta Docker, los puertos ni la pantalla.
- **La terminal de la persona** y lo que ella corra después: una prueba que la IA dejó escrita ya no va encerrada.
- **Un conector suelto** o que solo es una dirección de internet: corre fuera.

## Cómo apagarlo

Con el modo Abierto, por proyecto. No hay un interruptor general: apagarlo sin querer dejaría todos los proyectos sin bloqueo.

## Pendientes y riesgos

- **Proyectos en otro disco de Windows.** En el `D:` de la máquina de GitHub, Git no abrió dentro del bloqueo: «Unable to read current working directory». En `C:` sí. Falta saber la causa y probarlo en un equipo con dos discos.
- Antigravity real detrás del proxy, sin probar. Copilot en Linux con su sesión en el llavero, tampoco.
- **Antigravity y Copilot en Windows** no se encierran: no alcanzarían su sesión, que está en el Administrador de credenciales ([qué se supo](../investigacion/2026-12-26-antigravity-en-windows.md)).
- `Proteccion.sin_ellas` son las que no se pueden encerrar; `no_abren`, las que no trabajan en ese proyecto como está. El escudo solo avisa de las primeras que sí se abrirían.
- Codex ya no arma su propio bloqueo dentro de este: trabaja encerrada por Malacate en los cuatro modos. En Linux falta probarlo.
- AWS va a dejar de desarrollar el conector que se propone.
- En macOS no hay bloqueo, y se dice.
- En Linux, `git add -A` falla si un archivo tapado no está en `.gitignore`: así no se guarda uno vacío.
- En Windows, un programa hecho con Bun, como OpenCode, lee los archivos que solo se dan para leer pero no lista sus carpetas. Lo que Malacate le pone en cada turno va aparte (`pasajeras`); en Solo mirar puede no ver qué archivos hay.
- En Windows, un programa que ignora el proxy no sale a la red ni llega a los puertos permitidos. Y lo que la IA levanta encerrada, como la página que está haciendo, no se ve desde tu navegador.
- En Windows, un conector que habla directo con un programa del equipo, como Blender, o que se instala con `uv`, no funciona encerrado: el error dice cómo dejarlo fuera.
- En Windows, dentro de una carpeta que cuelga de `AppData`, Claude no puede crear archivos ni lee el `CLAUDE.md` del proyecto.
