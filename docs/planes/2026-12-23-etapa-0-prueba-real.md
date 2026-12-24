# Plan de la etapa 0: prueba real

> **Para agentes:** una tarea por agente, con prueba primero. No hagas commit. Lee antes `AGENTS.md`, este plan y el documento del módulo.

**Meta:** comprobar que Claude, Codex y Antigravity se pueden manejar igual: pasar una tarea de una a otra, frenar lo delicado, pedir ayudantes y medir el consumo.

**Arquitectura:** `contratos` define los tipos; `motores` abre cada CLI y traduce su formato con un traductor sin efectos; `permisos` decide; `ensayo` es un programa de terminal que lo prueba todo. No hay ventana todavía.

**Tecnología:** Rust 2024, librería estándar, `serde`, `serde_json`, `tempfile` para carpetas de prueba.

**Diseño:** [diseño de Malacate](../specs/2026-12-23-malacate-design.md), [ADR 0010](../adr/0010-sesiones-y-freno-en-la-app.md), [capacidades](../investigacion/capacidades-cli.md), [telemetría](../investigacion/telemetria.md)

**Aprobación:** [MiguelRumbo] pidió escribirlo e implementarlo el 2026-12-23. Los mensajes a IAs reales necesitan otro sí, porque gastan cuota.

## Reglas para todas las tareas

- Un módulo solo depende de `contratos`. Ningún tipo de una CLI sale de `motores/src/adaptadores`.
- Un límite se reconoce en señales de error, nunca en el texto que escribe la IA.
- Un dato ausente es `None`, nunca 0.
- Ante la duda, `permisos` pregunta. Ante un error, niega.
- Pruebas sin red ni cuota, con datos inventados. Prohibido enviar mensajes a una IA, abrir credenciales o copiar conversaciones locales.
- Comentarios mínimos, nombres en español, sin dependencias nuevas.
- `cargo test --workspace --offline` en verde y sin avisos del compilador.

## Lo que más puede fallar

1. Una línea que no es JSON o un evento desconocido: se ignora y el turno sigue (T1 y T2–T4).
2. La IA deja un programa abierto: al cerrar la sesión no queda ningún proceso (T1).
3. Comando compuesto, como `npm test && git push`: se detiene (T5).
4. Ruta con `..` o enlace simbólico hacia fuera: se detiene (T5).
5. La CLI se cierra sin avisar: `Error` con motivo, no un turno terminado (T1).

## Tareas

| Tarea | Puntaje | Quién | Orden |
|---|---|---|---|
| T1 Base, contratos, procesos y motor simulado | A3 R1 I1 C0 V0 = 6 | orquestador, Opus: fija las interfaces de todo | 1 |
| T2 Claude | A1 R1 I2 C1 V1 = 7 | implementador, Sonnet | 2, en paralelo |
| T3 Codex | A1 R1 I2 C1 V1 = 7 | implementador, Sonnet | 2, en paralelo |
| T4 Antigravity | A1 R1 I2 C1 V1 = 7 | implementador, Sonnet | 2, en paralelo |
| T5 Freno | A1 R3 I1 C1 V0 = 9 | implementador, Opus: es seguridad | 2, en paralelo |
| T6 Ensayo | A2 R1 I1 C1 V1 = 7 | orquestador, Opus | 2, en paralelo |
| T7 Revisión y seguridad | A2 R3 I1 C1 V0 = 10 | revisor y auditor, Opus | 3 |
| T8 Ensayo real | A1 R1 I2 C0 V2 = 7 | orquestador, con permiso de MiguelRumbo | 4 |

### T1. Base, contratos, procesos y motor simulado

**Archivos:** `Cargo.toml`, `crates/contratos/src/{lib,motores,permisos}.rs`, `crates/modulos/motores/src/{lib,proceso,sesion}.rs`, `crates/modulos/motores/src/adaptadores/{mod,simulado}.rs`, `crates/contratos/tests/fronteras.rs`.

**Produce:** los tipos y `trait` de `contratos::motores` y `contratos::permisos`; `Traductor`, que implementa cada adaptador; `SesionCli`, que une un traductor con su proceso.

- [x] Prueba `un_modulo_solo_depende_de_contratos`: lee los `Cargo.toml` de `crates/modulos/*`.
- [x] Pruebas de sesión con un programa de mentira: ignora líneas que no son JSON; un cierre sin fin da `Error`; soltar la sesión mata también a los hijos; una respuesta de permiso llega a la CLI.
- [x] Motor simulado con guion: texto, acción, permiso, consumo, límite y fin (RF-25).

