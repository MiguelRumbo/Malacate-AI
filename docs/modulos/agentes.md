# Módulo `agentes`

- Estado: construido con IAs simuladas (corte 4C)
- Contrato: `crates/contratos/src/agentes.rs` · versión 0.2.0
- Código: `crates/modulos/agentes/` · pantalla: `app/src/modulos/agentes/`

## Propósito

Oficios con instrucciones propias, que hace la IA que toque.

## Contrato

| Método | Qué hace | Errores |
|---|---|---|
| `todos` | Los del proyecto. La primera vez pone los ocho de fábrica | |
| `uno` | Uno, también apagado | `NoExiste` |
| `crear`, `cambiar` | Guarda la ficha. Nombre único en el proyecto, hasta 40 letras; instrucciones hasta 16,000 | `NombreVacio`, `TextoVacio`, `MuyLargo`, `YaEsta`, `ConSecreto` |
| `encender` | Apagado, ni la persona ni una IA lo pueden pedir | `NoExiste` |
| `quitar` | Sus hilos siguen, sin sus instrucciones | `NoExiste` |

El módulo solo guarda fichas. `hilos` las aplica al abrir un hilo o un ayudante, y `delegacion` se las enseña a las IAs.

Los que trae un proyecto llegan por [`instrucciones`](instrucciones.md), apagados.

## Dependencias

`nucleo` y los tipos de `motores`, `permisos` y `reparto`.

## Cómo apagarlo

Uno por uno en Equipo, «Agentes». Con todos apagados, las IAs no ven ninguno y al abrir un hilo no se ofrecen.

## Decisiones de diseño

En el [ADR 0025](../adr/0025-agentes-con-oficio.md). Las figuras, en [las notas visuales](../../diseno/notas-visuales.md): la forma dice el oficio; el color, la IA; y la cara, cómo va. Las de antes, tejidas, se siguen abriendo con su forma nueva.
