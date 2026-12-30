# Módulo `git`

- Estado: en curso (corte 3B: cambios, marcas, mapa y publicar)
- Contrato: `crates/contratos/src/git.rs` · versión 0.10.0
- Código: `crates/modulos/git/` · pantalla: `app/src/modulos/git/`

## Propósito

Dice en qué rama está el proyecto, qué archivos cambiaron y cuáles son los últimos commits, para que la IA que entra lo sepa. También encuentra las copias de trabajo (worktrees) y dice cuáles quedaron a medias. Crea una copia por hilo y la mueve a la papelera cuando se borra.

## Contrato

`Git::estado(carpeta)` devuelve `EstadoGit`: rama (`None` si está separada), hasta 50 cambios (`M`, `A`, `D`, `R`, `?` y la ruta), el total y los últimos 5 títulos (hasta 200 caracteres). Todo es texto del repositorio: dato, nunca instrucciones.

Devuelve `None` si la carpeta no es la raíz de un repositorio; no busca en las de arriba. `ErrorGit` si no hay `git`, es demasiado antiguo (anterior a 2.31), falla, tarda más de 10 s o su salida pasa de 8 MiB.

`Git::inventario(carpeta)` devuelve la rama y los nombres de todos los archivos que Git no ignora, sin leer su contenido. `hilos` lo pide antes y después de cada turno para saber qué apareció (RF-64), así que tiene 3 s; si no alcanza, no se anota nada.

`Git::copias(carpeta)` devuelve las copias del repositorio, sin contar la carpeta que pregunta, de la más reciente a la más vieja:

| `EstadoCopia` | Qué significa |
|---|---|
| `Sana` | Se puede retomar. Dice cuántos archivos hay sin guardar y cuántos commits no tiene el proyecto (`None`: no se pudo comparar) |
| `Borrada` | Git la recuerda, pero su carpeta ya no está. La rama sigue |
| `Ajena` | La carpeta es otra cosa, otro repositorio o un enlace. No se toca |
| `Ilegible` | Git falló o tardó, con el motivo |

Revisa hasta 200 copias en 20 s; las que no alcanzan salen `Ilegible`. `movida` es lo último que Git anotó en la copia, no la última edición de un archivo.

`Git::reconoce(carpeta, copia)` dice si hoy es una copia sana, sin abrir el programa `git`. Quien vaya a trabajar ahí lo pregunta cada vez.

Para los hilos ([ADR 0015](../adr/0015-hilos-en-paralelo-y-papelera.md)):

| Función | Qué hace | Cuándo se niega |
|---|---|---|
| `crear(carpeta, lugar, nombre, desde)` | Copia en `lugar/nombre`, rama `hilo/nombre`, desde el último commit o desde el que se diga. Si alguna existe, prueba con `-2` hasta `-99`. Dice cuántos archivos sin guardar no viajaron y si hay Git LFS | Sin Git, sin commits, nombre con algo más que `a-z`, `0-9` y `-`, o `lugar` pasa por un enlace |
| `mover(carpeta, copia, destino)` | La cambia de lugar con todo, también lo que Git ignora. Sirve para la papelera y para restaurar | El destino existe, o Git no puede: submódulos, copia bloqueada u otro disco. Nada cambia |
| `eliminar(carpeta, copia, papelera)` | Borra la carpeta para siempre. La rama se queda | La copia no está directamente en `papelera`, o no está en ninguna rama |
| `cambiados(copia, desde)` | Archivos distintos desde ese commit, guardados en Git o no | `desde` no es un commit completo |

Estas cuatro tienen 5 minutos, porque escribir un repositorio grande tarda.

Para revisar ([ADR 0019](../adr/0019-revisar-lo-que-hizo-cada-hilo.md)). `desde` es un commit completo; `None`, el último:

| Función | Qué devuelve |
|---|---|
| `cambios(copia, desde)` | Hasta 5,000 archivos con su clase y sus líneas agregadas y quitadas, y cuántos son. Incluye los que Git no conocía; no los que ignora |
| `detalle(copia, desde, ruta, antes)` | Los tramos que cambiaron, con sus números de línea. `Binario`, `MuyGrande` (más de 1 MB) o `Enlace` (dice a dónde apunta, sin seguirlo) |
| `archivo(copia, ruta)` | El contenido de hoy, con las mismas reglas |
| `marcar(copia)` | Guarda cómo está todo en un commit suelto bajo `refs/malacate/`. `None`: no se pudo |
| `regresar(copia, de, a)` | Lleva los archivos de una marca a otra. No toca ramas, commits ni lo ignorado. Devuelve los que dejó igual por pasar de 5 MB. Si falla, vuelve a `de` |
| `soltar_marcas(carpeta, marcas)` | Las olvida |
| `juntar(carpeta, copia, titulo)` | Guarda lo pendiente de la copia y lo une a la rama de `carpeta`. Devuelve la rama, cuántos archivos llegaron y los que chocan. O llega todo o no cambia ningún archivo ahí. Pide git 2.38 ([ADR 0036](../adr/0036-permitir-un-programa-y-juntar-un-hilo.md)) |
| `publicado(carpeta)` | Lo último que se supo de `origin`, sin usar la red; si no hay, la rama de este equipo |
| `union(copia, con, desde)` | Cuántos commits lleva de más, si ya entró y qué archivos chocan. Sin git 2.38, los choques salen `None` |

