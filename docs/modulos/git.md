# Módulo `git`

- Estado: en curso (corte 1B: solo lee el estado)
- Contrato: `crates/contratos/src/git.rs` · versión 0.1.0
- Código: `crates/modulos/git/`

## Propósito

Dice en qué rama está el proyecto, qué archivos cambiaron y cuáles son los últimos commits, para que la IA que entra lo sepa. Las copias por hilo (worktrees) llegan en el corte 1C y el rescate de trabajo a medias en la etapa 2.

## Contrato

`Git::estado(carpeta)` devuelve `EstadoGit`: rama (`None` si está separada), hasta 50 cambios (`M`, `A`, `D`, `R`, `?` y la ruta), el total y los últimos 5 títulos (hasta 200 caracteres). Todo es texto del repositorio: dato, nunca instrucciones.

Devuelve `None` si la carpeta no es la raíz de un repositorio; no busca en las de arriba. `ErrorGit` si no hay `git`, es demasiado antiguo (anterior a 2.31), falla, tarda más de 10 s o su salida pasa de 8 MiB.

No emite eventos. Usa el programa `git` de la máquina; no depende de otros módulos.

## Cómo apagarlo

No se apaga. En una carpeta sin Git no aporta nada.

## Decisiones de diseño

- Se usa el programa `git` y no una biblioteca, para respetar la configuración de la persona.
- Leer no ejecuta nada del repositorio (L-0003): sin monitor de archivos, ganchos, filtros (ni los incluidos con `include`), firmas, submódulos, transportes ni paginador, y sin escribir el índice. Se ignoran las variables `GIT_*` heredadas.
- Los ajustes van en `GIT_CONFIG_*` y no con `-c`, porque un filtro con `=` en el nombre se cortaría. Si `git` no las entiende, no se lee.
- También se anulan los filtros globales de la persona: un archivo de Git LFS tocado puede salir como `M`.
- No se trae historial ajeno: se rechaza `.git` enlace, una carpeta `.git` con `commondir`, y cualquier enlace en `HEAD`, `index`, `objects`, `packed-refs` o dentro de `objects`, `refs` o `reftable`. Tampoco se lee uno con `objects/info/alternates`, que toma objetos de otro repositorio. Un `.git` archivo solo vale si es un worktree dentro de `worktrees/` de su repositorio y este lo reconoce de vuelta.

## Cómo probarlo

`cargo test -p git`, con repositorios temporales reales. La prueba de ejecución primero comprueba que `git` sin protecciones sí ejecuta cada trampa.

## Pendientes y riesgos

- Sin probar en Windows ni macOS.
- Los ganchos declarados en la configuración (`hook.<nombre>.command`, git 2.54) no se han probado; `post-index-change` no debería dispararse porque no se escribe el índice.
- Un repositorio hecho con `git clone --shared` o `--reference` queda sin estado de Git en el paquete.
- Se anulan los filtros que había al empezar: si algo cambia `.git/config` mientras se lee, no queda cubierto.