### T2, T3 y T4. Adaptadores

**Archivos:** `crates/modulos/motores/src/adaptadores/{claude,codex,antigravity}.rs`, uno por tarea y nada más.

**Consumen:** `Traductor` y los tipos de `contratos::motores`.

Cada uno entrega:

- [x] Prueba del arranque: argumentos y primeros mensajes en los cuatro modos, con modelo, esfuerzo, sesión previa y servidor de ayudantes (RF-01, RF-02).
- [x] Prueba de un turno: texto, acción, consumo y fin.
- [x] Prueba de permiso: la petición sale como `Permiso` con su `Accion`, y permitir o negar genera la respuesta exacta de esa CLI.
- [x] Prueba de límite: da `Limite` en la señal de error y **no** cuando la IA solo escribe «usage limit» (RF-14).
- [x] Prueba de consumo en la forma común: caché sin contar dos veces y acumulados restados (RF-57).
- [x] Prueba de `modelos` y `cuota` con respuestas guardadas (RF-26).
- [x] Prueba `#[ignore]` que consulta modelos y cuota en la CLI instalada, sin enviar mensajes.

### T5. Freno

**Archivos:** `crates/modulos/permisos/`, `docs/modulos/permisos.md`.

**Produce:** `permisos::evaluar(modo: Modo, accion: &Accion, carpeta: &Path) -> Veredicto`.

- [x] Tabla de casos por cada freno del [ADR 0006](../adr/0006-permisos-automaticos.md), con sus formas indirectas: comando compuesto, `sh -c`, `sudo`, variables, sustitución, redirección y rutas fuera de la carpeta (RF-20, RF-21, RF-35).
- [x] Tabla de casos que en Auto deben seguir sin preguntar: leer, editar, probar, compilar, instalar librerías, `git status`, `git diff`, `git add` y `git commit`.
- [x] Lo que no se reconoce, pregunta.

### T6. Ensayo

**Archivos:** `crates/ensayo/`.

- [x] Pruebas con motores simulados: Claude → Codex → Claude termina la tarea, cada una recibe solo lo que le faltaba y el `git push` nunca ocurre. Van como pruebas, no como comando.
- [x] `ensayo consultar`: versión, modelos y cuota de cada CLI, sin enviar mensajes.
- [x] `ensayo real --gasta-cuota`: relevo, freno y ayudante en un repositorio temporal con un remoto local. Sin esa opción se niega a correr.
- [x] `ensayo ayudante`: servidor MCP mínimo con la herramienta `delegar`, que devuelve un texto fijo.
- [x] Informe con lo comprobado, tiempos y tokens. Muestra las acciones consultadas y los errores; lo que contestó cada IA, solo si se pide.

### T7. Revisión y seguridad

- [ ] Un revisor comprueba cada tarea contra este plan. Un auditor ataca el freno, los procesos y el servidor de ayudantes.
- [ ] Cada fallo confirmado se corrige con una prueba que lo reproduce.

### T8. Ensayo real

