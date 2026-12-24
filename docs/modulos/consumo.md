# Módulo `consumo`

- Estado: se mide desde el corte 1B. La pantalla, los resúmenes, pausar y borrar llegan en la etapa 2
- Contrato: `crates/contratos/src/consumo.rs` · versión 0.1.0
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
| `anotar` | una `Medicion` (un turno) | nada. El mismo turno otra vez lo reemplaza | `ErrorConsumo` |
| `mediciones` | proyecto | sus turnos, por inicio y luego turno | `ErrorConsumo` |

### La medición

Un turno (con su IA, modelo pedido, esfuerzo y modo) y, dentro, los tokens de cada modelo que respondió, en el orden recibido.

| Dato | Aviso |
|---|---|
| Entrada nueva, caché leída, caché escrita, salida | se suman; el razonamiento va dentro de la salida y no se suma otra vez |
| Ausente | se guarda como NULL y se lee como `None`: vacío no es cero. Una cifra que no cabe en la base queda igual |
| Inicio, fin, primer texto, espera de permiso y espera de cuota | milisegundos, con el reloj de la app |

Si el reloj cambió a media medición, se ajusta en vez de rechazarse: el fin no queda antes del inicio, las esperas no son negativas y ni la espera de permiso ni el primer texto pasan de la duración.

### Planeado (etapa 2)

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `resumen` | alcance (todo, proyecto o hilo), periodo | tokens, tiempo y equivalente por API, sumados y por IA | ninguno propio |
| `agrupar` | alcance, periodo, por qué: IA, modelo, esfuerzo, tarea, hilo, día u hora | filas con las mismas medidas | ninguno propio |
| `exportar` | alcance, periodo | archivo CSV, sin nombres de hilos ni rutas salvo que se pida | `CarpetaInvalida` |
| `pausar` | proyecto, sí o no | nada | ninguno propio |
| `borrar` | alcance | nada | ninguno propio |

Datos planeados por medición: tipo de tarea y origen de cada cifra (informado, calculado, estimado o no disponible).

### Eventos que emite

Ninguno.

### Almacén

SQLite, todo el SQL en `repositorio.rs`: `consumo_turnos` (una fila por turno) y `consumo_tokens` (una por turno y modelo), con columnas numéricas para poder sumar. Números y etiquetas; nunca texto de la conversación ni rutas.

## Dependencias

- Del núcleo: base de datos.
- De otros contratos: tipos de `motores` (`Ia`, `Consumo`) y `permisos` (`Modo`). No escucha eventos: quien mide llama a `anotar`.

## Cómo apagarlo

Planeado (etapa 2): `modules.consumo.enabled = false` y una pausa por proyecto. Apagado, no se guarda nada, la pantalla lo dice y el resto de la app sigue igual.

## Cálculos

Planeados para la etapa 2; hoy solo existe `Medicion::trabajo` (turno − espera de permiso).

- **Tokens totales** = entrada nueva + caché leída + caché escrita + salida.
- **IA trabajando** = turno − espera de permiso. La espera de cuota ocurre antes del inicio y no se resta.
- **Tiempo sumado** es el de cada IA; **tiempo de reloj** cuenta una sola vez lo simultáneo.
- **Equivalente por API** = cada tipo de token por su precio en la fecha del turno.
- **Efecto de la caché** = lo que habría costado leer sin caché, menos lo que costó con ella, incluida su escritura.

Fórmulas completas en la [investigación](../investigacion/telemetria.md#52-fórmulas).

## Flujo principal

1. Termina un turno y su medición llega a `anotar`. Se deduce de la conversación guardada, también al abrir la app ([ADR 0013](../adr/0013-relevo-entre-ias.md), punto 10).
2. Se ajustan los tiempos fuera de rango.
3. En una sola transacción se reemplaza el turno con sus modelos.

Planeado (etapa 2): guardar el precio vigente de la fecha y servir a la pantalla un alcance, un periodo y una agrupación.

## Decisiones de diseño

- Medir al ocurrir, con una forma común (2026-12-23, [ADR 0009](../adr/0009-consumo-local.md)).
- Los precios son datos con fecha, no constantes en el código.
- Las medianas no se suman ni se promedian entre grupos; se calculan de nuevo.

## Cómo probarlo

`cargo test -p consumo`: el mismo turno dos veces, corregido con menos modelos, dato ausente, cifra que no cabe, dos modelos, orden, dos proyectos, reloj hacia atrás, esperas fuera de rango y reabrir la base.

Planeado (etapa 2): RF-58, RF-62, RF-63 y RF-65, con totales acumulados, entrada que ya incluye caché, cambio de precio a medio periodo, modelo sin precio, dos IAs a la vez y un turno que cruza la medianoche.

## Pendientes y riesgos

- Comprobar en la etapa 0 cada campo con turnos reales ([lista](../investigacion/telemetria.md#10-comprobar-en-la-etapa-0-gasta-cuota-pedir-permiso-antes)).
- Importar lo anterior a Malacate es parcial: los registros de las CLIs se borran o están incompletos, y contienen otros proyectos. Solo se leen números.
- Definir de dónde se actualizan los precios.
