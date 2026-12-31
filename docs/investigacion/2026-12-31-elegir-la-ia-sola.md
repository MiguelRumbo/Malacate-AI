# Elegir la IA sola: ¿hace falta un modelo pequeño?

Pregunta de [MiguelRumbo]: si conviene meter en Malacate un modelo pequeño que mande cada tarea a una IA, o que lo decida la IA principal con una herramienta. Lo hizo [Claude] el 2026-12-31. Sirvió para el [ADR 0068](../adr/0068-el-tipo-de-trabajo-elige-la-ia.md).

**Respuesta corta:** ninguno de los dos por ahora. La IA principal ya dice el tipo de trabajo y las reglas eligen. Lo que faltaba era decir el tipo en los hilos que abre la persona.

## Medido aquí

En la nube, con 4 núcleos y sin gastar mensajes de ninguna IA.

| Qué | Resultado |
|---|---|
| Mensajes reales de una persona, 40 | 19 piden una sola cosa, 7 piden varias, 14 solo siguen o confirman |
| De esos 40, en cuántos valía una regla de fábrica | 5 |
| Un modelo con la forma de `multilingual-e5-small`, en Rust y sin entrenar: solo vale el tiempo y el peso | 470 MB, o cerca de 117 MB reducido (calculado); 43 ms con un texto de 32 tokens, 112 con 128 y 516 con 512 |
| Una primera lista de palabras, con 138 frases | 54 % bien |

**La lista de palabras que se construyó** (`app/src/modulos/reparto/sugerir.ts`):

| Con qué | Propuso | Bien |
|---|---|---|
| 123 frases con las que se ajustó | 94 | 92 |
| 40 hilos nuevos, con título y objetivo, escritos sin mirar la lista | 31 | 29 |
| 19 mensajes reales de una sola cosa | 10 | 6 |

La primera fila no prueba nada: se ajustó con ella. La segunda la escribió la misma IA que hizo la lista. La tercera es la más honesta, y dice que en un mensaje largo y suelto acierta poco. Por eso solo propone en «Abrir hilo», donde hay título y objetivo, y se ve antes de abrir.

## Leído, sin comprobar

- Los enrutadores publicados (RouteLLM y parecidos) escogen entre un modelo caro y uno barato para ahorrar en preguntas de chat. No separan tipos de trabajo de programación.
- Otros orquestadores piden a la IA que dirige que diga el tipo de tarea, y una tabla escoge el modelo.

## No se pudo medir

Ningún modelo pequeño con estas frases: la red de esta sesión no deja bajarlos. No se sabe cuánto acertaría uno.

## Cuándo volver a verlo

Si al usarlo la persona cambia seguido el tipo propuesto. Con unas 200 correcciones habría datos para comparar la lista contra un modelo, y el lugar donde entraría es una sola función.
