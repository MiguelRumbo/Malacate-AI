# Módulo `git`

- Estado: en curso (corte 1C: lee el estado y encuentra copias)
- Contrato: `crates/contratos/src/git.rs` · versión 0.3.0
- Código: `crates/modulos/git/` · pantalla: `app/src/modulos/git/`

## Propósito

Dice en qué rama está el proyecto, qué archivos cambiaron y cuáles son los últimos commits, para que la IA que entra lo sepa. También encuentra las copias de trabajo (worktrees) y dice cuáles quedaron a medias. Crear, archivar y borrar copias llega en la etapa 2.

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

No emite eventos. Usa el programa `git` de la máquina; no depende de otros módulos.

## Cómo apagarlo

No se apaga. En una carpeta sin Git no aporta nada.

## Decisiones de diseño

- Se usa el programa `git` y no una biblioteca, para respetar la configuración de la persona.
- Leer no ejecuta nada del repositorio (L-0003): sin monitor de archivos, ganchos, filtros (ni los incluidos con `include`), firmas, submódulos, transportes ni paginador, y sin escribir el índice. Se ignoran las variables `GIT_*` heredadas.
- Los ajustes van en `GIT_CONFIG_*` y no con `-c`, porque un filtro con `=` en el nombre se cortaría. Si `git` no las entiende, no se lee.
- Las copias se leen de `.git/worktrees/`, no de `git worktree list`: su salida sin ambigüedades pide git 2.36. Una copia solo vale si su carpeta señala el mismo registro que la nombra ([ADR 0014](../adr/0014-contexto-y-rescate.md)).
- También se anulan los filtros globales de la persona: un archivo de Git LFS tocado puede salir como `M`.
- No se trae historial ajeno: se rechaza `.git` enlace, una carpeta `.git` con `commondir`, y cualquier enlace en `HEAD`, `index`, `objects`, `packed-refs` o dentro de `objects`, `refs` o `reftable`. Tampoco se lee uno con `objects/info/alternates`, que toma objetos de otro repositorio. Un `.git` archivo solo vale si es un worktree dentro de `worktrees/` de su repositorio y este lo reconoce de vuelta.

## Cómo probarlo

`cargo test -p git`, con repositorios temporales reales. La prueba de ejecución primero comprueba que `git` sin protecciones sí ejecuta cada trampa.

## Pendientes y riesgos

- Sin probar en Windows ni macOS.
- Los ganchos declarados en la configuración (`hook.<nombre>.command`, git 2.54) no se han probado; `post-index-change` no debería dispararse porque no se escribe el índice.
- Un repositorio hecho con `git clone --shared` o `--reference` queda sin estado de Git en el paquete.
- Se anulan los filtros que había al empezar: si algo cambia `.git/config` mientras se lee, no queda cubierto.
