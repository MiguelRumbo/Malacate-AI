# Módulo `cuotas`

- Estado: construido el módulo (tarea B1); falta conectarlo a la app y la pantalla
- Contrato: `crates/contratos/src/cuotas.rs` · versión 0.1.0
- Código: `crates/modulos/cuotas/` · pantalla (pendiente): `app/src/modulos/cuotas/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23 ([ADR 0013](../adr/0013-relevo-entre-ias.md))

## Propósito

Responde una sola pregunta: cuánto queda. No decide quién trabaja; eso es de [`reparto`](reparto.md).

## Contrato

Se abre con `ModuloCuotas::abrir(base, avisos, motores)`. El único error que devuelve es `ErrorCuotas::Base`.

| Método | Qué hace |
|---|---|
| `todas` | Lo guardado, una `CuotaDeIa` por IA conectada. No pregunta a nadie |
| `actualizar` | Pregunta a la IA. No repite antes de un minuto |
| `anotar` | Guarda ventanas sueltas que la IA informó al trabajar; las demás se quedan |
| `anotar_limite` | Guarda hasta cuándo no hay cuota; sin hora futura, pregunta a la IA |
| `quitar_limite` | Borra ese límite |
| `agotada` | Hora (segundos Unix) en que vuelve la cuota, o nada |

`CuotaDeIa` trae la IA, sus ventanas (grupo, minutos, porcentaje usado, reinicio), cuándo se leyó (milisegundos), el límite vigente y por qué falló la última lectura. Un dato que falta se queda vacío, nunca en 0.

Publica `Aviso::Cuota` después de guardar.

## Dependencias

- Del núcleo: base de datos, avisos, reloj.
- De `contratos`: `motores` (`cuota`).

## Cómo apagarlo

No se apaga: es parte del corazón de la app.

## De dónde sale el dato

Cómo leer cada CLI es asunto de su adaptador en `motores`. Detalle en [capacidades de cada CLI](../investigacion/capacidades-cli.md#1-uso-y-límites).

## Decisiones de diseño

Todas [Claude], 2026-12-23.

- Si una lectura falla, se conserva lo anterior con su hora y se guarda el motivo. Solo una lectura completa buena borra el motivo.
- La pausa de un minuto vive en memoria: al abrir la app se puede volver a preguntar.
- No hay dos lecturas a la vez de la misma IA. Quien llega a anotar un límite espera a la que está en marcha; si con ella no se sabe cuándo vuelve, lee otra vez.
- Cuándo una IA está agotada: el reinicio más lejano entre el límite anotado y las ventanas generales al 100 %. Si solo informa grupos (Antigravity), hace falta que **todos** estén agotados, y vuelve con el primero. Una ventana de un modelo suelto (como «opus» en Claude) no la detiene.
- Una hora de reinicio pasada nunca se guarda: repetiría el turno sin pausa.
- La app no gasta por su cuenta créditos de reinicio de cuota.

- **Copilot** (2026-12-29): la ventana es el mes de su plan. Si la persona permitió uso extra con costo, al 100 % Malacate igual la da por agotada y releva: no gasta dinero sin que se lo pidan.
- **OpenCode** no tiene cuota. Lo que lleva en el mes sale de [`consumo`](consumo.md) y el tope lo pone la persona; vive en la pantalla de este equipo, no en este módulo. Avisa y no detiene.

## Cómo probarlo

`cargo test -p cuotas`. Sin red ni CLIs, con un motor doble y una base temporal. Cubre RF-19 y RF-27: sin dato, sin ventana de 5 horas, dos grupos, dato viejo, límite sin hora y reabrir la base.

## Pendientes y riesgos

- No se muestra «estimado»: hoy nada se estima.
- La hora de lectura es una por IA: tras `anotar`, las ventanas que no llegaron parecen tan nuevas como las demás.
- Falta comprobar cuánto aguanta `get_usage` de Claude y cada cuánto se puede consultar sin que el proveedor frene.
- No existe todavía el aviso de «volvió la cuota»; la espera la lleva el hilo.
