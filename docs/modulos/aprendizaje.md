# Módulo `aprendizaje`

- Estado: planeado, etapa 2
- Contrato: `crates/contratos/src/aprendizaje.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/aprendizaje/` · pantalla: `app/src/modulos/aprendizaje/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación ([ADR 0008](../adr/0008-aprendizaje-continuo.md))

## Propósito

Observa cómo rinde cada IA y cómo trabaja la persona, y ajusta el reparto explicando por qué.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `aprendido` | proyecto | ajustes activos, sugerencias y lo que aún no se puede saber | ninguno propio |
| `responder` | sugerencia, sí o no | nada | `YaResuelta` |
| `deshacer` | ajuste | nada | `NoExiste` |
| `pausar` | proyecto, sí o no | nada | ninguno propio |
| `borrar` | proyecto | nada | ninguno propio |

Cada ajuste dice qué cambió, qué se observó, con cuántos casos y desde cuándo.

### Eventos que emite

| Evento | Contiene | Cuándo |
|---|---|---|
| `aprendizaje.ajuste` | ajuste y motivo | cambia algo solo, o se deshace |
| `aprendizaje.sugerencia` | sugerencia | necesita respuesta |

### Puertos que necesita

`RepositorioAprendizaje` (SQLite, en este módulo): conteos y ajustes, nunca el texto de las conversaciones.

## Dependencias

- Del núcleo: base de datos, eventos, reloj, configuración.
- De otros contratos: `hilos` (qué pasó), `consumo` (cuánto gastó y tardó), `cuotas` (cuánto queda), `proyectos` (guardar el ajuste como regla).

`reparto` no lo conoce: recibe las reglas del proyecto como siempre.

## Cómo apagarlo

- Flag: `modules.aprendizaje.enabled = false`, y un interruptor por proyecto.
- Apagado: deja de observar y sus ajustes no se aplican. Las reglas de la persona siguen igual.

## Qué observa y qué ajusta

Los umbrales son iniciales y sin medir. La tabla completa está en la [investigación](../investigacion/aprendizaje-continuo.md#qué-observa--qué-puede-ajustar).

| Observa | Ajusta | Casos | Nivel |
|---|---|---|---|
| A una IA encendida le sobra cuota | Le da tareas donde empatan, como documentar | 2 semanas de uso | solo |
| Se elige lo mismo una y otra vez | Lo preselecciona | 3 seguidas | solo |
| Fallan las pruebas | Sube el esfuerzo en el siguiente intento | 1 | solo |
| Un ajuste propio falla | Lo apaga | 3 fallos | solo |
| La cuota se corta en trabajos largos | Empezarlos con otra IA | 3 cortes | pregunta |
| Tareas sencillas salen igual con menos | Baja un nivel de esfuerzo | 20 por nivel | pregunta |
| Una IA falla más en un tipo de tarea | Cambia quién lo hace | aviso con 10, propuesta con 30 | pregunta |
| Se repite la misma indicación | Guardarla en la memoria compartida | 3 | pregunta |

## Flujo principal

1. Al terminar un turno, clasifica la tarea y suma el resultado.
2. Al cambiar la cuota, revisa los ajustes que dependen de ella.
3. Si se alcanza un umbral, aplica o pregunta según su nivel.
4. Avisa y registra el motivo.
5. Vigila sus propios ajustes y apaga los que fallan.

## Decisiones de diseño

- Conteos y reglas, sin llamar a ningún modelo (2026-12-23, [ADR 0008](../adr/0008-aprendizaje-continuo.md)).
- La regla de la persona gana siempre.
- El texto de repos, páginas o IAs no crea ajustes: solo cuentan los hechos que registra la app.
- Un ajuste no cuenta como prueba de sí mismo: que una IA reciba más tareas no significa que sea mejor.
- La versión nueva de un modelo empieza en cero.

## Cómo probarlo

RF-48, RF-49 y RF-53 con eventos simulados. Casos: el ejemplo de Antigravity, la misma IA apagada en el proyecto, regla de la persona que choca, pocos casos, cambio de versión, deshacer y borrar.

## Pendientes y riesgos

- Falta saber cómo repartir la cuota gastada entre tareas simultáneas.
- Claude y Codex tienen memoria propia. La etapa 0 debe comprobar si actúa dentro de las sesiones que abre Malacate.
- Aceptar un cambio no prueba que esté bien; deshacerlo o corregirlo pesa más.
