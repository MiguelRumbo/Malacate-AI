# Módulo `permisos`

- Estado: planeado
- Contrato: `crates/contratos/src/permisos.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/permisos/` · pantalla: `app/src/modulos/permisos/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación

## Propósito

Decide si una acción procede, se niega o se pregunta. Reúne en una lista todo lo que espera a la persona.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `evaluar` | proyecto, hilo, `Accion` | `Veredicto`: permitir, negar o preguntar | ninguno: ante un fallo, niega |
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
2. Busca una regla de negar, luego una de permitir.
3. Si no hay regla, pregunta.
4. Guarda qué se decidió, quién y cuándo.

## Decisiones de diseño

- Cerrado por defecto: error, tiempo agotado o acción desconocida equivalen a no.
- Negar siempre gana sobre permitir.
- Publicar y borrar se preguntan siempre; no admiten «recordar».
- Una regla recordada vale para ese proyecto y cualquier IA.

## Cómo probarlo

RF-20, RF-21 y RF-35. Pruebas negativas: regla contradictoria, solicitud vencida, comando compuesto y ruta fuera del proyecto.

## Pendientes y riesgos

- Una CLI puede ejecutar acciones sin preguntar según su propia configuración. La etapa 0 debe comprobar qué se puede interceptar en cada una.
