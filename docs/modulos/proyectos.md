# Módulo `proyectos`

- Estado: construido, con varios repositorios (3C) y las reglas de reparto (2B)
- Contrato: `crates/contratos/src/proyectos.rs` · versión 0.8.0 (`Reglas.balance`, [ADR 0069](../adr/0069-balanceador-con-datos-publicados-y-uso-propio.md); [ADR 0049](../adr/0049-el-chat-principal-abre-y-dirige-hilos.md), [ADR 0023](../adr/0023-varios-repositorios.md))
- Código: `crates/modulos/proyectos/` · pantalla: `app/src/modulos/proyectos/`
- Aprobado por: [MiguelRumbo], 2026-12-23, con el plan de la etapa 1

## Propósito

Guarda qué carpetas son proyectos y qué reglas tiene cada uno. Es la única fuente sobre qué IAs están permitidas.

## Contrato

### Servicios que expone

`ModuloProyectos::abrir(base, avisos, casa)` implementa `Proyectos`. `casa` es la carpeta personal; si no se puede resolver, el módulo no abre.

| Método | Recibe | Devuelve | Errores propios |
|---|---|---|---|
| `registrar` | carpeta, nombre, IA | `Proyecto` | `NombreVacio`, `CarpetaEnUso`, `CarpetaInvalida` |
| `listar` | nada | lista de `Proyecto`, en orden de alta | ninguno |
| `obtener` | id | `Proyecto`, con sus `Reglas` | `NoExiste` |
| `cambiar_reglas` | id, `Reglas` | `Proyecto` | `NoExiste`, `ReglaInvalida` |
| `sugerir_preparar` | id | con qué se prepararía la copia de un hilo, según los archivos de librerías; `None` si no hay ([ADR 0054](../adr/0054-preparar-la-copia-de-cada-hilo.md)) | `NoExiste` |
| `cambiar_reparto` | id, un cambio sobre la lista de reglas | nada | `NoExiste`, `ReglaInvalida` |
| `agregar_repositorio` | id, carpeta | `Proyecto` | `NoExiste`, `CarpetaEnUso`, `CarpetaInvalida` |
| `quitar_repositorio` | id, carpeta | `Proyecto`; la carpeta no se toca | `NoExiste`, `EsPrincipal` |

Todos pueden devolver `Base`. Un dato guardado que no se puede leer es `Base`, nunca un valor por defecto.

Llegan en un corte o etapa posterior: `archivar` (`HilosActivos`) y en `Reglas` el tope de hilos.

### Avisos que publica

`Aviso::Proyecto`, después de guardar, al registrar, al cambiar reglas y al sumar o quitar un repositorio.

## Dependencias

- Del núcleo: base de datos y avisos.
- De contratos: `proyectos`, `avisos`, y los tipos `Ia` y `Modo`.

## Cómo apagarlo

No se apaga: es parte del corazón de la app.

## Flujo principal

1. La persona elige una carpeta y un nombre (se le quitan los espacios de los lados).
2. Se resuelve su ruta real, sin enlaces simbólicos (`nucleo::ruta_real`). Las que la 0.1.0 guardó en Windows con `\\?\` se corrigen al abrir la base.
3. Se rechaza si no existe, es un archivo, es la raíz del disco, es la carpeta personal o la contiene, o su ruta no es texto válido. El motivo va escrito en el error.
4. Se rechaza si es la carpeta de otro proyecto o repositorio, está dentro de una o contiene una. Se compara por partes de la ruta: `a/bc` no está dentro de `a/b`.
5. Se guarda con solo una IA permitida y modo Auto. La comprobación del paso 4 y el guardado van en una misma transacción `IMMEDIATE`.

`Reglas.relevo` tiene tres interruptores: relevar solo (encendido), volver a la primera de la lista cuando recupere cuota (apagado) y esperar si no queda ninguna (encendido). Un proyecto del corte 1A los recibe así al abrirse.

`cambiar_reglas` rechaza una lista de IAs vacía y una IA repetida. También un `preparar` de varias líneas o de más de 500 caracteres.

`cambiar_reparto` lee y escribe en una sola transacción y no toca IAs, modo ni relevo. Lo usa `aprendizaje`: reescribir las reglas enteras podía devolver una IA que la persona acababa de quitar.

`Reglas.hilos` dice si el chat principal abre hilos solo o los propone. Un proyecto nuevo nace en `Solo`; uno guardado antes queda en `ConPermiso`. `Reglas.manual` es lo que la persona agrega a lo que se le explica a cada IA, hasta 4 000 caracteres.

`Reglas.reparto` guarda las [reglas de reparto](reparto.md) en su orden. Un proyecto nuevo, o uno guardado antes del corte 2B, tiene las de fábrica. Antes de guardar se rechaza, con el motivo en `ReglaInvalida`: más de 50 reglas; números repetidos; texto vacío o de más de 300 caracteres; en `usa`, la misma IA con el mismo modelo dos veces, o un modelo o esfuerzo vacío o de más de 60 caracteres; y una regla con tareas que no tenga `usa` ni «otra empresa».

## Decisiones de diseño

- Un proyecto puede tener varios repositorios; cada carpeta pertenece a un solo proyecto.
- Acceso completo se enciende por proyecto, con aviso ([ADR 0006](../adr/0006-permisos-automaticos.md)).
- Las [reglas de reparto](reparto.md) del proyecto se guardan aquí; las de fábrica se pueden editar, ordenar o apagar.
- La ruta real es única en la base de datos, no solo en la pantalla: dos proyectos sobre la misma carpeta permitirían saltarse la lista de IAs.
- Archivar nunca borra archivos del proyecto.

## Cómo probarlo

`cargo test -p proyectos`, con bases temporales y sin cuota. Cubre RF-10: la misma carpeta (también por enlace simbólico), una dentro de otra, la carpeta personal y el disco, dos registros a la vez, las reglas, el reparto (cada rechazo, orden y apagado) y la reapertura de la base.

## Pendientes y riesgos

- Si la carpeta se mueve o se cambia por un enlace, `hilos` no abre el turno y lo dice. Falta poder señalar la nueva ubicación.
- En macOS, que no distingue mayúsculas, falta comprobar que la misma carpeta escrita de otra forma no entre dos veces.
- Una carpeta oculta directa de la personal (`~/.ssh`, `~/.config`, `~/.local`) o lo que tenga dentro no entra: ahí hay llaves, sesiones y los datos de la app en Linux. En macOS y Windows los datos de la app viven en otro lugar y falta cubrirlo.
