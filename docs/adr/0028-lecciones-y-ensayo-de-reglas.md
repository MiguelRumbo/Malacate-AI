# 0028: Lecciones con prueba y ensayo de reglas

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] guardar por qué ganó una IA solo si lo aprueba, y ensayar una regla antes de dejarla fija, sabiendo que cuesta dos trabajos; [Claude→MiguelRumbo] cómo se construyen
- Afecta a: contexto 0.4.0, comparaciones 0.2.0, hilos 0.13.0, app

## Contexto y problema

La memoria guarda reglas que nadie comprobó, y una comparación a ciegas enseña algo que se pierde al cerrarla. Son las dos ideas útiles de [Harness²](../investigacion/2026-12-24-harness2-y-aprendizaje.md), sin su costo ni sus riesgos.

## Decisión

1. **Una lección es una decisión de la memoria con su prueba:** cuándo aplica, qué hacer y qué se vio. Se ve, se corrige y se borra donde las demás. No hay otra lista.
2. **Se ofrece al elegir y solo se guarda si la persona lo pide.** Sin «qué se vio» se rechaza.
3. **La IA recibe la regla, no la prueba.** La prueba es para la persona, con un enlace a su comparación.
4. **Un ensayo es una comparación de la misma IA consigo misma.** Una de las dos recibe la regla como una decisión más, sin decirle que es un ensayo; la otra no. Cuál, se sortea, y se dice al elegir.
5. **La regla no llega a nadie más** hasta que la persona la deja fija. Al resolver el ensayo, el hilo que la llevaba deja de recibirla.
6. **Una regla que propuso una IA se puede ensayar antes de contestar.** Dejarla fija la acepta y descartarla la rechaza.
7. **Un ensayo orienta, no demuestra,** y la pantalla lo dice. No cambia el reparto ni cuenta en el aprendizaje.

## Opciones consideradas

- **Módulo aparte:** repetiría todo lo que ya esconde una comparación.
- **Que una IA escriba la lección:** gastaría otro mensaje y opinaría sobre su propio trabajo.
- **Repetir el ensayo hasta que haya certeza:** cada vuelta cuesta dos trabajos. La persona puede pedir otro.

## Consecuencias

- Si la IA menciona la regla en su resumen, delata cuál la llevaba.
- La que perdió se compara contra la memoria de hoy: si después cambia mucho, el ensayo vale menos.
- Se ensaya una regla nueva o propuesta. Probar qué pasa al quitar una que ya está queda para cuando haga falta.
