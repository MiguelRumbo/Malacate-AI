# 0012: Encerrar a Antigravity en su copia

- Estado: aceptado por MiguelRumbo el 2026-12-23. El [ADR 0042](0042-aislamiento-por-el-sistema.md) lleva este encierro a las tres IAs, y el código está en `aislamiento`. El [ADR 0048](0048-antigravity-en-windows.md) lo cambia en Windows
- Fecha: 2026-12-23
- Decisores: [Claude→MiguelRumbo]
- Afecta a: motores, contrato 0.3.0

## Contexto y problema

Antigravity crea archivos del proyecto y lee fuera de él sin consultar a Malacate, aun en modo `default` ([ensayo real](../planes/2026-12-23-etapa-0-prueba-real.md#resultado-del-ensayo-real-2026-12-23)). El freno no puede detener lo que no le preguntan.

## Opciones consideradas

1. Encerrar el programa con `bwrap`, que ya viene en este Ubuntu.
2. Ofrecerlo solo para leer.
3. Avisar y confiar.

## Decisión

La 1, en Linux. Comprobado el 2026-12-23 sin enviar mensajes:

| Qué | Resultado |
|---|---|
| Escribir en su copia y ver la historia de Git | funciona |
| Cambiar algo en `.git`, o moverla | rechazado |
| Leer `.env`, llaves del proyecto y variables de entorno ajenas | rechazado, también tras un enlace o dentro de `target` |
| Escribir en el sistema, otros proyectos o su propia configuración | rechazado |
| Ver `~/.ssh`, `~/.claude` y `~/.codex` | no existen para él |
| Conservar su sesión | sí; del llavero solo puede leer su propia clave |
| Hablar con los servicios del sistema (apagar, red, contenedores) | no existen para él |
| Ver sus conversaciones de otros proyectos o las de la persona | no: cada proyecto tiene su carpeta en los datos de Malacate |

Modos que se ofrecen:

| Modo | Con encierro | Sin encierro |
|---|---|---|
| Plan | sí, con el proyecto en solo lectura | no |
| Preguntar | no: no consulta al editar | no |
| Auto | sí: editar en su copia es lo que Auto ya permite | no |

`Motor::modos` dice qué modos ofrece cada IA. Una lista vacía apaga la IA y la app explica por qué.

## Consecuencias

- Antigravity sirve para trabajar en Auto sin salir de su copia.
- **No puede guardar cambios en Git.** Toda `.git` es de solo lectura: crear un archivo `.git/commondir` basta para que Git obedezca una configuración ajena y ejecute un programa. Otra IA o la persona guarda los cambios.
- Los archivos que lanzan programas (`.vscode`, `.claude`, `.github/workflows`…) quedan en solo lectura. Crear uno nuevo no se impide: al terminar el turno se revisa y se avisa en la conversación.
- Un proyecto de más de un millón de archivos no se abre con ella: no se podría revisar completo.
- Los comandos siguen pasando por el freno; el encierro es una segunda barrera.
- Sigue teniendo internet, porque lo necesita para funcionar.
- En Windows y macOS queda apagado hasta tener un encierro equivalente.
- Las herramientas instaladas en la carpeta personal se montan una por una en solo lectura; una que falte se verá como «no instalada».
- **Las conversaciones que la persona tenga en `agy` no se ven desde Malacate**, ni al revés.
- No puede guardar en el llavero, porque eso permitiría cambiar claves ajenas. Si su sesión caduca, la persona la renueva abriendo `agy`.
- Si el proyecto es un submódulo o una subcarpeta de un repositorio, trabaja sin la historia de Git: está fuera de la carpeta y no se abre.

## Corrección tras la auditoría (2026-12-23)

La primera versión se podía abrir de tres formas: un `.git` inventado en un turno montaba la carpeta personal en el siguiente, el llavero entregaba las claves de todos los programas y un proyecto leía las conversaciones de otro. Las tres están corregidas, y en `encierro.rs` hay una prueba por cada una salvo el filtro del llavero, que se comprobó con un llavero falso en un bus privado: leyó su clave; leer otra, leer varias y guardar quedaron negados. El 2026-12-23 se repitió una vez con el llavero real, con permiso de MiguelRumbo: su clave pasó; otra clave, varias juntas y el nombre de otra quedaron negados.
