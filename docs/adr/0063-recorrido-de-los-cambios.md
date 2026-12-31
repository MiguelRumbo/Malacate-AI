# 0063: La IA del hilo cuenta sus cambios paso a paso, con fotos de antes y después

- Estado: aceptado
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que exista y se pida con un botón, porque cuesta un mensaje; [Claude] cómo
- Afecta a: hilos 0.30.0, navegador 0.5.0, pantalla de cambios

## Contexto y problema

«Cambios» enseña archivos y líneas. Quien no lee código no sabe qué hizo el hilo, por qué ni cómo comprobarlo.

## Opciones consideradas

1. **Contarlo siempre al terminar.** Gasta un mensaje por hilo aunque nadie lo lea.
2. **Que lo cuente otra IA.** Tiene que averiguar el porqué, que la del hilo ya sabe.
3. **Un botón que se lo pide a la IA del hilo**, con una forma fija.

## Decisión

La 3.

- **Botón «Contar el recorrido»** en «Cambios». Va a la misma IA, en Plan: solo lee. Malacate le da los archivos que cambiaron y los nombres de las fotos.
- **La respuesta tiene forma** (`Formato::Recorrido`): resumen, pasos con su porqué, archivos y foto, cómo probarlo y con qué tener cuidado. La CLI que no admite formatos la escribe como JSON en su texto y se lee igual. Si no se entiende, se muestra tal cual.
- **Las fotos las toma la IA mientras trabaja**, con `navegador_capturar`, de la página que ya tiene abierta: una antes de cambiar y otra al terminar, con el mismo nombre. No se le devuelve la imagen: no gasta y es para la persona.
- Las fotos se guardan con las demás imágenes del equipo y no salen de él.
- De una página donde Malacate escribió una contraseña no se toma foto.
- Si la IA trabajó después, el recorrido lo dice.

## Consecuencias

- Sin página no hay fotos: un programa de escritorio o de terminal se cuenta solo con palabras.
- En Linux la foto es solo la página. En Windows es la ventana entera, con su título: pedírsela a la página exige código sin las garantías de Rust.
- Lo que dice el recorrido lo escribió la IA. No sustituye probarlo.
