# 0051: El chat principal lee los cambios de un hilo con una herramienta

- Estado: aceptado
- Fecha: 2026-12-29
- Decisores: [MiguelRumbo] que exista; [Claude] cómo se arma
- Afecta a: delegacion 0.8.0, hilos, permisos, motores. Amplía el [ADR 0049](0049-el-chat-principal-abre-y-dirige-hilos.md)

## Contexto y problema

Para revisar lo que entrega un hilo, el chat principal abría su rama con comandos de Git. En la prueba con IAs reales, el revisor automático propio de Claude le negó dos de tres ramas y dejó pasar un error. Malacate, además, pregunta por cada `git show rama:archivo`, porque no sabe qué archivo toca.

## Opciones consideradas

1. Permitir esos comandos sin preguntar. No arregla el revisor de Claude y abre un camino para leer cualquier archivo guardado en Git.
2. Una herramienta de Malacate que entregue los cambios ya revisados.

## Decisión

La 2: `ver_cambios(hilo, archivo?)`, solo del chat principal. No cambia nada, así que no pregunta.

- **Compara con el punto en que nació el hilo** y marca lo que falta guardar en Git: es la misma comparación que ve la persona en «Cambios».
- **Un archivo con nombre de credencial se nombra, pero no se enseña.** Lo demás pasa por `tapar`.
- **Hasta 40 000 caracteres por respuesta.** Lo que no cabe se nombra y se pide con `archivo`. Un archivo que solo no cabe sale cortado, y se dice.
- **Un archivo nuevo va tal cual, sin marcas,** y en los demás la marca va separada del texto (`+| `). Con el formato de `diff`, un modelo tomó los «+» escritos en el archivo por marcas.
- **`archivo` tiene que ser uno de los que cambió ese hilo.** No sirve para leer el resto de la copia.
- **También con visto bueno:** mirar no es dirigir, igual que `ver_hilos`.

## Consecuencias

- Las cinco IAs revisan igual y la persona recibe menos preguntas.
- Revisar un cambio grande ocupa más contexto del chat principal.
- Un secreto sin forma conocida, en un archivo de nombre normal, puede pasar ([ADR 0013](0013-relevo-entre-ias.md)). La IA del hilo ya lo tenía a la vista.
