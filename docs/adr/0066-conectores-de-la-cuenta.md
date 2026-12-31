# 0066: Los conectores de la cuenta de cada IA se eligen por proyecto

- Estado: propuesto
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que se vean y se puedan usar los que las IAs cargan «desde sus servidores»; [Claude] que nazcan apagados y pregunten
- Afecta a: capacidades 0.5.0, motores 0.12.0, hilos, app

## Contexto y problema

Quien conecta su correo o sus notas en claude.ai o en ChatGPT los tiene también en Claude Code y en Codex. Malacate los dejaba fuera sin decirlo: la CLI los usaría por su cuenta, y son lo más delicado de la cuenta.

No están en el equipo. Solo la CLI, con la sesión de la persona, puede decir cuáles hay.

## Opciones consideradas

1. **Dejarlos entrar todos**, como cuando se usa la CLI sola. Una IA en Auto leería el correo sin preguntar.
2. **Seguir sin ellos** y configurar cada uno aparte. Muchos no se pueden: piden iniciar sesión en una página.
3. **Que la persona encienda los que quiera, por proyecto**, y que cada uso pase por los permisos.

## Decisión

La 3.

- **Buscar en mi cuenta** abre la CLI, le pide la lista y la cierra. No gasta mensajes ni usa ninguno. Solo ocurre al pulsarlo.
- Se guarda el nombre y el identificador. **Ninguna clave pasa por Malacate**: quien entra es la CLI, con su propia sesión.
- **Nacen apagados.** Claude y Codex se abren solo con los elegidos para ese proyecto.
- **Cada uso pregunta**, también en Auto, con los datos a la vista. «Permitir siempre» vale para esa herramienta, como en los demás conectores. Lo pregunta el filtro que corre antes de cada acción; sin él, no se abre ninguno.
- Se llaman «Notas · cuenta de Claude», para no confundirlos con uno de Malacate.
- El revisor y los hilos a ciegas no los reciben.

## Consecuencias

- **Lo que un conector contesta le llega directo a la IA**, no por Malacate: no se marca como información ni se le tapan claves, como a los otros. Por eso se eligen de uno en uno.
- En **Acceso completo**, Codex carga todos los de la cuenta si no se eligió ninguno, como antes. También ahí se pregunta en cada uso.
- Una lista vacía no borra lo elegido: con la sesión vencida, Claude dice que no hay ninguno.
- Lo sostienen formas de las CLIs que no están documentadas. Se comprobó con Claude Code 2.1.358 y Codex 0.180.0 contra una cuenta de mentira. **Con una cuenta de verdad falta**, y se hace en el equipo de la persona.
- Copilot, OpenCode y Antigravity no tienen conectores de cuenta que se puedan pedir así.
