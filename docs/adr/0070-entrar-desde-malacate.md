# 0070: Entrar en la cuenta de cada IA desde Malacate

- Estado: propuesto, como prueba de concepto en la rama `prueba/inicios-de-sesion`
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] ver cómo sería, en Windows y Linux; [Claude] cómo se arma
- Afecta a: motores 0.12.0, nucleo, app

## Contexto y problema

Para empezar hay que abrir una terminal por IA y escribir su comando. MiguelRumbo quiere un botón, con su plan y sin llaves de API, y que los modelos aparezcan solos. La regla RNF-02 dice que Malacate no lee, guarda ni transmite claves.

## Opciones consideradas

1. **Pedirle a cada programa oficial que inicie la sesión**, oculto, y abrir su página en el navegador. La sesión la guarda él.
2. **Que Malacate sea quien entra** («Sign in with ChatGPT» para apps abiertas y locales, o el kit de Copilot dentro de la app). Sin programas aparte, pero tendría que guardar y renovar las llaves, y en ChatGPT construir su propio agente. Lo de Copilot quedaría fuera del aislamiento.
3. **Dejarlo como está.**

## Decisión

La 1. `Motor::cuentas` dice con qué se puede entrar y si hay alguien dentro; `Motor::entrar` devuelve una `Entrada` que da pasos hasta `Dentro`. Soltarla cancela.

| IA | Cómo | Quién abre la página |
|---|---|---|
| Codex | `account/login/start` de `codex app-server` | Malacate |
| Antigravity | `authenticate` de `agy acp`, con `oauth-personal` | Antigravity |
| Copilot | `copilot login`; si no ve un navegador, da un código | Copilot, o Malacate con el código |
| OpenCode | `/provider/…/oauth` de `opencode serve`, para ChatGPT y GitHub Copilot | Malacate |
| Claude | sin botón: se enseña `claude auth login` | — |

- **Claude va sin botón.** Anthropic no permite que otra app ofrezca el inicio de sesión de claude.ai; sí que la persona entre en Claude Code sin modificar ([condiciones](https://code.claude.com/docs/en/legal-and-compliance), leídas el 2026-12-31).
- **Solo se abren direcciones oficiales:** `auth.openai.com/oauth/authorize` y `github.com`. La pantalla nunca manda una dirección.
- **Una a la vez, y 10 minutos como mucho.** Codex y OpenCode vuelven de la página por el mismo puerto.
- **El servidor de OpenCode** escucha solo en este equipo, con una contraseña al azar, y se cierra al terminar.
- **No se guarda ni se enseña el correo**, solo el plan si la IA lo dice.

## Consecuencias

- Sigue haciendo falta tener instalado cada programa.
- Si uno cambia su forma de entrar, ese botón deja de servir hasta corregirlo. El flujo [Entrar](../../.github/workflows/entrar.yml) lo prueba en Linux y en Windows 11, sin cuentas, hasta donde le tocaría a la persona.
- En Linux, Copilot pide un llavero del sistema: sin él no guarda la sesión y lo dice.
- **Sin comprobar:** terminar de entrar con una cuenta de verdad, en ninguno de los dos sistemas.
