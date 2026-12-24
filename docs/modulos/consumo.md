# Módulo `consumo`

- Estado: se mide desde el corte 1B. Resúmenes, exportar, pausar y borrar construidos en el corte 2C con datos inventados
- Contrato: `crates/contratos/src/consumo.rs` · versión 0.4.0 ([ADR 0023](../adr/0023-varios-repositorios.md), [ADR 0022](../adr/0022-consumo-anterior.md), [ADR 0017](../adr/0017-informes-de-consumo.md))
- Código: `crates/modulos/consumo/` · pantalla: `app/src/modulos/consumo/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación ([ADR 0009](../adr/0009-consumo-local.md))

## Propósito

Responde cuánto se usó, en qué y cuánto tiempo tomó. No dice cuánto queda: eso es de [`cuotas`](cuotas.md).

| Palabra | Qué responde | Dueño |
|---|---|---|
| Contexto usado | ¿Cuánto cabe todavía en esta conversación? | [`contexto`](contexto.md) |
| Cuota | ¿Cuánto me queda del plan? | [`cuotas`](cuotas.md) |
| Consumo | ¿Cuánto se gastó ya? | este módulo |

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `anotar` | una `Medicion` (un turno) | nada. El mismo turno otra vez lo reemplaza; en pausa, o si ya se borró, no guarda y no falla | `ErrorConsumo` |
| `mediciones` | proyecto | sus turnos, por inicio y luego turno | `ErrorConsumo` |
| `informe` | `Filtro` (proyecto, hilo, desde, hasta) y `Por` | total, filas y de cuándo es el precio más viejo usado | `ErrorConsumo` |
| `exportar` | `Filtro` | el texto CSV; el archivo lo escribe la app | `ErrorConsumo` |
| `pausar`, `en_pausa` | proyecto | nada; sí o no | `ErrorConsumo` |
| `buscar_anterior` | proyecto, su carpeta y hasta cuándo | qué hay en los registros de Claude y Codex, sin guardar nada | `ErrorConsumo` |
| `sumar_anterior` | lo mismo | lo guarda, reemplazando lo anterior; en pausa falla | `ErrorConsumo` |
| `quitar_anterior` | proyecto | nada | `ErrorConsumo` |
| `borrar` | proyecto, o `None` para todos | nada; también se lleva lo anterior | `ErrorConsumo` |

### La medición

Un turno (con su IA, modelo pedido, esfuerzo, modo y tarea) y, dentro, los tokens de cada modelo que respondió, en el orden recibido.

| Dato | Aviso |
|---|---|
| Entrada nueva, caché leída, caché escrita, salida | se suman; el razonamiento va dentro de la salida y no se suma otra vez |
| Ausente | se guarda como NULL y se lee como `None`: vacío no es cero. En un informe, un tipo de token que nadie informó también es `None` y la pantalla dice «No disponible». Una cifra que no cabe en la base queda igual |
| Inicio, fin, primer texto, espera de permiso y espera de cuota | milisegundos, con el reloj de la app |
| Tarea | la pone `hilos`; `None` es «sin dato» |

Si el reloj cambió a media medición, se ajusta en vez de rechazarse: el fin no queda antes del inicio, las esperas no son negativas y ni la espera de permiso ni el primer texto pasan de la duración.

### Eventos que emite

Ninguno.

### Almacén

SQLite, todo el SQL en `repositorio.rs`: `consumo_turnos` (una fila por turno), `consumo_tokens` (una por turno y modelo), `consumo_anterior` (lo de antes de Malacate), `consumo_pausas` (proyectos en pausa) y `consumo_borrados` (solo números de turno, para que uno borrado no vuelva). Números y etiquetas; nunca texto de la conversación ni rutas.

## Dependencias

- Del núcleo: base de datos.
- De otros contratos: tipos de `motores` (`Ia`, `Consumo`), `permisos` (`Modo`) y `reparto` (`Tarea`). No escucha eventos: quien mide llama a `anotar`.

## Cómo apagarlo

Por proyecto, con `pausar`: no se guarda nada de lo que pase y no se recupera después. No hay interruptor para toda la app.

## Cálculos

- Un turno pertenece entero al momento en que empezó, en la hora de este equipo (`'localtime'` de SQLite, que respeta el cambio de horario).
- **IA trabajando** = turno − espera de permiso. **Reloj** = unión de los ratos [inicio, fin): lo simultáneo cuenta una vez.
- **Equivalente por API** = cada tipo de token por su precio en la fecha del turno. **Efecto de la caché** = lo que habría costado sin caché menos lo que costó con ella; puede ser negativo.
- Dinero en millonésimas de dólar enteras. Se redondea una sola vez, por turno y modelo; de ahí en adelante solo se suma, así las filas cuadran con el total.
- Las filas suman el total salvo `reloj` y, por modelo, turnos y tiempos.

### Precios

`precios.json` va dentro del binario: la [tabla §5.1](../investigacion/telemetria.md#51-precios-oficiales-consultados-el-2026-12-23-usd-por-millón-tarifa-estándar) con vigencia, tramo, fuente y fecha de consulta. Las filas no se editan: se agregan (ya están las de Gemini 4 desde el 2027-01-12).

- El modelo tiene que coincidir exacto. Solo se quitan `[1m]` y la fecha de versión en Claude, y el nivel de esfuerzo en Antigravity. Cualquier otra cosa queda «sin precio».
- Se marca «estimado»: turno anterior a la primera vigencia; modelo con tramos (se usa el bajo); escritura de caché cuando hay además precio largo (se usa el corto); Claude a través de Antigravity (lista de referencia).
- Escritura de caché sin precio publicado: esos tokens quedan fuera y el turno cuenta en `sin_precio`.

### CSV

Una fila por turno y modelo, con cabecera en español y marca UTF-8. Proyecto, hilo y turno van por número. Los tiempos salen solo en la primera fila de cada turno. Un texto que empieza con `=`, `+`, `-`, `@`, tabulador o retorno lleva un apóstrofo delante.

## Flujo principal

1. Termina un turno y su medición llega a `anotar`. Se deduce de la conversación guardada, también al abrir la app ([ADR 0013](../adr/0013-relevo-entre-ias.md), punto 10).
2. Se ajustan los tiempos fuera de rango.
3. En una transacción: si el proyecto está en pausa o el turno se borró, no se guarda; si no, se reemplaza el turno con sus modelos.
4. `informe` lee los turnos del filtro, les pone precio y suma. El precio no se guarda: se calcula cada vez con la fila de la fecha del turno.

## Decisiones de diseño

- Medir al ocurrir, con una forma común (2026-12-23, [ADR 0009](../adr/0009-consumo-local.md)).
- Los precios son datos con fecha, no constantes en el código.
- Las sumas se hacen en Rust sobre los turnos leídos, no en SQL: el mismo código da el total, las filas y el CSV.

## Cómo probarlo

`cargo test -p consumo`: guardar y releer, base del paso anterior, precios por fecha y tramo, modelos sin precio, caché negativa, filtro, reloj con IAs a la vez, todas las agrupaciones con cruce de medianoche y de horario (`tests/horas.rs`, que se relanza con su zona), CSV, pausa, borrado y un informe de 20 000 turnos.

## Pendientes y riesgos

- Comprobar con turnos reales qué nombre de modelo informa cada CLI: si difiere de la tabla, saldrá «sin precio».
- La tabla de precios envejece y se actualiza a mano.
- Comprobar el importador con registros reales. Pide su sí, porque contienen conversaciones.
