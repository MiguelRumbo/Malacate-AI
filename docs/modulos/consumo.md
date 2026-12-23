# Módulo `consumo`

- Estado: planeado. Etapa 1 para medir y etapa 2 para la pantalla
- Contrato: `crates/contratos/src/consumo.rs` · versión 0.1.0 (borrador)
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
| `resumen` | alcance (todo, proyecto o hilo), periodo | tokens, tiempo y equivalente por API, sumados y por IA | ninguno propio |
| `agrupar` | alcance, periodo, por qué: IA, modelo, esfuerzo, tarea, hilo, día u hora | filas con las mismas medidas | ninguno propio |
| `exportar` | alcance, periodo | archivo CSV, sin nombres de hilos ni rutas salvo que se pida | `CarpetaInvalida` |
| `pausar` | proyecto, sí o no | nada | ninguno propio |
| `borrar` | alcance | nada | ninguno propio |

### La medición

Una fila por turno, IA y modelo.

| Dato | Aviso |
|---|---|
| Entrada nueva, caché leída, caché escrita, salida | se suman; el razonamiento va dentro de la salida y no se suma otra vez |
| Proyecto, hilo, tipo de tarea, modelo, esfuerzo y modo | modelo pedido y el que respondió: pueden ser distintos |
| Inicio, fin, primer texto, espera de permiso y espera de cuota | con el reloj de la app |
| Origen | informado, calculado, estimado o no disponible |
| Id de respuesta | evita contar dos veces |

### Eventos que emite

Ninguno.

### Puertos que necesita

`RepositorioConsumo` (SQLite, en este módulo): números y etiquetas, nunca texto de la conversación.

## Dependencias

- Del núcleo: base de datos, eventos, reloj, configuración.
- De otros contratos: `hilos` (evento `hilo.turno_medido`).

## Cómo apagarlo

- Flag: `modules.consumo.enabled = false`, y una pausa por proyecto.
- Apagado: no se guarda nada y la pantalla lo dice. El resto de la app sigue igual.

## Cálculos

- **Tokens totales** = entrada nueva + caché leída + caché escrita + salida.
- **IA trabajando** = turno − espera de permiso − espera de cuota.
- **Tiempo sumado** es el de cada IA; **tiempo de reloj** cuenta una sola vez lo simultáneo.
- **Equivalente por API** = cada tipo de token por su precio en la fecha del turno.
- **Efecto de la caché** = lo que habría costado leer sin caché, menos lo que costó con ella, incluida su escritura.

Fórmulas completas en la [investigación](../investigacion/telemetria.md#52-fórmulas).

## Flujo principal

1. Termina un turno y llega su medición.
2. Si su id ya existe, se ignora.
3. Se guarda con el precio vigente en esa fecha, si lo hay.
4. La pantalla pide un alcance, un periodo y una agrupación.

## Decisiones de diseño

- Medir al ocurrir, con una forma común (2026-12-23, [ADR 0009](../adr/0009-consumo-local.md)).
- Los precios son datos con fecha, no constantes en el código.
- Las medianas no se suman ni se promedian entre grupos; se calculan de nuevo.

## Cómo probarlo

RF-57 a RF-59, RF-62, RF-63 y RF-65 con mediciones simuladas. Casos: el mismo turno dos veces, totales acumulados, entrada que ya incluye caché, dato ausente, cambio de precio a medio periodo, modelo sin precio, dos IAs a la vez y un turno que cruza la medianoche.

## Pendientes y riesgos

- Comprobar en la etapa 0 cada campo con turnos reales ([lista](../investigacion/telemetria.md#10-comprobar-en-la-etapa-0-gasta-cuota-pedir-permiso-antes)).
- Importar lo anterior a Malacate es parcial: los registros de las CLIs se borran o están incompletos, y contienen otros proyectos. Solo se leen números.
- Definir de dónde se actualizan los precios.
