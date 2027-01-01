# Módulo `permisos`

- Estado: construido, con pantalla y reglas por proyecto (corte 1C)
- Contrato: `crates/contratos/src/permisos.rs` · versión 0.14.0
- Código: `crates/modulos/permisos/` · pantalla: `app/src/modulos/permisos/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación

## Propósito

Es la capa de Malacate sobre los permisos propios de cada IA: decide qué acciones esperan a la persona. Reúne en una lista todo lo que espera a la persona.

## Dos capas

[ADR 0045](../adr/0045-permisos-en-dos-capas.md), RF-95.

1. **La de la IA:** decide lo cotidiano con su propio modo ([traducción](motores.md#traducción-de-modos)).
2. **La de Malacate** (`filtro.rs`): mira cada acción antes de que corra, en los cuatro modos. Solo detiene la lista de abajo y los frenos de la persona. No se apaga.

| Modo | Qué significa |
|---|---|
| **Plan** | La IA planea y no cambia el proyecto |
| **Preguntar** | La IA consulta antes de actuar |
| **Auto** (inicial) | La IA trabaja sola y usa su propio criterio para preguntar |
| **Acceso completo** (antes «Sin freno») | La IA no pregunta nada; el filtro sí. Se enciende en los ajustes del proyecto y con aviso |

En el código el último se sigue llamando `Modo::SinFreno`: así los datos guardados no cambian.

### Lo que en Auto siempre se detiene

Y en los demás modos también.
No admite «recordar»:

- Publicar: `push`, pull request, despliegue o envío de mensajes.
- Borrar algo que no se pueda recuperar.
- En Git, solo lo riesgoso: forzar (`push --force`, `branch -D`, `rm -f`, `checkout -f`), tirar cambios sin guardar (`reset --hard`, `clean`, `restore`, `stash drop`), reescribir toda la historia (`filter-branch`) y lo que lanza programas (`rebase --exec`, ganchos y alias). Todo lo demás corre solo, también `commit --amend`, `rebase`, `merge`, `pull` y etiquetas (decisión de MiguelRumbo).
- Tocar archivos fuera de la copia del hilo.
- Usar permisos de administrador o cambiar el sistema.
- Leer credenciales.
- Gastar dinero.
- Cambiar sus propios permisos.
- Correr algo que esconde lo que hace: codificado, armado al vuelo o bajado y corrido al momento.
- Abrir otra IA por su cuenta.

**Lo que el filtro no entiende pasa,** y lo decide la IA (decisión de MiguelRumbo). Lee Bash y PowerShell. Una herramienta que nadie reconoce sí pregunta, y la de un conector también, salvo que la persona la haya permitido siempre.

## Preguntas de la IA

Una IA puede preguntar algo con opciones (`Accion::Preguntar`). Espera a la persona **en todos los modos**. `contestar` guarda la respuesta y `contestado` la entrega una sola vez; aprobar sin contestar devuelve `FaltaContestar`. No crea reglas ni admite «recordar».

## La ventana de otra app

`Accion::Manejar` es un paso en la ventana que la persona prestó ([ADR 0039](../adr/0039-una-ia-usa-la-ventana-de-otra-app.md)). Nunca se recuerda.

| Paso | Qué pasa |
|---|---|
| Pedir la ventana | Pregunta siempre |
| Mirarla | Procede |
| Usarla | Procede; en Preguntar pregunta y en Plan se niega |
| Algo delicado: borrar, enviar, comprar, cerrar | Pregunta siempre, también en Acceso completo |

## Extensiones

`Accion::Extension` dice el paso, dónde y qué. **Ver** qué se prestó siempre procede. **Leer** pregunta solo en Preguntar. **Cambiar** pregunta en todos los modos, también en Acceso completo, no admite «recordar» y en Plan se niega ([ADR 0043](../adr/0043-extensiones-y-docker.md)).

## El freno construido

Es la segunda mirada: solo se usa cuando la propia IA pide permiso, en Plan, Preguntar y Auto. Evita molestar por lo que se sabe seguro. En Auto solo procede lo que se reconoce por completo. Si una parte del comando no se entiende, se pregunta por todo el comando. Los motivos de la lista de arriba sirven para explicar la pregunta, no para decidir. De PowerShell solo entiende cómo encadena: `if ($?) { … }` e `if ($LASTEXITCODE -eq 0) { … }`, y revisa lo de adentro.

| Procede solo en Auto | Pregunta aunque parezca normal |
|---|---|
| Mirar sin cambiar nada: `basename`, `date`, `stat`, `file`, `du`, `test -f`, `cmp`, `sha256sum`, `git blame`, `git worktree list`, pedir la versión de un programa conocido… | `test` con cuentas o variables: hay consolas que ejecutan lo que evalúan |
| Leer, buscar, crear, copiar y mover dentro de la copia | Copiar, mover o redirigir (`>`) encima de un archivo que ya existe |
| `cargo`, `npm`, `pnpm`, `yarn`, `pytest`, `go` y `make` para probar, compilar o revisar | Ejecutar un programa suelto (`python x.py`, `./x.sh`): su nombre no dice si publica o borra |
| `make` sin objetivo o con `all`, `build`, `test`, `check`, `lint` | Cualquier otro objetivo, como `deploy` o `clean` |
| Instalar librerías del registro en el proyecto | Instalar desde una dirección, una carpeta o para todo el equipo; usar después, en el mismo comando, una ruta que aún no existe |
| Git: ver (también `git remote -v`, si la dirección no lleva un token), guardar, `--amend`, ramas, unir, `rebase`, `cherry-pick`, `revert`, `stash`, etiquetas, `fetch` y `pull` del remoto ya configurado | `push`, forzar, tirar cambios, `--no-verify`, `rebase -i`, traer de una dirección escrita en la orden, y `git checkout <archivo>`, que tira lo no guardado |
| `malacate/delegar`, `malacate/estado`, `malacate/resultado`, `malacate/proponer_recuerdo`, que solo deja una propuesta, y las cuatro de hilos, con [sus límites](hilos.md#dirigir-hilos) | Toda conexión a internet y cualquier otra herramienta |

También pregunta por:

- Rutas que salen de la copia, también con `..` o enlaces simbólicos.
- En Windows, los otros nombres de un archivo: `.env.`, `.env::$DATA` o `ENV~1` abren `.env`.
- Contraseñas y llaves (`.env`, `*.pem`, `id_rsa`…), también si una búsqueda en toda una carpeta las alcanza.
- Un token guardado en `.git/config`, si la búsqueda lo alcanza.
- Comandos en segundo plano (`&`), porque seguirían vivos tras el turno.
- Un comodín inicial (`*`, `?`, `[`) después de que el comando ya cambió algo: un archivo recién creado podría volverse una opción.
- Cambios en `.git`, `.claude`, `.codex`, `.vscode`, `.cargo`, `.github/workflows` y otros archivos que dan permisos o lanzan programas.
- Todo, si la carpeta del hilo es la raíz del disco o la carpeta personal.

**Lo que la persona adjuntó** (`Lugar.lecturas`) se puede leer aunque esté fuera de la copia, y nada más: con la acción de leer o con `ls`, `cat`, `head`, `tail`, `wc`, `sort`, `uniq`, `diff`, `sed`, `grep`, `rg`, `find` y los demás que solo miran. También se copia desde ahí con `cp`, hacia un archivo nuevo de la copia. Escribir, entrar con `cd` o usarlo con otro programa pregunta; sus contraseñas también. La ruta se resuelve por completo: un enlace dentro de lo adjunto no lleva a otro lado.

Las copias de los otros hilos del proyecto cuentan como adjuntas: se leen y no se cambian. Las de una comparación a ciegas, no.

En Plan proceden las lecturas y los comandos que solo leen; un comando que cambia algo pregunta y editar un archivo se niega.

## Reglas del proyecto

La persona las ve y las quita en los ajustes del proyecto, Permisos, en «Excepciones», junto a lo que el [aislamiento](aislamiento.md) deja alcanzar. Cada renglón dice de qué clase es; se guardan por separado, como antes. Valen igual para cualquier IA.

| Clase | Cómo nace | Qué hace |
|---|---|---|
| **Freno** | La persona escribe palabras de un comando o una ruta | Pregunta si aparecen en el comando, la carpeta o la ruta, sin distinguir mayúsculas ni comillas |
| **Permiso** | «Permitir siempre este comando», al responder una solicitud | Ese comando exacto procede en Auto, desde la carpeta del hilo |
| **Herramienta** | «Permitir siempre esta herramienta», al responder por un conector | Esa herramienta de ese conector procede en Auto, con cualquier dato. Un freno que aparezca en los datos gana |

- El orden es: lista fija y freno propio, después permiso. Un freno siempre gana.
- **Ningún permiso alcanza la lista fija.** Solo se puede recordar un comando cuya única pega es que no se entiende. Se vuelve a comprobar cada vez: una regla escrita a mano en la base tampoco sirve.
- No se recuerda un comando que mañana pueda decir otra cosa (variables, comodines, otro comando dentro, segundo plano) ni uno con una contraseña.
- Recordar y permitir se guardan juntos: una respuesta tardía no deja regla.
- Si las reglas no se pueden leer, se pregunta. Valen en todos los modos.
- **Límite:** si el comando abre un archivo del proyecto (`python revisar.py`), la IA puede cambiar ese archivo después. La pantalla lo dice. Un freno no ve una búsqueda en toda la carpeta (`grep -r x .`).

### Un programa durante un hilo

«Permitir «npx tsc» en este hilo» deja pasar ese programa con esa orden, en Auto y hasta cerrar Malacate ([ADR 0036](../adr/0036-permitir-un-programa-y-juntar-un-hilo.md)). No se guarda como regla. Solo se ofrece si con eso bastaría; los frenos siguen ganando. No se ofrece para lo que lanza otros programas (`xargs`, `eval`…) ni para código escrito en el mismo comando (`python -c`).

### Lo que el freno no puede ver

- **Lo que hace por dentro** una prueba, una compilación, una instalación o un gancho de Git. La IA puede editar una prueba y después correrla. Aceptarlo es el costo de no preguntar; lo contiene [`aislamiento`](aislamiento.md).
- Lo que la CLI no consulta: lo que Codex escribe en una consola que ya estaba abierta. Por eso se le apaga, y si aun así lo hace el turno se corta.
- Cambios en el disco entre la decisión y la ejecución, hechos por otro proceso.
- La configuración personal del shell, de Git y de cada herramienta: alias, `PATH`, programas externos.
- Enlaces duros a archivos de fuera, y contraseñas en archivos con nombres comunes o ya guardadas en la historia de Git.
- Si la carpeta no tiene su propio `.git`, Git usa el repositorio que la contiene.

## Contrato

### Servicios que expone

`ModuloPermisos::abrir(base, avisos)` crea la tabla si falta, vence lo que quedó pendiente y ofrece el contrato `Permisos`. La función `evaluar` también se puede usar sola.

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `evaluar` | modo, `Accion`, `Lugar` (proyecto, hilo, carpeta, lecturas) | `Veredicto`: permitir, negar o preguntar, si se puede recordar y qué programas bastaría permitir | ninguno: ante un fallo, pregunta |
| `filtrar` | `Accion`, `Lugar` | por qué debe decidirlo la persona; `None`: sigue el modo de la IA | ninguno: ante un fallo, da un motivo |
| `pedir` | hilo, proyecto, `Accion`, motivo, si se puede recordar, programas | `Solicitud` ya guardada | `Base` |
| `respuesta` | id | `None` mientras espera; después `Permitida`, `Negada` o `Vencida` | `NoExiste`, `Base` |
| `resolver` | id, permitir o no | nada | `YaResuelta`, `Vencida`, `NoExiste`, `Base` |
| `permitir_siempre` | id | la `Regla` guardada; la solicitud queda permitida | `NoRecordable`, `YaResuelta`, `Vencida`, `NoExiste`, `Base` |
| `permitir_programas` | id | nada: la solicitud queda permitida y sus programas valen en ese hilo hasta cerrar la app | `NoRecordable`, `YaResuelta`, `Vencida`, `NoExiste`, `Base` |
| `reglas` | proyecto | lista de `Regla` | `Base` |
| `agregar_freno` | proyecto, texto | `Regla` | `TextoVacio`, `MuyLargo`, `ConSecreto`, `YaEsta`, `Base` |
| `permitir_comando` | proyecto, carpeta, comando exacto | `Regla`; vale desde ahora sin una solicitud | `NoRecordable` si es de la lista fija, tiene variables o lo detiene un freno; `YaEsta` si ya procede; `TextoVacio`, `MuyLargo`, `ConSecreto`, `Base` |
| `quitar_regla` | id | nada | `NoExiste`, `Base` |
| `olvidar` | un conector y, si se quiere, cuáles de sus herramientas | nada: borra lo permitido en todos los proyectos | `Base` |
| `vencer_una` | id | nada | `Base` |
| `pendientes` | nada | lista de `Solicitud`, de la más antigua a la más nueva | `Base` |
| `vencer` | un hilo, o `None` para todos | nada | `Base` |

Solo `Permitida` autoriza. Quien consulta trata cualquier error como un no.

### Avisos que publica

| Aviso | Contiene | Cuándo |
|---|---|---|
| `Permiso` | `Solicitud` | una acción espera respuesta |
| `PermisoResuelto` | id, respuesta | se aprueba, niega o vence; uno por solicitud |

Salen después de guardar. Si no se pudo guardar, no hay aviso.

### Datos que guarda

Tabla `solicitudes`: `id`, `hilo`, `accion` (JSON), `motivo`, `creada`, `respuesta` (vacía mientras espera) y `resuelta`. Las horas van en milisegundos Unix. Un id nunca se reutiliza. `proyecto` y `recordable` se agregaron en el 1C; `programas` (JSON), con el ADR 0036.

Tabla `reglas_de_permiso`: `proyecto`, `freno` (0 permiso, 1 freno, 2 herramienta), `texto` y `creada`.

## Dependencias

- Del núcleo: base de datos, avisos, reloj.
- De otros contratos: ninguno.

## Cómo apagarlo

No se apaga: es parte del corazón de la app.

## Flujo principal

1. La CLI consulta antes de actuar y `filtrar` mira la acción. Si la detiene, se pregunta; un sí vale para esa acción y no se vuelve a preguntar.
2. Si pasa, sigue el modo de la IA.
3. Si la IA pide permiso, `evaluar` contesta por la persona lo que se reconoce como seguro.
4. Si hay que preguntar, `pedir` guarda la solicitud y avisa.
5. La persona responde una sola vez, o la solicitud vence con el turno o al volver a abrir la app.


## Decisiones de diseño

- Dos capas: el criterio de cada IA abajo y un filtro corto arriba (2026-12-25, [ADR 0045](../adr/0045-permisos-en-dos-capas.md)).
- Automático por defecto con un freno propio, igual para todas las IAs (2026-12-23, [ADR 0006](../adr/0006-permisos-automaticos.md)).
- Fallo cerrado para las acciones de la lista y ante un error o tiempo agotado: equivalen a no.
- La primera respuesta es definitiva: la base solo cambia una solicitud que sigue esperando, aunque lleguen dos a la vez (2026-12-23, plan de la etapa 1).
- Una respuesta guardada que no se reconoce es un error, nunca un permiso.
- La acción y el motivo se guardan completos, sin recortar ni limpiar: la persona debe ver exactamente lo que aprueba.
- Negar siempre gana sobre permitir.
- La persona puede agregar frenos o permitir comandos concretos que no estén en la lista.
- Una regla recordada vale para ese proyecto y cualquier IA.
- Un relevo no cambia el nivel de permiso.

## Cómo probarlo

`cargo test --offline -p permisos`. `tests/filtro.rs` es la batería del filtro: lo que debe parar y lo cotidiano que debe pasar, en Bash y PowerShell. `tests/freno.rs` cubre cada freno, sus formas indirectas y lo que debe proceder. `tests/solicitudes.rs` cubre respuestas repetidas, simultáneas y vencidas, errores de la base y el orden de los avisos. `tests/reglas.rs` cubre las reglas: comando casi igual, acciones de la lista, contradicción, base ilegible y respuestas tardías.

RF-20, RF-21 y RF-35. Pruebas negativas: regla contradictoria, solicitud vencida, comando compuesto, ruta fuera del proyecto y cada acción de la lista en modo Auto.

## Pendientes y riesgos

- La pantalla escribe como `\u{…}` los caracteres invisibles, de control y de dirección de la acción y del motivo (`visible`, en `app/src/ui/BloqueGrana.tsx`). Un salto de línea en un comando se ve como salto; dentro de una ruta, como `\n`.
- Una acción cuya ruta no es texto válido no se puede guardar: `pedir` devuelve error y la acción no procede.
- El filtro lee cada comando dos veces, como Bash y como PowerShell, y basta que una vea algo delicado: cada consola cierra las comillas a su modo. Por eso puede preguntar de más por un texto con comillas raras. Se comparó con las dos consolas reales y miles de comandos al azar; de los que sí corrían, queda sin ver uno de cada varios miles, con comillas a medias que nadie escribe.
- El filtro depende de los hooks de cada CLI: hay que repetir la prueba al subir de versión.
- Instalar librerías sin preguntar acepta cierto riesgo; se puede cambiar por proyecto.
