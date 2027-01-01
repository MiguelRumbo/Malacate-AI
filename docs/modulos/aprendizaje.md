# Módulo `aprendizaje`

- Estado: construidos el módulo y la pantalla (corte 2C); falta que `hilos` le entregue los hechos
- Contrato: `crates/contratos/src/aprendizaje.rs` · versión 0.3.0
- Código: `crates/modulos/aprendizaje/` · pantalla: `app/src/modulos/aprendizaje/`
- Decisiones: [ADR 0008](../adr/0008-aprendizaje-continuo.md), [ADR 0018](../adr/0018-aprendizaje-por-hechos.md) y [ADR 0069](../adr/0069-balanceador-con-datos-publicados-y-uso-propio.md)

## Propósito

Cuenta cómo acaba cada turno y ajusta el reparto, diciendo qué cambió y con cuántos casos. No llama a ningún modelo ni guarda texto de las conversaciones.

## Contrato

| Método | Qué hace | Errores |
|---|---|---|
| `observar` | Guarda el hecho (uno por turno) y revisa los ajustes. En pausa no guarda | `Fallo`, `NoExiste` |
| `comparar` | Cuenta con cuál se quedó la persona a ciegas. No cambia ninguna regla ([ADR 0024](../adr/0024-comparar-a-ciegas.md)) | `Fallo` |
| `calificar` | Si el trabajo de un turno quedó bien o mal. La última palabra reemplaza a la anterior; en pausa no guarda | `Fallo` |
| `olvidar_calificacion` | Ya no se sabe cómo quedó | `Fallo` |
| `anotar_prueba`, `borrar_pruebas` | Lo que contestó una IA en la prueba de la persona, y olvidarlo | `Fallo` |
| `rendido` | Por combinación, tipo y nivel: cuántos bien y de cuántos, sin los proyectos en pausa. Lo usa el [balanceador](balanceador.md) | `Fallo` |
| `aprendido` | Preguntas, ajustes activos y apagados, y lo que aún no se puede saber | `NoExiste` |
| `responder` | Sí o no a una pregunta | `NoExiste`, `YaResuelto`, `Fallo` |
| `deshacer` | Quita la regla del ajuste | `NoExiste`, `YaResuelto` |
| `pausar` | Deja de guardar y apaga sus reglas; al reanudar las enciende | `NoExiste` |
| `borrar` | Hechos, ajustes, rechazos y reglas aprendidas del proyecto. La pausa queda | `Fallo` |

Se abre con `ModuloAprendizaje::abrir(base, proyectos, cuotas)`. No publica avisos: al cambiar reglas, `proyectos` publica el suyo, y `hilos` publica `Aprendido { proyecto }` después de `observar`. La pantalla relee con esos dos; con el fin del turno sería demasiado pronto.

## Dependencias

`nucleo` (base de datos) y los contratos `proyectos` y `cuotas`. `reparto` no lo conoce: recibe reglas como siempre.

## Cómo apagarlo

El interruptor por proyecto es `pausar`. No hay un interruptor general (`modules.aprendizaje.enabled` no está construido).

## Qué aprende

El reloj de los umbrales es el `cuando` del hecho, no el del sistema.

| Ajuste | Cuándo | Nivel |
|---|---|---|
| `Documenta` | 14 días de hechos; ninguna regla encendida vale para documentar; la IA menos gastada del proyecto está en 30 % o menos y sin límite, otra en 70 % o más, y ella hizo menos de 1 de cada 10 turnos de los últimos 14 días | solo |
| `Prefiere` | Las 3 últimas veces que la persona eligió a mano fueron iguales. Lo que eligió mientras otra IA seguía sin cuota no cuenta. Se quita solo si en 3 de las 5 últimas puso otra cosa. Es un dato para la pantalla, sin regla | solo |
| `Programa` | 3 turnos sin cuota de una IA en 14 días, otra más libre y ninguna regla de la persona para código. Una pregunta por IA cansada | pregunta |

Un dato de cuota que falta cuenta como «no se sabe»: no se ajusta.

## Flujo

1. `observar` guarda el hecho.
2. Concilia: si la persona quitó, apagó o editó una regla aprendida, el ajuste queda deshecho (la editada es suya y no se toca).
3. Tres fallos seguidos con la regla de un ajuste lo apagan. Lo detenido o sin cuota no cuenta.
4. Evalúa los tres ajustes. Primero guarda el ajuste como «aplicando» y después la regla: un corte se termina al volver, sin duplicar. Si `proyectos` rechaza la regla, el ajuste se retira.

La regla va arriba de la lista, con origen «aprendida». La de `Programa` conserva el modelo y esfuerzo que ya se pedían a cada IA.

## Pantalla (Equipo, Quién hace qué, «Lo que aprendí»)

- Preguntas sin responder (avisan con un punto en «Equipo» y «Aprendizaje»), ajustes con su porqué y «Deshacer», lo que aún no se puede saber, turnos por IA de 14 días (de `consumo`), la pausa y «Borrar lo aprendido» con confirmación.
- Se lee al cambiar de proyecto, al entrar, al terminar o interrumpirse un turno del proyecto y al cambiar sus reglas. Solo vale la última lectura pedida.
- Un `Prefiere` activo, sin pausa y con su IA usable, deja puesta IA, modelo y esfuerzo en el formulario de un hilo nuevo, y siguen en ese hilo. Lo que la persona elija manda; cambiar solo el modo no lo quita.
- No hay «Ver los 3»: el contrato no trae la lista de casos.

## Decisiones de diseño

- [Claude] Lo deshecho o rechazado solo se reaprende con hechos posteriores, por tipo de ajuste (y por IA cansada en `Programa`). Una pareja rechazada no se vuelve a preguntar.
- [Claude] Un ajuste apagado ocupa su sitio: no se aprende otro igual hasta que la persona lo deshaga.
- [Claude] Una sola operación a la vez, con un candado propio que no es el de la base.
- [Claude] `reparto` es dependencia solo de pruebas, para comprobar quién queda elegido.

## Cómo probarlo

`cargo test -p aprendizaje`, sin red ni cuota: RF-48, RF-49, RF-53 y RF-131, cambio de versión, tres fallos, cortes, llamadas a la vez y 60 días inventados. La pantalla, con `npm --prefix app test` (`pruebas/aprendizaje.test.tsx`); en el navegador, `?escena=aprendizaje`.

## Pendientes y riesgos

- Los umbrales están [medidos con personas inventadas](../investigacion/2026-12-24-umbrales-del-aprendizaje.md), no con uso real.
- Con el aprendizaje en pausa, una regla aprendida que la persona apague no se distingue de la apagada por la pausa: al reanudar se enciende.
- Si la persona guarda sus reglas mientras el módulo escribe, gana lo último escrito, pero solo en el reparto: nunca toca IAs, modo ni relevo.
- Una regla aprendida que la persona apaga, enciende o edita pasa a ser suya y el ajuste se da por deshecho.
- Elegir es cambiar de IA, modelo o esfuerzo. Lo que sigue puesto en el hilo y los reintentos no cuentan.
- Cortes de una misma IA con menos de una hora entre uno y otro son uno solo.
- Lee todos los hechos del proyecto en cada turno: con 20 000 toma 6 ms.
- Deshacer un `Prefiere` no recupera el anterior.
- Se leen todos los hechos del proyecto en cada turno.
