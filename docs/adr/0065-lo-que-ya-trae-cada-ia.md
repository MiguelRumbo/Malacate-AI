# 0065: Lo que ya trae cada IA se enseña, y le llega aunque trabaje encerrada

- Estado: propuesto
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que Malacate lea, enseñe y deje usar las skills y conectores que ya trae cada IA; [Claude] cómo, sin abrir de más
- Afecta a: capacidades 0.5.0, motores 0.12.0, instrucciones 0.2.0, aislamiento, hilos, nucleo, app

## Contexto y problema

La pantalla solo enseñaba lo configurado en Malacate, y un botón «Buscar» con parte de lo del equipo. Con un stack de verdad (11 plugins, 53 skills y 22 agentes) se vio que:

- Los plugins no salían, ni con lo que traen dentro.
- En Windows, con «Protegido», Claude trabajaba **sin ninguno**: su carpeta se copia sin ajustes ni plugins (ADR 0042).
- Codex y Copilot se abren sin sus plugins, para que ninguno lance programas fuera de los permisos. Con eso se perdían también sus skills, que son texto.
- Nada decía qué le llegaba a cada IA y qué no.

## Opciones consideradas

1. **Dejar que cada CLI cargue sus plugins completos.** Es lo más parecido a usarla sola, pero sus ganchos y servidores correrían sin que Malacate pregunte.
2. **Copiar todo a Malacate y repartirlo.** Duplica 53 skills y se quedan viejas al actualizar el plugin.
3. **Leerlas de donde están y dar solo el texto** a la IA que no las carga por su cuenta.

## Decisión

La 3. De cada skill, agente y conector se dice de dónde viene y cómo le llega a su IA, con el bloqueo que tiene el proyecto en ese momento:

| Dice | Quiere decir |
|---|---|
| Ya lo usa | Lo carga la CLI |
| Malacate se lo da | La CLI no lo carga así como se abre. Malacate le da la lista, y ella lee la carpeta |
| Configúralo aquí | Un conector: se abre desde Malacate, que pregunta en cada uso (ADR 0027) |
| No le llega | Un agente que esa CLI no carga así como se abre. «Traer» lo suma a Agentes |
| Apagado | La persona lo apagó en esa CLI |

| | Claude | Codex | OpenCode | Copilot |
|---|---|---|---|---|
| Skills propias | las carga | las carga | las carga | las carga |
| Skills de sus plugins | las carga | se las da Malacate | no tiene | se las da Malacate |
| Skills de `~/.agents` y `~/.claude` | solo las de `~/.claude` | las carga; encerrada, se las da | las carga; encerrada, se las da | las carga; encerrada, se las da |
| Agentes propios | los carga | los carga | no llegan | los carga |
| Agentes de sus plugins | los carga | no tiene | no tiene | no llegan |

### Qué cambia en el aislamiento

Lo que entra es para leer. Nada de esto le da a una IA más carpetas donde escribir, ni más sitios de internet.

- **Claude en Windows:** se copian los plugins encendidos **sin sus ganchos ni sus servidores**, y de sus ajustes solo qué plugins están encendidos. Los permisos que diera ese archivo se quedan fuera. La copia se rehace en cada turno.
- **Claude en Linux:** ya entraban de solo lectura. Se suma la carpeta de un catálogo que esté en este equipo, porque de ahí los lee. Nunca una que contenga la carpeta de la persona.
- **Codex:** entran la carpeta de plugins, de solo lectura, y los agentes en una copia **sin sus servidores**, que pueden llevar claves. Codex sigue sin abrir plugins fuera de Acceso completo.
- **Copilot:** entra la carpeta de plugins, de solo lectura. Sigue sin abrirlos.

Una skill puede pedirle a la IA que corra algo. Eso ya era así con cualquier texto que lee, y pasa por los permisos y el bloqueo como todo lo demás.

## Consecuencias

- **En Windows, un plugin que dependa de sus ganchos pierde esa parte** si Claude trabaja encerrada. Con «Abierto» corren, como siempre.
- De cada plugin se copian hasta 400 archivos, primero skills y agentes, y ninguno de más de 512 KB. Con once plugins tarda una fracción de segundo; en Windows no se ha medido.
- Con muchas skills, la descripción de cada una se acorta para no gastar de más. Ninguna se quita de la lista.
- Las skills y agentes que Claude trae por dentro no salen: la CLI solo los dice con un turno empezado.
- Antigravity se lee de sus carpetas. No se ha comprobado con la CLI.
- Si una CLI cambia cómo guarda sus plugins, dejan de verse, pero no se rompe el turno. Las pruebas de «IAs» en GitHub lo avisan para Claude y Codex.
