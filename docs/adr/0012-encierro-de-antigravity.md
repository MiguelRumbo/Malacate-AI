# 0012: Encerrar a Antigravity en su copia

- Estado: aceptado por MiguelRumbo el 2026-12-23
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
| Leer `.env`, llaves del proyecto y variables de entorno ajenas | rechazado |
| Escribir en el sistema, otros proyectos o su propia configuración | rechazado |
| Ver `~/.ssh`, `~/.claude` y `~/.codex` | no existen para él |
| Conservar su sesión | sí, con el bus del sistema filtrado a `org.freedesktop.secrets` |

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
- Un proyecto de más de 300,000 archivos, sin contar `node_modules` y `target`, no se abre con ella: no se podría revisar completo.
- Los comandos siguen pasando por el freno; el encierro es una segunda barrera.
- Sigue teniendo internet, porque lo necesita para funcionar.
- En Windows y macOS queda apagado hasta tener un encierro equivalente.
- Las herramientas instaladas en la carpeta personal se montan una por una en solo lectura; una que falte se verá como «no instalada».
