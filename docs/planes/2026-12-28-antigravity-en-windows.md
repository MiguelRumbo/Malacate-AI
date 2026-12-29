# Antigravity en Windows

**Estado:** aprobado por MiguelRumbo el 2026-12-28, con las dos recomendaciones. Construidas las tareas 2 a 7; faltan la 1 y la 8, que necesitan su cuenta. **No se une a `main` sin la 1.** Se apoya en lo [medido con el programa real](../investigacion/2026-12-26-antigravity-en-windows.md).

## Qué verá la persona

- En Windows, Antigravity se puede usar en los proyectos en **Abierto**, con sus cuatro niveles: Plan, Preguntar, Auto y Acceso completo.
- En Protegido, Cerrado y Solo mirar no trabaja ahí, y Malacate dice por qué. El relevo se la salta.
- La primera vez avisa: Windows no la encierra; la cuidan sus preguntas y el filtro de Malacate.
- Sus conversaciones en Malacate quedan aparte de las del `agy` de la persona.

En Linux no cambia nada: sigue encerrada.

## Cómo

```text
Antigravity quiere actuar → filtro de Malacate → sus preguntas (ACP) → permisos
```

- **El filtro** va en `config/hooks.json`, en una carpeta de Malacate que recibe con `--gemini-dir`.
- **Antigravity deja pasar la acción si el filtro falla.** Por eso la envoltura contesta `deny`, con salida 0, ante cualquier error, y su plazo es mayor que el del filtro.
- **Nunca se usa `--dangerously-skip-permissions`.** En Acceso completo ella pregunta y Malacate contesta, como con Copilot. Así, un filtro caído no deja pasar sin revisar un comando ni una edición.
- **Hueco que queda si el filtro cae:** leer en el proyecto, usar la carpeta temporal y buscar en internet, que ella no pregunta.
- **Versión mínima 1.6.4.** Con una anterior no se abre: una vieja editaba sin consultar.

## Tareas

| # | Tarea | Módulos | Cómo se comprueba |
|---|---|---|---|
| 1 | Con la cuenta de MiguelRumbo: ver si `--gemini-dir` encuentra su sesión, pidiendo solo modelos y cuota | — | Lista modelos sin mandar mensajes. **Si no la encuentra, se detiene el plan y se pregunta** |
| 2 | ADR que cambia el 0012 en Windows, contrato de `aislamiento` («solo en Abierto»), `seguridad.md` y requisito | contratos, docs | Lectura; tipos de la pantalla regenerados |
| 3 | La envoltura del filtro para Antigravity | motores | Malacate cerrada, respuesta rota y tardanza: siempre «no» |
| 4 | Abrirla sin bloqueo solo en Abierto y en Windows; los cuatro niveles; versión mínima | motores, aislamiento | `agy` real y modelo de mentira, en los cuatro niveles: crear, `git push`, leer una clave falsa, lo que haga un ayudante, y retomar |
| 5 | Que el relevo y el reparto la salten donde no puede trabajar | hilos, reparto | Prueba con un proyecto en Protegido y otro en Abierto |
| 6 | El aviso y el motivo en la pantalla | app | Pruebas de pantalla |
| 7 | Que GitHub la pruebe en Windows, junto a OpenCode y Copilot | CI | El flujo «IAs» pasa |
| 8 | Prueba real en esta PC | — | Crear un archivo, detenerse en `git push` y en una clave falsa, y retomar |

Orden: 1, 2, 3, 4; después 5 y 6 a la vez; 7 y 8. La 2 a la 6 se pueden construir antes de la 1, pero no se unen a `main` sin ella.

La 8 gasta unos 4 mensajes de Antigravity. Se pide permiso en ese momento.

## Decidido por MiguelRumbo

1. **¿Se ofrece Acceso completo?** Sí, con el filtro, igual que las demás IAs en Abierto.
2. **¿Y en un proyecto que no está en Abierto?** No se ofrece, y se explica. Malacate no cambia el aislamiento por su cuenta.

## Riesgos

- Sin bloqueo, un programa que ella ejecute puede tocar lo mismo que la persona. El filtro lee el comando, no lo que hace por dentro. Es igual que Claude y Codex en Abierto.
- Antigravity corre sin preguntar los ganchos, conectores y complementos que traiga el proyecto. Se vio al construir: si los trae, no se abre salvo en Acceso completo ([ADR 0048](../adr/0048-antigravity-en-windows.md)).
- Google puede cambiar sus preguntas o sus ganchos: por eso las tareas 4 y 7 usan el programa real.
