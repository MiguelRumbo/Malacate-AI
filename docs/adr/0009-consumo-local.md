# 0009: Medir consumo y tiempo en este equipo

- Estado: aceptado por MiguelRumbo el 2026-12-23
- Fecha: 2026-12-23
- Decisores: [MiguelRumbo] ver tokens, caché, equivalente por API, tiempos, modelos, esfuerzos y horarios, sumados y por IA; [Claude→MiguelRumbo] cómo medirlo sin engañar
- Afecta a: consumo (nuevo), motores, hilos, aprendizaje

## Contexto y problema

Cada CLI cuenta distinto. En Codex la «entrada» incluye la caché; en Claude y Antigravity no. Algunas cifras son acumuladas y otras por turno. Sumarlas tal cual daría totales falsos. Ver [telemetría](../investigacion/telemetria.md).

## Opciones consideradas

1. Leer los registros de cada CLI cuando se abre la pantalla.
2. Medir cada turno al ocurrir, con una forma común, y guardarlo.
3. Usar una herramienta externa de conteo.

## Decisión

La 2, en un módulo nuevo y apagable: `consumo`.

- `motores` traduce lo que informa cada CLI a una **medición** común: entrada nueva, caché leída, caché escrita y salida, sin contar nada dos veces.
- `hilos` agrega el tiempo con el reloj de la app: trabajo, espera de permiso y espera de cuota.
- `consumo` guarda las mediciones y calcula las vistas: global, proyecto e hilo.
- Se empieza a medir en la etapa 1, aunque la pantalla llegue en la 2: lo que no se mide no se recupera completo después.

Reglas para no engañar:

1. **Vacío no es cero.** Un dato que la IA no informa dice «No disponible».
2. Cada cifra es informada, calculada o estimada, y se nota.
3. El dinero se llama **«equivalente por API»** y siempre aclara que no es lo que se pagó. No se presenta como ahorro.
4. El precio se guarda con su fecha; un cambio no altera el pasado. Sin precio oficial, el costo queda incompleto y se dice.
5. El tiempo sumado de las IAs y el de reloj se muestran juntos, porque pueden trabajar a la vez.
6. No se ordena a las IAs como mejor o peor por consumo: hacen tareas distintas.

## Consecuencias

### Positivas

- Una sola cifra correcta para toda la app; `aprendizaje` la usa en vez de medir aparte.
- Medir no gasta cuota ni envía nada.

### Negativas

- La lista de precios hay que mantenerla. Se incluye con la app y se corrige a mano hasta que haya una fuente mejor.
- El desglose completo del contexto solo lo da Claude; de Codex y Antigravity se verá el total.
- Los horarios son datos personales: se pueden pausar y borrar.
- Varias cifras faltan por comprobar con turnos reales en la etapa 0.

## Enlaces

- [Módulo consumo](../modulos/consumo.md)
- [Telemetría: qué se puede medir](../investigacion/telemetria.md)
