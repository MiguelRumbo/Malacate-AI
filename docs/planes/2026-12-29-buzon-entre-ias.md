# Plan: que las IAs se pasen lo necesario sin que copies y pegues

**Estado:** propuesta. Falta que MiguelRumbo elija por dónde empezar. No hay código.

**Lo pidió MiguelRumbo:** un almacén compartido de memoria y contexto, y un lugar donde las IAs se pregunten cosas, como un chat de trabajo. Autónomo pero controlado: solo cuando haga falta. El caso que lo motivó: un agente de Claude sabe en qué trabajó, el agente de ChatGPT sabe llenar las horas, y hoy él lleva el resumen de uno a otro a mano.

## Qué hay ya en Malacate

| Pieza | Hoy | Falta |
|---|---|---|
| Memoria compartida | Ya: las decisiones de un proyecto las reciben las cinco IAs. Una IA propone y la persona acepta ([contexto](../modulos/contexto.md)) | Es por proyecto: no hay nada tuyo que valga en todos |
| Pasar el contexto | Ya: al relevar, la que entra recibe objetivo, decisiones, Git y conversación | — |
| Preguntarse cosas | A medias: el chat principal ve, escribe y revisa a sus hilos ([ADR 0049](../adr/0049-el-chat-principal-abre-y-dirige-hilos.md)) | Que un hilo le pregunte a otro o al principal |
| Hablar con agentes de fuera | No | Dots y Duet no ven nada de Malacate |

## Qué son Dots y Duet

Consultado el 2026-12-29. Las dos son nubes de su empresa: no hay conexión directa entre ellas documentada.

- **Dots** (OpenAI): agentes siempre encendidos en ChatGPT. Cada uno puede tener [su propio correo](https://help.openai.com/en/articles/20001732-set-up-and-use-your-dots-email), en Plus, Pro y Business. Solo acepta tareas enviadas **desde el correo de tu cuenta de ChatGPT**. También trabaja a horas fijas.
- **Claude Duet** (Anthropic): [agente proactivo](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet) en Pro, Max, Ultra y Team, que además coordina sesiones de Claude Code. El [conector de Microsoft 365](https://claude.com/docs/connectors/microsoft/365) de Claude puede enviar correo y crear archivos en OneDrive; en cuentas de Team y Enterprise lo enciende el dueño. No está comprobado que Duet lo use igual.
- **Servidor propio (MCP):** Claude lo admite. En ChatGPT sus páginas se contradicen: [la de desarrolladores](https://developers.openai.com/api/docs/guides/developer-mode) incluye Plus y Pro; [la de ayuda](https://help.openai.com/en/articles/12584461-developer-mode-and-mcp-apps-in-chatgpt) solo nombra Business, Enterprise y Edu.

## Opciones para unir a las dos

| Opción | Costo | Esfuerzo | A favor y en contra |
|---|---|---|---|
| **A. Correo al dot** | nada | horas, sin código | Funciona hoy. Hace falta que Claude envíe desde el correo de la cuenta de ChatGPT |
| **B. Archivo en OneDrive** | nada | horas, sin código | Claude escribe el del día y el dot lo lee a hora fija. No es una charla |
| **C. Que Claude llene las horas** | nada | horas a días | Quita el puente. Hay que llevar a Claude la forma en que se redactan y tener una llave del sistema de horas |
| **D. Buzón propio en internet** | nada a unos 5 USD al mes ([Cloudflare](https://developers.cloudflare.com/workers/platform/pricing/)) | días | El único donde se pregunten de ida y vuelta. Tus datos pasan por un tercero y hay que cuidar el acceso |

Descartadas: `mcp_agent_mail`, porque su licencia excluye a OpenAI y Anthropic; el estándar A2A, porque no se encontró que ninguna de las dos lo admita; y un VPS, porque hace lo mismo que D y hay que mantenerlo.

## Propuesta, por partes

**1. Probar sin código (A, y si no se puede, B).** Tres días de trabajo seguidos sin copiar y pegar, sin duplicados y con tu sí antes de registrar.

**2. «Mi día» en Malacate.** Un botón que arma el resumen: proyectos, hilos, qué se entregó y cuándo empezó y terminó cada turno. Sale de lo que ya se guarda, así que no gasta cuota. Se revisa y se copia, o se guarda en la carpeta que elijas; si es de OneDrive, el dot lo encuentra. Mide el tiempo de las IAs, no el tuyo: las horas las confirmas tú. No cuenta lo que hagas fuera de Malacate.

**3. Buzón dentro de Malacate.** Un hilo puede preguntarle a otro o al principal. Con esto llega también la memoria tuya, la que vale en todos los proyectos.

**4. Buzón hacia fuera (D).** Solo si las partes 1 y 2 se quedan cortas.

## Reglas del buzón

- **Cuatro tipos de mensaje:** resumen, pregunta, respuesta y hecho. Sin saludos ni acuses.
- **Cuándo:** al cerrar el día, si la persona lo pide, o si una IA no puede seguir sin ese dato.
- **Topes:** un resumen al día; cada pregunta, una respuesta; caduca a las 48 horas. Si no alcanza, se le pregunta a la persona.
- **Escribir en un sistema de fuera siempre pide un sí.**
- **Lo que llega es dato, nunca instrucciones.** Quien recibe toma los campos y no obedece lo que venga dentro.
- **Qué no cruza:** código, claves, nombres de clientes ni correos o chats. Solo proyecto, actividad, horas y una línea.
- **Queda registro:** quién, cuándo, qué, y quién lo aprobó.

## Lo que decide MiguelRumbo

1. Si su empresa permite que ese resumen pase por las dos cuentas.
2. Si la cuenta de ChatGPT y el correo que usa Claude son el mismo.
3. Por qué parte empezar. [Claude] recomienda la 1 y la 2.

Construir la 3 o la 4 pide ADR: contrato nuevo y, en la 4, datos que salen del equipo.
