# Módulo `agenda`

- Estado: construido con IAs simuladas
- Contrato: `crates/contratos/src/agenda.rs` · versión 0.1.0
- Código: `crates/modulos/agenda/` · pantalla: `app/src/modulos/agenda/`

## Propósito

Empezar un trabajo a la hora que eligió la persona, sin decidir nada por ella.

## Contrato

| Método | Qué hace | Errores propios |
|---|---|---|
| `todas` | Las de todos los proyectos, con su siguiente hora y las últimas 30 veces | |
| `crear`, `cambiar` | Título, qué hacer, quién, modo, días o fecha, y hora | `TextoVacio`, `MuyLargo`, `ConSecreto`, `SinHora`, `YaPaso`, `SinFreno` |
| `encender` | Apagada no empieza. Encenderla no recupera lo que pasó | `YaPaso` |
| `empezar` | Una vez más ahora, sin mover sus horas | `Apagada`, `YaVa` |
| `quitar` | La olvida. Sus hilos se quedan | `NoExiste` |
| `cerrar` | Ya no empieza nada; espera a lo que se está abriendo | |

`ComoFue` dice cómo resultó cada vez: `Empezo`, o por qué no. Avisa con `Agenda`; la pantalla relee.

## Cómo sabe que ya es hora

Mira cada 15 segundos. De cada cita guarda hasta cuándo ya atendió, no la hora siguiente: así un cambio de horario o de zona no la desacomoda. Lo que empezó y sigue se le pregunta a `hilos` y a `pipelines`.

## Dependencias

`nucleo` y los contratos `hilos` y `pipelines`.

## Cómo apagarlo

En Ajustes, «Hilos», «Empezar solo lo programado». Lo que ya va, sigue.

## Decisiones de diseño

En el [ADR 0030](../adr/0030-agenda.md).
