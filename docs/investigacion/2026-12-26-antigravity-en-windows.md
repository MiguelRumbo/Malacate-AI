# ¿Puede Antigravity trabajar en Windows?

Sí, sin el bloqueo de Malacate: la versión actual pregunta antes de actuar y acepta un filtro. Se probó el 2026-12-28 con el programa real (1.6.4) y un modelo de mentira. Falta probarla con una cuenta. Pedido de [MiguelRumbo].

## Qué se comprobó en este equipo

Con el bloqueo de verdad, en Windows 11, y una clave de mentira que ya se borró. No gastó mensajes ni se miró ninguna clave real.

| Desde dentro del bloqueo | Resultado |
|---|---|
| Leer una clave del Administrador de credenciales | no: acceso negado |
| Listar las que hay | no: acceso negado |
| Guardar una | no: acceso negado |
| Descifrar algo cifrado con la cuenta de Windows de la persona (DPAPI) | **sí**, si alcanza el archivo |

Lo primero es bueno: las claves guardadas ahí no se le escapan a ninguna IA. También significa que Antigravity, encerrada, no encontraría su sesión. Lo último no abre nada por sí solo, porque los archivos de fuera siguen cerrados.

## Qué dice Google

| Tema | Documentado |
|---|---|
| Instalación | Hay `agy` para Windows, en `AppData\Local\agy\bin` ([instalar](https://antigravity.google/docs/getting-started.md)) |
| Sesión | En el Administrador de credenciales. No hay opción de guardarla en un archivo. Con `GEMINI_API_KEY` no usa la cuenta: se paga aparte ([entrar](https://antigravity.google/docs/install.md)) |
| Avisar antes de actuar | *Hook* `PreToolUse` para leer, escribir, editar, ejecutar y usar conectores; puede negar. También con `agy acp`, el que usa Malacate, y en Windows ([ganchos](https://antigravity.google/docs/hooks.md), [ACP](https://antigravity.google/docs/ide/extensions/acp.md)) |
| Si el filtro falla o tarda de más | **La acción pasa.** El plazo normal es de 30 s y se puede cambiar |
| Encierro propio | Sí, con la misma base de Windows 11 que Malacate, pero solo para los comandos, no para sus herramientas de archivos ([encierro](https://antigravity.google/docs/sandbox.md)) |
| Salir por un proxy | No lo dice |

## Los caminos

| Camino | A favor | En contra |
|---|---|---|
| **A. Con el filtro de Malacate y sin su bloqueo** (recomendado) | Usa la cuenta de la persona; es lo que ya hacen Claude y Codex en Abierto | Solo en proyectos en Abierto. Si el filtro falla, la acción pasa |
| B. Dentro del bloqueo, con clave de Gemini | Protección completa | Se paga por uso, aparte del plan |
| C. Sacar la sesión del Administrador de credenciales y dársela | Protección completa con la cuenta | Malacate tendría que leer esa clave y no hay forma documentada de entregarla |

El A cambia el [ADR 0012](../adr/0012-encierro-de-antigravity.md), que pide encierro siempre: su motivo era que Antigravity no consulta, y con el gancho sí avisaría. Pide un ADR nuevo y la aprobación de MiguelRumbo.

## Qué pasó con el programa real (2026-12-28)

`agy` 1.6.4 de Google, con la huella y la firma comprobadas. `GOOGLE_GEMINI_BASE_URL` lo apuntó a un modelo de mentira en este equipo: sin cuenta ni mensajes.

**Ya pregunta sola.** El [ADR 0012](../adr/0012-encierro-de-antigravity.md) dice que edita sin consultar. En Windows, con esta versión y en modo `default`, pide permiso por ACP y negar la detiene:

| Acción | Sin filtro | Con el filtro |
|---|---|---|
| Leer en el proyecto | pasa | se puede negar |
| Leer fuera del proyecto | pregunta | se puede negar |
| Crear o editar, dentro o fuera | pregunta | se puede negar |
| Ejecutar un comando | pregunta | se puede negar |
| Leer o escribir en la carpeta temporal | **pasa** | se puede negar o preguntar |
| Buscar en internet | **pasa** | se puede negar |
| Lo que ejecuta un ayudante suyo | pregunta | se puede negar |

**El filtro** (`PreToolUse`, matcher `*`):

| Caso | Resultado |
|---|---|
| Niega, con `--dangerously-skip-permissions` | la detiene |
| Contesta `force_ask`, con o sin esa bandera | pregunta por ACP |
| Contesta `auto_approve` | pasa sin preguntar |
| Truena o se pasa del plazo | **vuelve a sus preguntas propias**; con la bandera, la acción pasa |
| El filtro tarda 4 minutos (plazo de 900 s) | espera, y luego la detiene |
| La persona tarda 4 minutos | espera, y luego ejecuta |

**Solo para Malacate:** `agy acp --gemini-dir <carpeta>` lee de ahí los ajustes, `config/hooks.json` y las conversaciones. No tocó la carpeta `.gemini` de la persona.

**Proxy:** respeta `HTTP_PROXY` para hablar con el modelo.

**Otras diferencias:** negar por ACP termina el turno; negar por el filtro no. El modo `auto` de Google no se ofreció en esta prueba.

## Qué cambia en la propuesta

El camino A sale mejor: el filtro contesta `force_ask` a lo que toca preguntar, y si falla quedan las preguntas de Antigravity. Con eso se podría ofrecer también **Preguntar**. Sin freno es el caso débil: ahí un filtro caído deja pasar todo.

## Qué falta

1. Con una cuenta: que `--gemini-dir` encuentre la sesión del Administrador de credenciales. No se probó; pide que MiguelRumbo inicie sesión.
2. ADR nuevo que cambie el 0012, con su aprobación.
3. Unos pocos mensajes reales, con permiso.
4. Repetir la tabla en Linux: allá sigue encerrada y no se volvió a medir.
