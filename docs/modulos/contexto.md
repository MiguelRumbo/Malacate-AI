# Módulo `contexto`

- Estado: planeado
- Contrato: `crates/contratos/src/contexto.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/contexto/` · pantalla: `app/src/modulos/contexto/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación

## Propósito

Arma lo que una IA necesita saber para empezar o continuar. Guarda las instrucciones, los archivos adjuntos y la memoria compartida del proyecto, iguales para todas las IAs.

- **Fijado:** viaja siempre con cada hilo y ocupa espacio.
- **Disponible:** la IA sabe que existe y lo abre si lo necesita.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `armar` | objetivo, historia reciente, estado de Git, tope de tamaño | `Paquete` | `ObjetivoVacio` |
| `decisiones` | proyecto | lista de `Decision` | ninguno propio |
| `guardar_decision` | proyecto, texto, origen | `Decision` | `TextoVacio` |
| `quitar_decision` | id | nada | `NoExiste` |
| `elementos` | proyecto | instrucciones, archivos, carpetas, enlaces y resultados, con su origen y tamaño estimado | ninguno propio |
| `adjuntar` | proyecto, archivo, carpeta o enlace | `Elemento` | `NoSePuedeLeer`, `DemasiadoGrande` |
| `ajustar` | elemento, fijado o disponible, IAs que lo reciben | `Elemento` | `NoExiste`, `IaNoPermitida` |
| `quitar` | elemento | nada; el archivo original no se borra | `NoExiste` |
| `desglose` | uso informado por el motor, paquete enviado | qué ocupa la ventana, con origen de cada parte | ninguno propio |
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

1. Pone primero el objetivo, las instrucciones, las decisiones y lo fijado que esa IA puede recibir. De lo disponible solo va la lista.
2. Agrega el estado de Git y los archivos tocados.
3. Agrega los turnos recientes completos hasta el tope.
4. Marca qué quedó fuera y cómo consultarlo.
5. Guarda el paquete para poder mostrarlo desde el nudo.

## Decisiones de diseño

- El paquete no lo resume una IA: si se acabó la cuota, no habría quién lo hiciera, y un resumen puede inventar.
- Todo texto que viene de archivos, acciones u otras IAs va delimitado como dato para que no se haga pasar por instrucciones.
- No se escribe nada dentro del proyecto de la persona sin que lo pida.

- Adjuntar guarda una referencia, no una copia, salvo que la persona lo pida.
- Claude informa el desglose de su ventana. De Codex y Antigravity se conoce el total; las partes son estimadas y se marca.
- Un secreto detectado al adjuntar se avisa antes de guardar.

## Cómo probarlo

RF-17, RF-22, RF-33 y RF-54 a RF-56. Incluye un texto malicioso que intenta crear una sección falsa y una historia mayor que el tope.

## Pendientes y riesgos

- Detectar y tapar secretos antes de pasar contexto a otra empresa.
- El tope de tamaño se ajusta en la etapa 0 con uso real.