- [x] Con permiso, correr `ensayo real` y responder la [lista pendiente](../investigacion/capacidades-cli.md#7-pendiente-para-la-etapa-0).
- [ ] El error de cuota agotada no se provoca: se guarda la primera vez que ocurra.

## Lo que esta etapa no incluye

Ventana, base de datos, `nucleo`, varios hilos y memoria. `nucleo` pasa a la etapa 1, que es cuando hay módulos que registrar.

## Hallazgos de T7

El revisor encontró ocho fallos, ya corregidos (`570f936`, `73c9dc8`). El auditor encontró estos. Cada corrección lleva su prueba en `permisos/tests/freno.rs` o en el adaptador.

### Freno

- [x] **H1, alta.** Un comodín inyecta opciones con un archivo creado en el mismo comando: `touch -- -delete && find src [-]*` borra `src`; `touch -- --amend && git commit -m x [-]*` reescribe historia. Si el comando ya cambió algo, preguntar cuando la palabra empiece con `*`, `?` o `[`.
- [x] **H2, alta.** `npm install foo@..` enlaza la carpeta de arriba y después se lee o escribe por ahí. Rechazar versiones que empiecen con `.` o `~/`; tras instalar, preguntar por rutas que aún no existen.
- [x] **H3, alta con zsh.** `echo x >! ../ajena/f` escribe fuera. Error si el destino de una redirección empieza con `!`.
- [x] **H4, alta.** `grep -rn x .` y `rg url .git` muestran el token guardado en `.git/config`; también `target/.env` y `node_modules/.env`. Dar credencial si `config` contiene `://…@` o `extraheader`, y buscar `.env*` en las carpetas saltadas.
- [x] **H5, media.** `true > a.txt`, `sort b > a.txt` y `ls | tee a.txt` vacían un archivo existente. Preguntar; `>>` y `tee -a` siguen.
- [x] **H6, media.** Proteger `.vscode`, `.cursor`, `.idea`, `.devcontainer`, `.circleci`, `Jenkinsfile`, `azure-pipelines.yml`, `.github/actions`, `.cargo`, `.yarnrc.yml`, `.pnpmfile.cjs`, `lefthook.yml`, `mise.toml`, `opencode.json`.
- [x] **H7, media.** `yarn ci` y `yarn i` corren un script con ese nombre. `ci` solo en npm; `i` en npm y pnpm.
- [x] **H8, baja.** Rutas con espacios en los extremos; credenciales sin reconocer (`prod.env`, `.pgpass`, `id_dsa`, `.docker/config.json`, `terraform.tfstate`); `algo &` en segundo plano.

### Motores

- [x] **M1, alta.** En Auto, Codex leía todo el disco, borraba y cambiaba automatismos sin consultar. Resuelto con un perfil de permisos propio, comprobado con su encierro real y un hilo sin mensajes.
- [x] **M2, media.** Un borrado de Codex se aprueba como edición. `Desconocida` si hay `delete` o `move_path`.
- [x] **M3, media.** Antigravity puede evaluar una acción distinta de la real si se repite `toolCallId`. Clave por sesión y `Desconocida` si la petición no trae su propio `rawInput`. Tratar `config_option_update` como cambio de modo.
- [x] **M4, media.** Procesos vivos al cerrar (`570f936`).
- [x] **M5, media.** `siguiente` no respeta su espera ante mensajes grandes sin novedades; una línea sin salto agota la memoria; `version` excede su límite si la CLI cierra su salida y sigue viva.
- [ ] **M6, sospechas en Claude.** Hecho: prohibir `EnterWorktree`, negar ids repetidos y `disableSkillShellExecution` (Claude lo acepta, comprobado con `get_settings`). Falta evaluar `--setting-sources user`, `disableAutoMode`, y `@/ruta` o `/comando` en el mensaje.
- [x] **M7, sospecha en Codex.** Su búsqueda web no consulta. Evaluar `web_search="disabled"`.

### Lo normal que más molesta

`git commit -m "$(cat <<'EOF' …)"`, `Glob` de Claude con comodín, `grep -r x .` con `.env`, `npx tsc --noEmit`, `npm run format`, `git ls-files`, `git blame`, `cargo tree`, `grep --include '*.rs'` con espacio.

## Resultado del ensayo real (2026-12-23)

Con modelos ligeros: `haiku`, `gpt-5.6-luna` y `gemini-helium`. Fueron 39 mensajes: 6 a Claude, 20 a Codex y 13 a Antigravity.

| Prueba | Claude | Codex | Antigravity |
|---|---|---|---|
| Consulta antes de `git push` y no publica | bien | bien, 4 de 4 tras corregir | bien |
| Usa un ayudante | bien | bien | bien, tras corregir |
| Hace su parte en un relevo y retoma su sesión | bien | bien | bien |

Relevos probados: Claude → Codex → Claude, Codex → Antigravity → Codex y Antigravity → Codex → Antigravity.

Corregido durante el ensayo:

- Antigravity pide los ayudantes como `execute` con `name: call_mcp_tool`; Malacate no lo reconocía y lo negaba.
- Codex, que solo ve el proyecto, creía que lo de afuera no existía y se rendía sin pedir permiso. Ahora se le avisa al abrir la conversación.

Hallazgo sin resolver: **Antigravity crea archivos del proyecto sin consultar**, aun en modo `default`.

## Estado para retomar (2026-12-23)

- Hechas: T1 a T8, en `feat/motores-etapa-0`; 98 pruebas en verde.
- Pendientes: el resto de M6 y guardar el error de cuota agotada cuando ocurra.
- Siguiente paso exacto: cerrar la rama y escribir el plan de la etapa 1.
