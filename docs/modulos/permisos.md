# Módulo `permisos`

- Estado: en construcción. Existe el freno (`evaluar`); faltan solicitudes, reglas recordadas y pantalla
- Contrato: `crates/contratos/src/permisos.rs` · versión 0.3.0
- Código: `crates/modulos/permisos/` · pantalla: `app/src/modulos/permisos/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación

## Propósito

Decide si una acción procede, se niega o se pregunta. Reúne en una lista todo lo que espera a la persona.

## Modos

Se llaman igual en toda la app; cada adaptador de [`motores`](motores.md) los traduce a su CLI ([ADR 0006](../adr/0006-permisos-automaticos.md)).

| Modo | Qué significa |
|---|---|
| **Plan** | La IA planea antes de actuar |
| **Preguntar** | La IA consulta antes de actuar. En Codex no consulta cada comando |
| **Auto** (inicial) | Trabaja sola: lee, edita en su copia, prueba e instala librerías del proyecto. Todo queda registrado |
| **Sin freno** | No se detiene ante nada, tampoco ante la lista de abajo. Se enciende desde Ajustes, por proyecto y con aviso. Todo queda registrado |

### Lo que en Auto siempre se detiene

No admite «recordar»:

- Publicar: `push`, pull request, despliegue o envío de mensajes.
- Borrar algo que no se pueda recuperar, o reescribir la historia de Git.
- Tocar archivos fuera de la copia del hilo.
- Usar permisos de administrador o cambiar el sistema.
- Leer credenciales.
- Gastar dinero.
- Cambiar sus propios permisos.

Si una CLI no permite interceptar una de estas acciones, la app lo dice y no ofrece Auto con ese motor hasta resolverlo.

## El freno construido

En Auto solo procede lo que se reconoce por completo como seguro. Si una parte del comando no se entiende, se pregunta por todo el comando. Los motivos de la lista de arriba sirven para explicar la pregunta, no para decidir.

| Procede solo en Auto | Pregunta aunque parezca normal |
|---|---|
| Leer, buscar, crear, copiar y mover dentro de la copia | Copiar, mover o redirigir (`>`) encima de un archivo que ya existe |
| `cargo`, `npm`, `pnpm`, `yarn`, `pytest`, `go` y `make` para probar, compilar o revisar | Ejecutar un programa suelto (`python x.py`, `./x.sh`): su nombre no dice si publica o borra |
| `make` sin objetivo o con `all`, `build`, `test`, `check`, `lint` | Cualquier otro objetivo, como `deploy` o `clean` |
| Instalar librerías del registro en el proyecto | Instalar desde una dirección, una carpeta o para todo el equipo; usar después, en el mismo comando, una ruta que aún no existe |
| Git local: ver, agregar, guardar cambios y crear una rama | `--amend`, `--no-verify`, cambiar de rama, `fetch`, `pull`, `push` |
| `malacate/delegar`, `malacate/estado` y `malacate/resultado` | Toda conexión a internet y cualquier otra herramienta |

También pregunta por:

- Rutas que salen de la copia, también con `..` o enlaces simbólicos.
- Contraseñas y llaves (`.env`, `*.pem`, `id_rsa`…), también si una búsqueda en toda una carpeta las alcanza.
- Un token guardado en `.git/config`, si la búsqueda lo alcanza.
- Comandos en segundo plano (`&`), porque seguirían vivos tras el turno.
- Un comodín inicial (`*`, `?`, `[`) después de que el comando ya cambió algo: un archivo recién creado podría volverse una opción.
- Cambios en `.git`, `.claude`, `.codex`, `.vscode`, `.cargo`, `.github/workflows` y otros archivos que dan permisos o lanzan programas.
- Todo, si la carpeta del hilo es la raíz del disco o la carpeta personal.

En Plan proceden las lecturas y los comandos que solo leen; un comando que cambia algo pregunta y editar un archivo se niega.

### Lo que el freno no puede ver

- **Lo que hace por dentro** una prueba, una compilación, una instalación o un gancho de Git. La IA puede editar una prueba y después correrla. Aceptarlo es el costo de no preguntar; contenerlo pide aislar el proceso.
- Lo que la CLI no consulta.
- Cambios en el disco entre la decisión y la ejecución, hechos por otro proceso.
- La configuración personal del shell, de Git y de cada herramienta: alias, `PATH`, programas externos.
- Enlaces duros a archivos de fuera, y contraseñas en archivos con nombres comunes o ya guardadas en la historia de Git.
- Si la carpeta no tiene su propio `.git`, Git usa el repositorio que la contiene.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `evaluar` | modo, `Accion`, carpeta del hilo | `Veredicto`: permitir, negar o preguntar | ninguno: ante un fallo, pregunta |
| `pendientes` | proyecto opcional | lista de `Solicitud` | ninguno propio |
| `resolver` | solicitud, respuesta, recordar o no | nada | `YaResuelta`, `Vencida` |
| `reglas` | proyecto | lista de `ReglaPermiso` | ninguno propio |
| `quitar_regla` | id | nada | `NoExiste` |

### Eventos que emite

| Evento | Contiene | Cuándo |
|---|---|---|
| `permisos.solicitud` | `Solicitud` | una acción espera respuesta |
| `permisos.resuelta` | solicitud, respuesta | se aprueba, niega o vence |

### Puertos que necesita

`RepositorioPermisos` (SQLite, en este módulo).

## Dependencias

- Del núcleo: base de datos, eventos, reloj.
- De otros contratos: ninguno.

## Cómo apagarlo

No se apaga: es parte del corazón de la app.

## Flujo principal

1. Clasifica la acción: leer, escribir, ejecutar, red, publicar o borrar.
2. Busca una regla de negar.
3. En Auto, si no se reconoce por completo como segura, pregunta.
4. Si no, en Auto procede; en los demás modos manda el modo.
5. Guarda qué se decidió, quién y cuándo.

## Decisiones de diseño

- Automático por defecto con un freno propio, igual para todas las IAs (2026-12-23, [ADR 0006](../adr/0006-permisos-automaticos.md)).
- Fallo cerrado para las acciones de la lista y ante un error o tiempo agotado: equivalen a no.
- Negar siempre gana sobre permitir.
- La persona puede agregar frenos o permitir comandos concretos que no estén en la lista.
- Una regla recordada vale para ese proyecto y cualquier IA.
- Un relevo no cambia el nivel de permiso.

## Cómo probarlo

`cargo test --offline -p permisos`. Las tablas de `tests/freno.rs` cubren cada freno, sus formas indirectas y lo que debe proceder. Aún sin construir: reglas y solicitudes.

RF-20, RF-21 y RF-35. Pruebas negativas: regla contradictoria, solicitud vencida, comando compuesto, ruta fuera del proyecto y cada acción de la lista en modo Auto.

## Pendientes y riesgos

- El freno depende de lo que cada CLI deje interceptar. La etapa 0 debe comprobarlo con acciones reales.
- Instalar librerías sin preguntar acepta cierto riesgo; se puede cambiar por proyecto.
