# 0068: El tipo de trabajo elige la IA, sin un modelo que decida

- Estado: propuesto
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que se elija en automático, y construirlo en una rama aparte; [Claude] cómo
- Afecta a: contratos (`hilos` 0.27.0, `reparto` 0.4.0), reparto, hilos, app

## Contexto y problema

Las reglas de reparto solo valen si el turno dice qué tipo de trabajo es. Lo decían los hilos que abre el chat principal, los ayudantes, los agentes y los pipelines; no lo que escribe la persona. En sus propios hilos, las reglas no elegían a nadie.

## Opciones consideradas

1. **Un modelo pequeño dentro de Malacate** que lea el mensaje y elija la IA. Pesa de 120 a 470 MB, tarda de 40 a 500 ms y habría que medirlo y mantenerlo por idioma. Ninguno publicado clasifica estos tipos de trabajo.
2. **Que la IA principal elija la IA.** No conoce la cuota ni los resultados, gasta, y ya se descartó en el [ADR 0007](0007-reparto-y-delegacion.md).
3. **Que quien escribe diga el tipo y las reglas elijan.** En el chat principal lo dice la IA al proponer los hilos, como hoy. En un hilo que abre la persona, Malacate lo propone por sus palabras y ella lo cambia.

Lo medido está en [elegir la IA sola](../investigacion/2026-12-31-elegir-la-ia-sola.md).

## Decisión

La 3.

- **Al abrir un hilo a mano**, el tipo se propone por palabras, en la ventana, sin red ni modelo. Si no está claro no propone nada. Se ve quién lo haría y por qué antes de abrirlo.
- **El hilo recuerda su tipo.** Un mensaje que no lo dice usa el último del hilo, menos «revisar», que es de una sola vez. No pasa en el chat principal, donde cabe de todo, ni en los ayudantes. `Inicio` guarda el tipo de cada turno.
- **Se corrige bajo el último turno.** Otra IA u otro trabajo, desde el próximo mensaje. «Siempre» deja una regla de la persona para ese tipo, arriba de las demás.
- **Dos fallos seguidos de la misma IA** en el hilo hacen que la siguiente vez siga otra. Es un fallo un turno que acabó en error, uno que la persona deshizo y no rehízo, o uno que una revisión no aprobó. No cuentan los que ella detuvo ni quedarse sin cuota o sin sesión. Una vez que sale bien, la cuenta vuelve a cero.
- **A quién pasa:** a la siguiente de la regla. Si el trabajo era «sencilla», la regla pasa a ser la de implementar, que usa los modelos fuertes, y puede seguir la misma IA con uno de esos.
- **No cambia sola** si la persona eligió la IA, si el proyecto no releva solo o si las demás no tienen cuota. Tampoco vuelve a intentarlo por su cuenta: el cambio se ve al «Continuar» o con el siguiente mensaje, así que no gasta nada que ella no pidiera.

## Consecuencias

- En un hilo propio, los mensajes que siguen llevan también el modelo de la regla. Antes seguía el de fábrica de esa IA.
- La propuesta por palabras se equivoca. Por eso se enseña y se cambia antes de abrir.
- «Otra IA» no asegura «más fuerte»: el orden es el de la regla. Malacate no sabe qué modelo es más fuerte.
- Los turnos de antes no traen tipo: el recuerdo empieza con el siguiente que lo diga.
