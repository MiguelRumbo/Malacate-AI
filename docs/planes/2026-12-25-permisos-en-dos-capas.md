# Permisos en dos capas

[MiguelRumbo] pidió dos capas: los permisos propios de cada IA, y encima una de Malacate que filtre antes de llegar al motor.

**Estado:** construido, y [probado con las IAs reales](../investigacion/2026-12-25-filtro-sobre-cada-ia.md#con-las-ias-reales). Aprobado por MiguelRumbo el 2026-12-25, con las dos recomendaciones. También pidió arreglar las demás fallas de las [pruebas en Windows](../investigacion/2026-12-25-pruebas-todo-junto-windows.md). Decisión: [ADR 0045](../adr/0045-permisos-en-dos-capas.md). Requisito nuevo: RF-95.

## Qué verá la persona

Los mismos cuatro niveles, y debajo el nombre que usa cada IA. Al relevar una IA por otra, el nivel se conserva.

| Nivel | Claude | ChatGPT (Codex) | Antigravity |
|---|---|---|---|
| Plan | Planear | Planear, solo lectura | Planear |
| Preguntar | Manual | Solicitar aprobación | Preguntar |
| Auto | Automático | Aprobar por mí | Como hoy |
| Acceso completo (hoy «Sin freno») | Sin permisos | Acceso completo | No se ofrece |

**El filtro de Malacate está en los cuatro niveles y no se apaga.** Pregunta antes de:

1. Publicar o enviar: `push`, pull request, despliegue, mensajes.
2. Borrar sin regreso, o reescribir la historia de Git.
3. Tocar algo fuera del proyecto.
4. Leer contraseñas o llaves.
5. Usar permisos de administrador o cambiar el sistema.
6. Gastar dinero.
7. Cambiar sus propios permisos.
8. Correr algo que esconde lo que hace.

También valen los frenos que la persona agregue. Todo lo demás lo decide la IA con su modo. La tarjeta enseña siempre el comando completo.

Un proyecto que hoy está en Sin freno pasa a Acceso completo, ya con el filtro. En Preguntar, la IA sigue preguntando lo suyo.

## Cómo

```text
IA quiere actuar → filtro (malacate) → permisos
   lista fija o freno propio → pregunta a la persona → sí / no
   lo demás                 → sigue el modo propio de la IA
todo corre dentro del aislamiento del proyecto
```

- El filtro es Malacate abriéndose a sí misma, como ya hace con los ayudantes. Usa el mismo puente y la misma llave.
- Espera a la persona hasta 28 minutos, el tope que ya existe. Si no contesta, no.
- **Claude:** hook con `onFailure: "block"`. Si falla, la acción no corre.
- **Codex:** si falla, la acción pasa. Por eso:
  - el filtro contesta «no» ante cualquier error suyo, y antes de que venza el tiempo de Codex;
  - antes del turno se comprueba con `hooks/list` que esté marcado de confianza; si no, no empieza;
  - si una acción corre sin su aviso `hook/completed`, el turno se corta y se dice.
- La dirección del puente viaja como argumento y no como variable. Eso arregla también F13: Codex sin conectores ni ayudantes.

## Tareas

| # | Tarea | Módulos | Cómo se comprueba |
|---|---|---|---|
| 1 | Llevar el modelo de mentira a las pruebas y repetir ahí lo ya visto; probar además dentro del encierro, con MCP, `write_stdin` y en Linux. Ver si «Aprobar por mí» de Codex funciona en Windows | motores, aislamiento | Cada caso con y sin filtro. **Si algo se salta el filtro, se detiene el plan y se pregunta** |
| 2 | Contrato de `permisos` 0.14, `seguridad.md`, RF-20, RF-95 y RNF-03 | contratos, docs | Lectura; tipos de la pantalla regenerados |
| 3 | `filtrar`: reconoce la lista fija en Bash y PowerShell, y lo que se esconde | permisos | Batería de comandos que deben parar y de cotidianos que deben pasar |
| 4 | El filtro en el puente; la dirección como argumento (F13) | delegacion, aislamiento, app | Malacate cerrada, respuesta rota, tardanza: siempre «no» |
| 5 | Claude: modos propios, hook y tarjeta con el comando (F8) | motores | Con el modelo de mentira, en los cuatro niveles |
| 6 | Codex: modos propios, confianza y corte del turno (F9, F10) | motores, aislamiento | Igual, y además sin confianza y con el filtro roto |
| 7 | Niveles con su nombre por IA, y paso de Sin freno a Acceso completo | hilos, proyectos, app | Pruebas de pantalla; abrir datos de hoy |
| 8 | Prueba real en esta PC | — | Claude y Codex crean, prueba y guardan un cambio en el Banco Simulado sin preguntas de más, y se detienen en `push`, borrar y leer una clave de mentira |

Orden: 1, 2, luego 3 y 4 a la vez, luego 5 y 6 a la vez, 7 y 8. La 5 y la 6 comparten módulo pero no archivo.

La 8 gasta unos 8 mensajes: 4 de Claude y 4 de ChatGPT. Se pide permiso en ese momento.

## Lo que decidió MiguelRumbo

1. **Lo que Malacate no entiende.** Lo decide la IA. Es lo que quita las preguntas de más; a cambio, un comando raro podría publicar sin que Malacate lo note. La otra opción es que siga preguntando en Preguntar y Auto, y pase solo en Acceso completo.
2. **Acceso completo sin aislamiento** («Abierto»). Se permite, con un aviso claro. Ahí solo queda el filtro, sin la pared de Windows.

## Límites

- El filtro lee el comando, no lo que un programa hace por dentro. Eso lo contiene el aislamiento.
- En Protegido hay internet: el aislamiento no impide publicar si el proyecto trae con qué hacerlo.
- Si «Aprobar por mí» de Codex no funciona en Windows, ahí Auto usaría Acceso completo dentro del aislamiento de Malacate, con el filtro y sin el revisor de OpenAI. La pantalla lo diría.
- El revisor de cada IA puede gastar algo de cuota. OpenAI dice que en los planes de ChatGPT no cuenta; Anthropic no lo aclara para Pro y Max.
- Antigravity se queda como hoy: no está instalado aquí para probarlo.
- Blender en Protegido (F7), el mouse (F6) y las demás fallas se arreglan aparte, en la misma rama.

## De dónde sale

La rama parte de `prueba/todo-junto`, porque usa el aislamiento y los préstamos de los PR 16 a 20. Para llegar a `main`, esos van primero.
