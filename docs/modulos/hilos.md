# Módulo `hilos`

- Estado: planeado
- Contrato: `crates/contratos/src/hilos.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/hilos/` · pantalla: `app/src/modulos/hilos/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación

## Propósito

Es el corazón: guarda la conversación y dirige cada turno. El chat principal es un hilo sin padre; los demás cuelgan de él.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `abrir` | proyecto, padre opcional, objetivo, IA preferida | `Hilo` | `TopeAlcanzado`, `IaNoPermitida` |
| `enviar` | hilo, mensaje | `Turno` en cola | `HiloTerminado` |
| `detener` | hilo | nada | `SinTurno` |
| `continuar` | hilo | `Turno` | `NadaQueContinuar` |
| `cambiar_motor` | hilo, IA | `Nudo` | `IaNoPermitida` |
| `historia` | hilo, desde qué evento | página de `Evento` | `NoExiste` |
| `terminar` | hilo | `Resumen` | `TurnoEnCurso` |

### Eventos que emite

| Evento | Contiene | Cuándo |
|---|---|---|
| `hilo.estado` | hilo, estado anterior y nuevo | cambia de estado |
| `hilo.evento` | hilo, `Evento` | se agrega algo a la conversación |
| `hilo.nudo` | hilo, IA que sale, IA que entra, motivo | ocurre un relevo |
| `hilo.terminado` | hilo, `Resumen` | entrega su resultado |

### Puertos que necesita

`RepositorioHilos` (SQLite, en este módulo).

## Dependencias

- Del núcleo: base de datos, eventos, reloj, errores.
- De otros contratos: `proyectos`, `motores`, `relevo`, `contexto`, `permisos`, `git`.

## Cómo apagarlo

No se apaga: es parte del corazón de la app.

## Flujo principal

1. Guarda el mensaje y lo pone en cola antes de hacer cualquier otra cosa.
2. Pide a `relevo` qué IA sigue.
3. Pide a `contexto` el paquete e inicia el turno en `motores`.
4. Guarda cada evento conforme llega; consulta a `permisos` cuando la IA pide una acción.
5. Si hay límite, registra un nudo y vuelve al paso 2.
6. Al terminar, toma el siguiente mensaje en cola.

## Decisiones de diseño

- Registro de eventos: solo se agrega, no se edita. Permite que cualquier IA reconstruya lo ocurrido. Ver ADR 0004.
- Máquina de estados para hilo y turno: seis estados con reglas de paso, ver [arquitectura](../arquitectura.md#estados-de-un-hilo).
- Las reglas del proyecto se vuelven a leer en cada relevo, no se copian al inicio del turno.
- El historial se lee por páginas; nunca completo en cada turno.

## Cómo probarlo

RF-12 a RF-14, RF-24, RF-30, RF-32 y RF-34 con el motor simulado. Incluye cerrar el proceso a mitad de un turno.

## Pendientes y riesgos

- Es el módulo que más puede crecer. Si pasa de unos 15 archivos, separar el reparto de hilos.
- Definir cómo propone hilos el chat principal con cada IA.
