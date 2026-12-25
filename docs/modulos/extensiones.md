# Módulo `extensiones`

- Estado: construido, probado con IAs simuladas
- Contrato: `crates/contratos/src/extensiones.rs` · versión 0.1.0
- Código: `crates/modulos/extensiones/` · pantalla: `app/src/modulos/extensiones/`

## Propósito

Prender y apagar los módulos que la persona suma a Malacate, y ofrecer a las IAs solo lo que ella les prestó ([ADR 0043](../adr/0043-extensiones-y-docker.md)).

## Contrato

| Función | Qué hace |
|---|---|
| `lista()` | Todas, con su interruptor. Vienen apagadas |
| `poner(cual, encendida)` | La guarda. Al apagar, cierra lo que tenía abierto |
| `ofrecidas()` | Las herramientas de lo que está prendido y prestado. Sin nada prestado, ninguna |
| `preparar(herramienta, datos)` | Qué haría y dónde, para preguntarle a `permisos` |
| `usar(…)` | Lo vuelve a preparar. Si ya no es lo que se aprobó, no lo hace |

`Suplemento` es lo que cumple un módulo para que las IAs puedan usarlo. `Encendida` es la función con la que cada módulo se niega si está apagado.

## Agregar una extensión

1. Un nombre en `Extension` y en `TODAS`.
2. Su módulo en `crates/modulos/`, que recibe `Encendida` y contesta `Apagada` si no lo está.
3. Si las IAs la pueden usar, su `Suplemento`. Los nombres de sus herramientas empiezan con `extension_`.
4. Armarla en `app/src-tauri/src/taller.rs`, su pantalla, su icono en `Extensiones.tsx` y sus textos.

## Dependencias

Ninguna de otros módulos. `hilos` la usa a través del contrato.

## Cómo apagarlo

Con todas apagadas no hace nada. La parte «Ya vienen con Malacate» mueve los mismos interruptores de Ajustes.

## Cómo probarlo

`cargo test -p extensiones` y `npm test` en `app/`.
