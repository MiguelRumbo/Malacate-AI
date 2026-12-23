# Módulo `delegacion`

- Estado: planeado, etapa 2
- Contrato: `crates/contratos/src/delegacion.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/delegacion/` · pantalla: `app/src/modulos/delegacion/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación ([ADR 0007](../adr/0007-reparto-y-delegacion.md))

## Propósito

Deja que la IA principal pida ayuda a otras IAs. Ofrece una herramienta local por MCP (la forma común de darle herramientas a una IA).

## Contrato

### Herramientas que ofrece a las IAs

| Herramienta | Recibe | Devuelve | Errores |
|---|---|---|---|
| `delegar` | tipo de tarea, objetivo | al instante, un número de ayudante | `TopeAlcanzado`, `SinPermiso` |
| `estado` | número de ayudante | en qué va, con qué IA y por qué se eligió | `NoExiste` |
| `resultado` | número de ayudante | el resumen que entregó, si ya terminó | `NoExiste`, `AunTrabaja` |

`delegar` responde al instante porque Codex corta una herramienta a los 60 segundos.

### Eventos que emite

Ninguno propio: el ayudante es un hilo y avisa con los eventos de [`hilos`](hilos.md).

### Puertos que necesita

Ninguno.

## Límites que aplica la app, no la IA

- Un ayudante no puede delegar.
- No tiene más permisos que quien lo pidió.
- Hay tres a la vez de inicio.
- Dos nunca escriben en la misma copia.
- Ninguna regla puede usar una IA apagada en el proyecto.

La IA principal propone el tipo de tarea; las [reglas de reparto](reparto.md) eligen a la IA.

## Dependencias

- Del núcleo: configuración, errores.
- De otros contratos: `hilos`.

Para no crear un ciclo, `app/src-tauri` entrega la dirección del servidor a `motores` al arrancar. `hilos` crea una **llave temporal** por turno, la entrega a `motores` al iniciarlo y ofrece `identificar` para saber de qué hilo es. Este módulo solo pregunta; la llave caduca con el turno.

## Cómo apagarlo

- Flag: `modules.delegacion.enabled = false`.
- Apagado: el servidor no arranca, las IAs no reciben las herramientas y cada hilo trabaja solo.

## Flujo principal

1. La IA principal llama a `delegar`.
2. Se comprueba la llave y los límites.
3. `hilos` abre el ayudante como hilo hijo y pide a `reparto` quién trabaja.
4. La IA principal consulta `estado` y recoge `resultado`.

## Decisiones de diseño

- Responder al instante y consultar aparte, para que ningún límite de tiempo de una CLI importe.
- El servidor solo atiende a este equipo: ver [seguridad](../seguridad.md).

## Cómo probarlo

RF-37 con el motor simulado. Casos: un ayudante que intenta delegar, un cuarto ayudante, llave vencida o de otro hilo y modo con más permisos que el padre.

## Pendientes y riesgos

- Falta comprobar en la etapa 0 que las tres IAs llaman bien a `delegar` ([pendientes](../investigacion/capacidades-cli.md#7-pendiente-para-la-etapa-0)).
- Una IA podría saltarse el control ejecutando otra CLI desde la terminal.
- Más agentes gastan más cuota.
