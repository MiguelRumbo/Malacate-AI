# Módulo `comparaciones`

- Estado: construido con IAs simuladas (corte 5B)
- Contrato: `crates/contratos/src/comparaciones.rs` · versión 0.2.0
- Código: `crates/modulos/comparaciones/` · pantalla: `app/src/modulos/comparaciones/`

## Propósito

Pedir lo mismo a dos IAs, o a una con y sin una regla, y elegir sin saber cuál es cuál.

## Contrato

| Método | Qué hace | Errores |
|---|---|---|
| `comparar` | Sortea las letras y abre dos hilos ciegos con el mismo objetivo | `Apagado`, `Iguales`, `ReglaInvalida`, `Hilo` |
| `abiertas` | Las que faltan por elegir de un proyecto | |
| `una` | Una, también ya elegida: entonces dice quién era quién | `NoExiste` |
| `detalle` | Las líneas de un archivo, por su lugar en la lista | `EnMarcha`, `NoExiste` |
| `detener`, `seguir` | Las dos; o solo lo que no terminó, con su misma IA | `YaElegida`, `Hilo` |
| `elegir` | Una, ninguna o las dos. Lo que no se queda va a la papelera | `EnMarcha`, `YaElegida`, `Hilo` |

Avisa con `Comparacion { proyecto }`. La pantalla relee.

## Dependencias

`nucleo` y los contratos `hilos`, `permisos`, `proyectos` y `aprendizaje`.

## Cómo apagarlo

En Ajustes, Herramientas. Apagado no se pueden abrir nuevas; las que quedaron sin elegir se siguen viendo.

## Si algo se corta

La comparación se guarda antes de abrir los hilos. Al abrir la app, un hilo ciego que ninguna comparación pendiente reclama se descubre: nunca queda uno que no se vea. Repetir una elección a medias da lo mismo.

## Decisiones de diseño

En el [ADR 0024](../adr/0024-comparar-a-ciegas.md); el ensayo de reglas y las lecciones, en el [0028](../adr/0028-lecciones-y-ensayo-de-reglas.md).
