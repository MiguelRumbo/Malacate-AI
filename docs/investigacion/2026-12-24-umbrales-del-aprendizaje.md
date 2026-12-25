# Los umbrales del aprendizaje, medidos con personas inventadas

- Fecha: 2026-12-24
- Repetir: `cargo test -p aprendizaje rf_48_lo_que_deja_puesto -- --nocapture`
- **Límite:** son personas inventadas. Dice cómo se comporta la regla, no cómo eres tú. Falta el uso real.

## Dejar puesto lo que la persona elige

Tres elecciones iguales y Malacate deja puesta esa IA. ¿Cuántas veces acierta y cuántas estorba, de cada 100 hilos nuevos? 200 personas de cada tipo, con 60 elecciones cada una.

| Persona | Antes: acierta / estorba | Ahora: acierta / estorba |
|---|---|---|
| Elige casi siempre lo mismo (90 %) | 84 / 10 | 83 / 9 |
| Lo elige tres de cada cuatro veces | 67 / 24 | 58 / 19 |
| Cambia de favorita a la mitad | 84 / 10 | 84 / 9 |
| No tiene favorita | 26 / 52 | 9 / 18 |

La columna «antes» sale del mismo cálculo hecho aparte. El problema era el último renglón: una racha por casualidad quedaba puesta para siempre. Ahora se quita cuando en tres de las cinco últimas elecciones la persona puso otra cosa.

**Otro error que salió al medir:** quien usa Claude y pasa a Codex solo cuando a Claude se le acaba la cuota terminaba con Codex puesto. Lo que se elige mientras otra IA sigue sin cuota ya no cuenta como gusto.

## Apagar una regla que falla

Tres fallos seguidos la apagan. En 100 turnos, por pura casualidad:

| De cada 100 turnos falla | Se apaga por casualidad |
|---|---|
| 3 | 0.3 % de las veces |
| 5 | 1 % |
| 10 | 8 % |
| 20 | 48 % |

Se queda en tres. Con una CLI sana casi nunca se apaga sin razón, y una que falla la mitad de las veces se apaga pronto.

## Decir quién programa mejor

La app cuenta hasta 30 tareas por IA y todavía no concluye nada. Con 30 de cada lado, una IA que termina bien el 90 % se distingue de una de 60 % ocho de cada diez veces; de una de 70 %, la mitad de las veces; de una de 80 %, casi nunca. Para ver una diferencia de 20 puntos hacen falta unas 60.

**Si algún día la app concluye algo,** con 30 solo puede decir «mucho mejor» o «no se sabe».
