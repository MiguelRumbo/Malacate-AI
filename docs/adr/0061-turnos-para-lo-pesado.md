# 0061: Compilar y probar van por turnos en toda la app

- Estado: aceptado
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que lo pesado se haga por turnos; [Claude] cómo
- Afecta a: nucleo, hilos 0.28.0, pipelines, ajustes 0.16.0, pantalla del hilo

## Contexto y problema

Varios hilos trabajan a la vez y cada uno compila y prueba en su copia. Tres compilaciones juntas llenan el procesador y la memoria: tardan más que una tras otra, y en un equipo justo las cierra el sistema.

## Opciones consideradas

1. **Pedirle a la IA que se turne.** No sabe qué hacen las demás.
2. **Bajar los hilos a la vez.** También frena a los que solo leen y escriben.
3. **Turnos solo para el comando pesado**, en el filtro que ya mira cada acción antes de que corra (ADR 0045).

## Decisión

La 3.

- `nucleo::Turnos` es uno para toda la app. Lo usan los comandos de las IAs, el que prepara cada copia y los de los pipelines.
- `nucleo::pesado` reconoce los comandos por su programa y su orden (`cargo test`, `npm run build`, `docker build`…). Lo que no reconoce no espera. Tampoco los que no acaban solos, como `--watch` o `npm run dev`.
- **Orden de llegada.** Lo que un hilo haga a la vez cuenta como uno.
- **Tope de 15 minutos.** Después sigue aunque no quepa: es peor una IA parada. Cabe en lo que la CLI espera al filtro.
- **Se suelta** al terminar el comando, al terminar el turno o mientras la persona contesta un permiso.
- **Se ve en la conversación:** a quién espera y, cuando le toca, cuánto esperó. Esperar no gasta mensajes ni cuota.
- **Ajuste «Compilar y probar por turnos»**: uno a la vez de fábrica, hasta 4, o sin turnos.

## Consecuencias

- Un comando que la CLI deja en segundo plano suelta su turno al volver, aunque siga corriendo.
- Antigravity en Linux no tiene filtro: sus comandos no esperan.
- Lo que corre la persona en la terminal no espera ni ocupa turno.
