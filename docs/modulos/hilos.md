# Módulo `hilos`

- Estado: corte 1A construido, con pantalla
- Contrato: `crates/contratos/src/hilos.rs` · versión 0.1.0
- Código: `crates/modulos/hilos/` · pantalla: `app/src/modulos/hilos/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; aprobado con el plan de la etapa 1

## Propósito

Es el corazón: guarda la conversación y dirige cada turno. En el corte 1A solo hay chat principal, uno por proyecto; los hilos paralelos y los **ayudantes** llegan después.

## Contrato

Se construye con `ModuloHilos::abrir(base, avisos, proyectos, permisos, motores)` e implementa `contratos::hilos::Hilos`.

| Método | Qué hace | Errores propios |
|---|---|---|
| `principal(proyecto)` | El chat del proyecto; lo crea si falta | `NoExiste` |
| `enviar(hilo, envio)` | Guarda el mensaje y vuelve; el turno corre aparte | `TextoVacio`, `IaNoPermitida`, `ModoNoDisponible` |
| `cola(hilo)` | Mensajes que la IA todavía no recibe, en orden | `NoExiste` |
| `retirar(mensaje)` | Quita uno de la cola | `YaEnviado`, `NoExiste` |
| `detener(hilo)` | Vuelve cuando el turno terminó de cerrar | `SinTurno` |
| `continuar(hilo)` | Retoma un hilo interrumpido | `NadaQueContinuar` |
| `historia(hilo, antes_de, cuantos)` | Los últimos eventos (tope 500), del más viejo al más nuevo | `NoExiste` |
| `cerrar()` | Detiene todo y espera a que no quede ningún proceso | |

Todos pueden dar `Base`.

Avisos que publica, siempre después de guardar: `HiloEvento`, `HiloEstado` y `HiloCola`. Los de permisos los publica `permisos`.

Previsto para cortes posteriores, todavía fuera del contrato: abrir y archivar hilos hijos, cambiar de motor con nudo, terminar con resumen e identificar un turno.

## Dependencias

- Del núcleo: base de datos, avisos, reloj.
- De otros contratos: `proyectos`, `motores`, `permisos`.

## Cómo apagarlo

No se apaga: es parte del corazón de la app.

## Flujo principal

1. `enviar` valida, guarda el mensaje en la cola y arranca un hilo del sistema si el hilo de conversación no tiene uno.
2. Al abrir cada turno se leen de nuevo las reglas del proyecto; la IA es la primera de la lista.
3. En una sola transacción: el mensaje pasa a enviado, se crea el turno, se agregan `Mensaje` e `Inicio` y el hilo pasa a `Trabajando`. Solo después se llama a la IA.
4. La respuesta se guarda cada 500 ms y al cambiar de evento. Cada evento se guarda conforme llega.
5. Si la IA pide permiso, decide `permisos`: permitir, negar o preguntar. Al preguntar el hilo queda en `EsperaPermiso`; puede haber varias a la vez. La decisión se guarda antes de contestar a la IA, y todo error cuenta como no.
6. Al terminar bien sale el siguiente mensaje de la cola. Con límite, error o `detener` queda `Interrumpido` y la cola no avanza sola: la reactivan `enviar` (al final de la cola) o `continuar`.
7. Si la IA no recibió el mensaje interrumpido, `enviar` lo saca antes que la cola. Si la persona lo detuvo, no: escribir otra cosa no revive lo que canceló.

`continuar` retoma la sesión guardada de la IA con «Continúa donde quedaste. Revisa primero qué quedó hecho.» y el modelo, esfuerzo y modo del último envío; si la IA nunca recibió ese mensaje (lo dice `EventoMotor::Sesion`), manda otra vez el original para no perderlo. Si el último turno sí había acabado, solo saca la cola.

Si la app se cerró a medias, al abrir todo turno en marcha queda `Interrumpido(AppCerrada)`, sus permisos vencen y no se reenvía nada. La cola se conserva; un hilo quieto con cola también queda `Interrumpido`, para poder continuarlo.

Si dos turnos seguidos fallan sin que la IA reciba el mensaje, se olvida su sesión guardada y el error lo dice: el siguiente empieza sin memoria, pero el hilo tiene salida.

## Decisiones de diseño

- Registro de eventos: solo se agrega, no se edita. Evento y cambio de estado van en la misma transacción. Ver ADR 0004.
- Un hilo del sistema por conversación con trabajo, sin ejecutor asíncrono. El cierre de cada turno se guarda con el candado de turnos activos puesto, para que un `enviar` simultáneo no quede olvidado en la cola.
- Si la base falla, se suelta la sesión (eso cierra la CLI). Si tampoco se puede guardar el cierre, el hilo se repara en el siguiente `enviar`, `detener` o `continuar`, o al abrir la app.
- Las reglas del proyecto no se copian: se leen al abrir cada turno.
- El historial se lee por páginas.
- Cada tramo de texto y cada salida se recortan a 64 KB, con una nota. Las solicitudes de permiso nunca.
- Antes de cada turno se comprueba que la carpeta siga siendo la registrada y no un enlace.
- `EventoMotor::Cuota` se ignora hasta el 1B.

Archivos: `lib.rs` (servicio), `turno.rs` (el ciclo), `repositorio.rs` (todo el SQL). Tablas: `hilos`, `mensajes`, `turnos`, `sesiones`, `eventos`.

## Cómo probarlo

`cargo test -p hilos`: RF-11 a RF-14, RF-20, RF-24, RF-25, el límite, dos permisos a la vez, fallos de la base, pánico y cierre, con dobles de `Motor`, `Proyectos` y `Permisos` en `tests/comun/`. Sin red ni cuota.

## Pendientes y riesgos

- Una acción que `permisos` permite sin preguntar no deja un evento de decisión propio.
- Detener puede tardar unos 13 segundos si la IA no responde; la pantalla no lo explica.
- Definir cómo propone hilos el chat principal con cada IA.
