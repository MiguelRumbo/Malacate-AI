# Módulo `permisos`

- Estado: planeado
- Contrato: `crates/contratos/src/permisos.rs` · versión 0.1.0 (borrador)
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

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `evaluar` | proyecto, hilo, modo, `Accion` | `Veredicto`: permitir, negar o preguntar | ninguno: ante un fallo, niega |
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
3. En Auto, si está en la lista de frenos o no se puede clasificar, pregunta.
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

RF-20, RF-21 y RF-35. Pruebas negativas: regla contradictoria, solicitud vencida, comando compuesto, ruta fuera del proyecto y cada acción de la lista en modo Auto.

## Pendientes y riesgos

- El freno depende de lo que cada CLI deje interceptar. La etapa 0 debe comprobarlo con acciones reales.
- Instalar librerías sin preguntar acepta cierto riesgo; se puede cambiar por proyecto.
