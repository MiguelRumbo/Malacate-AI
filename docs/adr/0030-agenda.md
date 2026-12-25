# 0030: Trabajo programado que nunca decide por la persona

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] construir la Agenda de la lámina 34; [Claude→MiguelRumbo] las reglas de abajo
- Afecta a: agenda 0.1.0 (nuevo), pipelines 0.2.0, ajustes 0.10.0, avisos 0.8.0, app

## Contexto y problema

Hay trabajo que se repite, como revisar cada mañana qué quedó pendiente. Que empiece solo gasta cuota sin nadie delante, así que lo importante es qué no puede hacer.

## Decisión

1. **A su hora abre un hilo nuevo**, con un agente, un pipeline o la IA que toque. Es un hilo como cualquier otro, con su copia.
2. **No publica ni acepta permisos.** Lo delicado espera en «Te necesita», y un pipeline se queda en su primera parada. Sin freno no se puede elegir, y de fábrica empieza en Plan.
3. **Dice antes cuánto puede gastar:** cuántos trabajos de IA hace un pipeline antes de detenerse, contando las vueltas de una revisión.
4. **No se junta trabajo.** Si la vez anterior sigue trabajando o espera a la persona, esa vez se salta.
5. **Solo empieza con Malacate abierta.** Si se abre hasta una hora después, todavía empieza. Más tarde se salta y se dice por qué; varias veces perdidas dejan una sola nota.
6. **Se anota antes de empezar.** Si la app se corta justo ahí, no empieza dos veces: queda dicho para que la persona lo revise.
7. **Los días y las horas son los de este equipo.** Las 9:00 siguen siendo las 9:00 cuando cambia el horario.

## Opciones consideradas

- **Que el sistema abra Malacate a esa hora:** pide instalar algo distinto en cada sistema y gasta cuota con la app cerrada, sin que nadie lo vea.
- **Recuperar al abrir todo lo perdido:** después de unas vacaciones gastaría la cuota de golpe.
- **Escribir siempre en el mismo hilo:** la conversación crece sin fin y mezcla lo de cada día.
- **Una librería de fechas:** la base de datos ya convierte horas con los cambios de horario.

## Consecuencias

- Cada vez deja un hilo y una copia. Se terminan o borran como los demás.
- Con la computadora dormida tampoco empieza.
- Una vez por día como mucho para cada cosa programada: no hay «cada hora».
- Los ensayos de reglas y las comparaciones no se pueden programar: gastan el doble y piden elegir.
