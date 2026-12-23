# Módulo `git`

- Estado: planeado
- Contrato: `crates/contratos/src/git.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/git/` · pantalla: `app/src/modulos/git/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación

## Propósito

Da a cada hilo su copia del código, muestra qué cambió y rescata el trabajo a medias.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `crear_worktree` | proyecto, hilo, rama base | `Worktree`: carpeta, rama, commit base | `NoEsRepositorio`, `RamaEnUso` |
| `worktrees` | proyecto | lista de `Worktree` con su estado | `NoEsRepositorio` |
| `adoptar` | carpeta de worktree | `Worktree` | `NoPertenece` |
| `cambios` | worktree | `Cambios`: archivos y diferencias contra el commit base | `NoExiste` |
| `guardar_punto` | worktree | `Punto` | `SinCambios` |
| `archivar_worktree` | worktree | nada | `EnUso` |
| `quitar_worktree` | worktree | `Copia` de seguridad | `TieneCambios`, `EnUso` |
| `restaurar` | `Copia` | `Worktree` | `NoExiste` |
| `mapa` | proyecto | ramas y worktrees de cada repositorio | `NoEsRepositorio` |

### Eventos que emite

| Evento | Contiene | Cuándo |
|---|---|---|
| `git.cambios` | worktree, cantidad de archivos | cambian los archivos |
| `git.atascado` | worktree, motivo | hay trabajo a medias sin hilo |

### Puertos que necesita

| Puerto | Lo implementa |
|---|---|
| `Git` | adaptador del programa `git`; doble en memoria para pruebas |

## Dependencias

- Del núcleo: configuración, eventos, errores.
- De otros contratos: ninguno.

## Cómo apagarlo

No se apaga. En una carpeta sin Git, la app ofrece solo el chat principal y lo explica.

## Flujo principal

1. Crea la rama y fija el commit base.
2. Crea el worktree fuera de la carpeta del proyecto.
3. Tras cada turno, calcula los cambios contra ese commit.
4. Al abrir la app, compara los worktrees reales con los hilos y avisa de los atascados.

## Decisiones de diseño

- Se usa el programa `git` y no una biblioteca, para respetar la configuración de la persona y todas sus funciones.
- Al leer un repo ajeno se desactivan los ganchos y programas que su configuración podría ejecutar.
- Nunca borra un worktree con cambios. Solo ofrece guardarlos o abrirlos.
- Tres acciones distintas: **pausar** detiene el trabajo y deja todo en su sitio; **archivar** lo quita de la vista y se puede recuperar; **borrar** quita la copia.
- Antes de borrar se hace una copia de seguridad que se puede restaurar.
- Un proyecto puede tener varios repositorios; cada uno tiene sus worktrees.

## Cómo probarlo

RF-23, RF-31, RF-36, RF-42 y RF-43 con repositorios temporales reales. Incluye un repo con `core.fsmonitor` malicioso y un worktree borrado a mano.

## Pendientes y riesgos

- Conflictos entre hilos que tocan los mismos archivos: se muestran, no se resuelven solos.
- Repositorios con submódulos o muy grandes: revisar en la etapa 2.
