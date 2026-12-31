# 0071: Lo que la cuenta de cada IA ya trae se ve sin pedirlo

- Estado: propuesto
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que se vean los conectores y skills que las IAs «ya traen de sus servidores», con ajustes generales y otros por proyecto, y una guía de comandos en vez de botones para iniciar sesión; [Claude] cómo se averigua
- Afecta a: capacidades 0.6.0, motores, aislamiento, app
- Cambia: [0066](0066-conectores-de-la-cuenta.md) («Solo ocurre al pulsarlo») y lo que [0065](0065-lo-que-ya-trae-cada-ia.md) dejaba fuera

## Contexto y problema

En Windows, con la 0.4.0, la pantalla decía «No encontré nada suyo en este equipo» de una cuenta que sí tiene conectores y skills. Había cinco causas:

1. La cuenta solo se consultaba con un botón, dentro del panel de cada IA. Desde fuera no se veía que faltaba pulsarlo.
2. Solo salían las IAs que trabajan en ese proyecto. En uno con Claude nada más, Codex no existía.
3. **Claude Code ya baja las skills y los plugins de la cuenta al equipo**, y Malacate se saltaba esas carpetas: `skills/synced/<organización>_<cuenta>/` y `plugins/synced/<organización>_<cuenta>/`.
4. Claude contesta al momento una lista vacía con `connectorsPending`, y la completa después. Si tardaba, Malacate se quedaba con la vacía.
5. Sin sesión en la CLI, también se decía «no encontré».

## Opciones consideradas

1. **Dejar el botón** y explicarlo mejor.
2. **Leer la cuenta por internet** con la sesión de la CLI. Sería leer sus claves: lo prohíbe RNF-02.
3. **Preguntarles a las CLIs al entrar a la pantalla**, y leer lo que ya bajaron.

## Decisión

La 3.

- **Al entrar a «Conectores y skills» se pregunta a todas las CLIs a la vez**, una vez cada media hora, o al pulsar «Volver a revisar». No gasta mensajes ni usa ningún conector. Con «Conectores y skills» apagado en Ajustes generales, no se pregunta.
- **Salen todas las IAs instaladas.** De la que no trabaja en el proyecto se ve lo suyo y no se puede encender ahí.
- **Se dice qué falta:** instalar su programa, iniciar sesión en él, o que no contestó. Los dos primeros llevan a la guía de instalación.
- **Lo bajado se lee de la carpeta de la cuenta que tiene la sesión**, según `oauthAccount` en `.claude.json`. Lo de otra cuenta que quedó en el disco no sale.
- A Claude se le pide con `CLAUDE_CODE_SYNC_SKILLS=1` que baje lo suyo también al preguntarle, y se espera hasta 15 segundos.
- Los plugins que Codex bajó de la cuenta de ChatGPT se leen de su caché, aunque no estén en `config.toml`.
- **En Windows, encerrada, Claude recibe los plugins de su cuenta sin ganchos ni servidores**, como los demás (ADR 0065).
- Los conectores siguen naciendo apagados y preguntando en cada uso: eso no cambia.

Con esto van otras tres decisiones de pantalla:

- **Ajustes generales** vale para toda la app. La pestaña **Ajustes** de cada proyecto tiene sus permisos y su aislamiento.
- **Pulsar un proyecto en la barra siempre lo abre**, desde donde sea. Antes, en Ajustes y en Consumo solo cambiaba de quién se hablaba. Consumo ya tiene su propio selector de proyecto.
- **La guía para instalar las IAs enseña y copia comandos; no los corre.** La persona ve qué se instala, y Malacate no toca sus sesiones. Sustituye a los botones de la prueba de inicios de sesión (RF-120), que MiguelRumbo descartó.

## Consecuencias

- **Las skills guardadas en ChatGPT no se pueden enseñar.** Codex las pide a su servicio durante cada mensaje y su programa no ofrece ninguna forma de listarlas. La pantalla lo dice.
- **Copilot, OpenCode y Antigravity no informan** qué hay en la cuenta. La pantalla también lo dice.
- La primera vez, entrar a la pantalla abre Claude Code y Codex unos segundos.
- Las carpetas `synced` y `connectorsPending` no están documentadas como contrato: pueden cambiar. Si cambian, no sale lo de la cuenta y lo demás sigue igual.
- Se comprobó con Claude Code 2.1.358 y una cuenta de mentira, sin internet: carga las skills de la cuenta y, sin sesión, lo dice. **Falta una cuenta de verdad**: que baje de cero las skills, los conectores reales y los plugins de ChatGPT.
