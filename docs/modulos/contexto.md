# Módulo `contexto`

- Estado: planeado
- Contrato: `crates/contratos/src/contexto.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/contexto/` · pantalla: `app/src/modulos/contexto/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación

## Propósito

Arma lo que una IA necesita saber para empezar o continuar, y guarda la memoria compartida del proyecto.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `armar` | objetivo, historia reciente, estado de Git, tope de tamaño | `Paquete` | `ObjetivoVacio` |
| `decisiones` | proyecto | lista de `Decision` | ninguno propio |
| `guardar_decision` | proyecto, texto, origen | `Decision` | `TextoVacio` |
| `quitar_decision` | id | nada | `NoExiste` |
| `paquete` | id de nudo | el `Paquete` exacto que se envió | `NoExiste` |

### Eventos que emite

| Evento | Contiene | Cuándo |
|---|---|---|
| `contexto.decision` | proyecto, `Decision` | se agrega, cambia o quita |

### Puertos que necesita

`RepositorioContexto` (SQLite, en este módulo).

## Dependencias

- Del núcleo: base de datos, eventos.
- De otros contratos: ninguno. La historia y el estado de Git llegan como datos desde `hilos`.

## Cómo apagarlo

No se apaga: es parte del corazón de la app.

## Flujo principal

1. Pone primero el objetivo y las decisiones.
2. Agrega el estado de Git y los archivos tocados.
3. Agrega los turnos recientes completos hasta el tope.
4. Marca qué quedó fuera y cómo consultarlo.
5. Guarda el paquete para poder mostrarlo desde el nudo.

## Decisiones de diseño

- El paquete no lo resume una IA: si se acabó la cuota, no habría quién lo hiciera, y un resumen puede inventar.
- Todo texto que viene de archivos, acciones u otras IAs va delimitado como dato para que no se haga pasar por instrucciones.
- No se escribe nada dentro del proyecto de la persona sin que lo pida.

## Cómo probarlo

RF-17, RF-22 y RF-33. Incluye un texto malicioso que intenta crear una sección falsa y una historia mayor que el tope.

## Pendientes y riesgos

- Detectar y tapar secretos antes de pasar contexto a otra empresa.
- El tope de tamaño se ajusta en la etapa 0 con uso real.
