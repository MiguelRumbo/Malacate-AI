# ¿Puede Antigravity trabajar en Windows?

Parece que sí, pero no dentro del bloqueo de Malacate con una cuenta de Google. Falta probarlo con el programa real: aquí no está instalado. Pedido de [MiguelRumbo].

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

## Qué falta probar antes de decidir

Se puede sin cuenta ni mensajes: `GOOGLE_GEMINI_BASE_URL` apunta `agy` a un modelo de mentira en este equipo, como se hizo con [Claude y Codex](2026-12-25-filtro-sobre-cada-ia.md).

1. Que el gancho corra con `agy acp` en Windows en cada tipo de acción, y que negar la detenga.
2. Que espere a la persona varios minutos.
3. Que valga con `--dangerously-skip-permissions`: la documentación no lo dice.
4. Que se pueda poner solo para Malacate. El gancho general está en la carpeta personal y afectaría al `agy` que la persona use aparte; el del proyecto lo podría cambiar la propia IA.
5. Si adentro del bloqueo respeta el proxy, por si se elige el B.

Hace falta instalar `agy`, con permiso de MiguelRumbo. Con su cuenta, al final, unos pocos mensajes.
