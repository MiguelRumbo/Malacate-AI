# 0019: Revisar lo que hizo cada hilo

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] seguir con la etapa 3, con estados en la lista de hilos y un panel derecho con pestañas; [Claude→MiguelRumbo] cómo se guarda y se compara
- Afecta a: git 0.5.0, hilos 0.8.0, app

## Contexto y problema

Para confiar en un hilo hace falta ver qué cambió, desde cuándo, y poder contestarle en el lugar exacto. Git solo compara commits, y las IAs trabajan varios turnos sin hacer ninguno.

## Decisión

1. **Una marca antes de cada turno.** Es un commit suelto bajo `refs/malacate/`, hecho con un índice temporal: no aparece en `git status`, en `git stash` ni en ninguna rama, y no toca el índice de la persona. Se guardan las diez últimas de cada hilo y se sueltan al vaciarlo. En Plan no se marca. Si no se puede en 5 segundos, el turno sigue y solo se pierde ver ese turno.
2. **Tres periodos:** sin guardar, último turno y todo el hilo. «Todo el hilo» compara con el commit del que nació.
3. **La lista trae nombres y números; el contenido se pide por archivo,** hasta 1 MB y 5,000 archivos. Un cambio enorme no congela la ventana.
4. **Las notas de la persona viven en `hilos`, no en Git.** Sobreviven a cerrar la app y salen todas en un solo mensaje. Lo señalado viaja en una cerca que su propio contenido no puede cerrar (L-0005).
5. **`sin_ver` se guarda.** Un hilo que acabó mientras la persona no lo veía lo dice hasta que lo abre, también después de reiniciar.
6. **El mapa compara con lo último que se supo del servidor, sin usar la red.** Para saber si algo choca usa `git merge-tree`, que no toca archivos y pide git 2.38; con uno anterior dice que no se pudo saber.

## Opciones consideradas

- **Copiar los archivos aparte antes de cada turno:** duplica el proyecto en cada mensaje.
- **`git stash create`:** deja fuera los archivos nuevos.
- **Hacer un commit en la rama después de cada turno:** ensucia la historia de la persona.

## Consecuencias

- El repositorio crece un poco: cada marca guarda lo que cambió. Git lo limpia solo cuando se sueltan.
- Una marca no guarda archivos de más de 5 MB que Git no conocía.
- Si dos hilos trabajan en la misma carpeta, los cambios de un turno pueden ser de los dos.
