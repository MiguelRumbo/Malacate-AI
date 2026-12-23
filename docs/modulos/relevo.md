# Módulo `relevo`

- Estado: planeado
- Contrato: `crates/contratos/src/relevo.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/relevo/` · pantalla: `app/src/modulos/relevo/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación

## Propósito

Decide qué IA trabaja y qué hacer cuando se acaba su cuota.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `elegir` | reglas del proyecto, IA preferida, IAs ya intentadas | `Eleccion`: usar una IA, esperar hasta una hora o ninguna | ninguno propio |
| `anotar_limite` | cuenta, ventana, reinicio opcional | nada | ninguno propio |
| `cuotas` | nada | lista de `Cuota` por cuenta | ninguno propio |

### Eventos que emite

| Evento | Contiene | Cuándo |
|---|---|---|
| `relevo.cuota` | cuenta, `Cuota` | cambia un dato de cuota |
| `relevo.disponible` | IA | vuelve a haber cuota |

### Puertos que necesita

`RepositorioCuotas` (SQLite, en este módulo).

## Dependencias

- Del núcleo: base de datos, eventos, reloj.
- De otros contratos: `motores` (`disponibles`, `cuota`).

## Cómo apagarlo

- El módulo no se apaga. El relevo automático sí, por proyecto.
- Sin relevo automático, `hilos` pregunta antes de cambiar de IA.

## Flujo principal

1. Quita las IAs no permitidas, apagadas o ya intentadas.
2. Quita las que no tienen cuota.
3. Elige la preferida si queda; si no, la siguiente en el orden del proyecto.
4. Si no queda ninguna, devuelve la hora del reinicio más cercano.

## Decisiones de diseño

- Una sola función decide, sin efectos: las mismas entradas dan la misma respuesta y se prueba con una tabla de casos.
- La cuota se guarda por cuenta y ventana, no solo por IA.
- Las reglas llegan como dato desde `hilos`; este módulo no consulta `proyectos`.
- Candidato a Estrategia si aparece una segunda forma de elegir. Hoy hay una.

## Cómo probarlo

RF-15, RF-16, RF-18 y RF-19. Casos: ninguna permitida, todas agotadas, reinicio desconocido y cambio de regla a medio turno.

## Pendientes y riesgos

- No toda CLI informa su cuota: la pantalla debe distinguir informado, estimado y desconocido.