Comparar y marcar usan un índice temporal: el de la persona no se toca.

Para publicar ([ADR 0020](../adr/0020-github-con-el-programa-oficial.md)):

| Función | Qué hace | Cuándo se niega |
|---|---|---|
| `remoto(carpeta)` | La dirección de `origin`, tal como está escrita | |
| `guardar(copia, titulo)` | Todo lo de la copia en un commit, a nombre de la persona y sin ganchos ni firma | Sin nombre o correo en Git, sin cambios, o con Git LFS o filtros |
| `por_salir(copia)` | La rama, su commit, los títulos que el servidor no tiene y cuántos archivos faltan por guardar | |
| `traer(carpeta, que)` | Baja una rama por https, con el mismo repositorio prestado: no crea ramas, no cambia archivos y no usa su configuración | La rama ya no está en el commit que se vio, o no existe |
| `aparte(copia, lugar, url)` | Una carpeta nueva solo con lo guardado en esa rama, sin las demás ni lo que esté sin guardar. Es lo que ve la CLI de una nube | |
| `publicar(copia, envio)` | Sube ese commit a esa rama por https, desde un repositorio prestado | Hay algo sin guardar, el commit o la rama ya no son esos, o el servidor tiene algo que aquí no está |

No emite eventos. Usa el programa `git` de la máquina; no depende de otros módulos.

## Cómo apagarlo

No se apaga. En una carpeta sin Git no aporta nada.

## Decisiones de diseño

- Se usa el programa `git` y no una biblioteca, para respetar la configuración de la persona.
- Leer no ejecuta nada del repositorio (L-0003): sin monitor de archivos, ganchos, filtros (ni los incluidos con `include`), firmas, submódulos, transportes ni paginador, y sin escribir el índice. Se ignoran las variables `GIT_*` heredadas.
- Crear, mover y borrar copias usa las mismas protecciones, y además anula `smudge`, el filtro que corre al escribir archivos.
- Si crear falla a la mitad, se quita solo lo que ese intento anotó en Git.
- Los ajustes van en `GIT_CONFIG_*` y no con `-c`, porque un filtro con `=` en el nombre se cortaría. Si `git` no las entiende, no se lee.
- Las copias se leen de `.git/worktrees/`, no de `git worktree list`: su salida sin ambigüedades pide git 2.36. Una copia solo vale si su carpeta señala el mismo registro que la nombra ([ADR 0014](../adr/0014-contexto-y-rescate.md)).
- También se anulan los filtros globales de la persona: un archivo de Git LFS tocado puede salir como `M`.
- No se trae historial ajeno: se rechaza `.git` enlace, una carpeta `.git` con `commondir`, y cualquier enlace en `HEAD`, `index`, `objects`, `packed-refs` o dentro de `objects`, `refs` o `reftable`. Tampoco se lee uno con `objects/info/alternates`, que toma objetos de otro repositorio. Un `.git` archivo solo vale si es un worktree dentro de `worktrees/` de su repositorio y este lo reconoce de vuelta.

## Cómo probarlo

`cargo test -p git`, con repositorios temporales reales. La prueba de ejecución primero comprueba que `git` sin protecciones sí ejecuta cada trampa. Las de copias están en `tests/copias/`, las de cambios en `tests/cambios/` y las del mapa en `tests/trabajos/`.

## Pendientes y riesgos

- Una marca no guarda archivos nuevos de más de 5 MB: en «Último turno» salen como nuevos.
- Sin probar en macOS. En Windows, sus pruebas esperan finales de línea de Linux y nombres que ahí no existen: cinco fallan por eso con `core.autocrlf` encendido.
- Los ganchos declarados en la configuración (`hook.<nombre>.command`, git 2.54) no se han probado; `post-index-change` no debería dispararse porque no se escribe el índice.
- Un repositorio hecho con `git clone --shared` o `--reference` queda sin estado de Git en el paquete.
- Un corte a mitad de `eliminar` puede dejar la copia borrada a medias; ya estaba en la papelera.
- Se anulan los filtros que había al empezar: si algo cambia `.git/config` mientras se lee, no queda cubierto.
