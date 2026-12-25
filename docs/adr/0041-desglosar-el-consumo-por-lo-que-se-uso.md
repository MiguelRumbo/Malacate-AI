# 0041: Desglosar el consumo por skill, plugin, conector y subagente

- Estado: propuesto; se acepta al unir el pull request
- Fecha: 2026-12-25
- Decisores: [MiguelRumbo] que las métricas digan cuánto consume cada skill, en qué proyecto y quién la usó, y también plugins y MCP; [Claude→MiguelRumbo] cómo se reparten los tokens
- Afecta a: motores 0.8.0, hilos 0.21.0, consumo 0.5.0, app

## Contexto y problema

Ninguna CLI dice «esta skill gastó tanto». Dicen qué usó la IA y, algunas, los tokens de cada respuesta. Una respuesta puede leer una skill y un conector a la vez: repartirla entre los dos sería inventar.

| | Claude | Codex | Antigravity |
|---|---|---|---|
| Skill | avisa al cargarla | no avisa: se ve al leer su `SKILL.md` | no avisa: igual que Codex |
| Conector (MCP) | sí, con su herramienta y si falló | sí | sí |
| Plugin | sí, de cada cosa | solo el de los conectores | no |
| Subagente | sí, con sus tokens | que abrió uno, sin nombre ni tokens | no |
| Tokens de cada respuesta | sí; de los subagentes, sin la salida | por diferencia entre dos avisos | no, solo del turno |

## Decisión

1. **Se cuentan las respuestas en que algo intervino.** Un conector, en la respuesta que lee lo que devolvió. Una skill, desde que se carga hasta que entra otra o acaba el turno, también en los subagentes que abra. Un subagente, en las suyas. Es la regla que publica Claude para su propio desglose.
2. **Las filas no suman el consumo,** y la pantalla lo dice. Un plugin junta lo de sus piezas sin contar dos veces una respuesta.
3. **Lo que no se sabe no se calcula.** Sin tokens por respuesta, la fila dice cuántas veces y «No disponible».
4. **Lo anota cada motor** y sale al final del turno, como el consumo. Si la app se cerró a la mitad, ese turno queda «sin anotar», no en cero.
5. **Solo nombres:** skill, plugin, conector, herramienta, subagente. Nunca los datos que se les mandaron. El CSV no los lleva. Si un día hay sincronización, viajarían con el resto del consumo ([ADR 0034](0034-respaldos-y-que-viajaria.md)).
6. **Lo de Malacate cuenta como un conector más,** con el nombre que conoce la persona. Sus ayudantes son hilos y ya se ven en Detalle.

## Opciones consideradas

- **Repartir los tokens del turno por igual entre lo que se usó:** da un número con aspecto de exacto que no lo es.
- **Leer los registros que cada CLI deja en disco:** contienen conversaciones, y el [ADR 0022](0022-consumo-anterior.md) pide permiso para eso.
- **Encender la telemetría de Claude (OpenTelemetry):** daría lo mismo solo para una IA y obliga a levantar un receptor.

## Consecuencias

- Los turnos anteriores a esta versión no se pueden desglosar.
- No se cuenta lo que ocupan las skills y los conectores solo por estar instalados: ninguna CLI lo dice por turno.
- Codex o Antigravity pueden leer un `SKILL.md` sin seguirlo, por ejemplo al editarlo: cuenta como uso.
- Los campos se tomaron de la documentación oficial y se probaron con mensajes inventados. Falta comprobarlos con las tres IAs.
- Si mañana se cuenta otra cosa por proyecto y por IA, como las lecturas de `CLAUDE.md`, es otra clase en el contrato y otra sección en la pantalla.
