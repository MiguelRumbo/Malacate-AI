# Módulo `cuotas`

- Estado: planeado
- Contrato: `crates/contratos/src/cuotas.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/cuotas/` · pantalla: `app/src/modulos/cuotas/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación. Antes era parte de `relevo` ([ADR 0007](../adr/0007-reparto-y-delegacion.md))

## Propósito

Responde una sola pregunta: cuánto queda. No decide quién trabaja; eso es de [`reparto`](reparto.md).

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `cuotas` | nada | lista de `Cuota` | ninguno propio |
| `anotar_limite` | cuenta, grupo de modelos, ventana, reinicio opcional | nada | ninguno propio |

Cada `Cuota` dice:

| Dato | Qué es |
|---|---|
| Cuenta y grupo de modelos | De quién es el límite. Un motor puede separar grupos: Antigravity separa Gemini de Claude y GPT |
| Ventana | La que informe el motor, con su duración. **No hay una lista fija**: puede ser de 5 horas, semanal, por modelo u otra, o no haber ninguna |
| Porcentaje usado | De 0 a 100 |
| Reinicio | Cuándo vuelve, si se sabe |
| Antigüedad | Cuándo se leyó el dato |
| Origen | **Informado**, **estimado** o **no disponible**. «No disponible» nunca se muestra como 0 % |

### Eventos que emite

| Evento | Contiene | Cuándo |
|---|---|---|
| `cuotas.cambio` | cuenta, `Cuota` | cambia un dato de cuota |
| `cuotas.disponible` | cuenta, grupo | vuelve a haber cuota |

### Puertos que necesita

`RepositorioCuotas` (SQLite, en este módulo).

## Dependencias

- Del núcleo: base de datos, eventos, reloj.
- De otros contratos: `motores` (`disponibles`, `cuota`).

## Cómo apagarlo

No se apaga: es parte del corazón de la app.

## De dónde sale el dato

Los detalles están en [capacidades de cada CLI](../investigacion/capacidades-cli.md#1-uso-y-límites). Cómo leer cada una es asunto de su adaptador en `motores`.

| CLI | Fuente | Aviso |
|---|---|---|
| Claude | petición `get_usage`; respaldo: `claude -p "/usage"` | `get_usage` **no está documentada** y puede cambiar. El respaldo es texto para personas |
| Codex | `account/rateLimits/read` | la ventana se reconoce por su duración, no por su posición |
| Antigravity | `agy usage --output-format json` | informa lo que **queda**, no lo usado, y por grupo de modelos |

## Flujo principal

1. Pide a `motores` la cuota de cada cuenta.
2. Guarda cada ventana y grupo con su hora de lectura y su origen.
3. Si llega un límite, lo anota.
4. Avisa cuando un dato cambia o la cuota vuelve.

## Decisiones de diseño

- La cuota se guarda por cuenta, grupo de modelos y ventana, no solo por IA.
- La app no gasta por su cuenta créditos de reinicio de cuota.

## Cómo probarlo

RF-19 y RF-27 con el motor simulado. Casos: sin dato, sin ventana de 5 horas, dos grupos de modelos, reinicio desconocido y dato viejo.

## Pendientes y riesgos

- Falta comprobar cuánto aguanta `get_usage` y cada cuánto se puede consultar sin que el proveedor frene.
