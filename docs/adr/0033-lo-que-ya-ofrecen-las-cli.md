# 0033: Aprovechar lo que ya ofrecen las CLI

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] seis mejoras y su orden; [Claude→MiguelRumbo] cómo
- Afecta a: motores 0.6.0, permisos 0.8.0, hilos 0.16.0, git 0.7.0, pipelines, app

## Contexto y problema

Las tres CLI saben hacer cosas que Malacate ignoraba: preguntar con opciones, contar su respuesta mientras la escriben, ver imágenes, responder con una forma fija, bifurcar una conversación y revisar cambios. Cada una las ofrece a su manera, o no las ofrece.

## Decisión

Todo entra por el contrato común. Lo que una CLI no tiene se dice o no se ofrece; no se finge.

1. **Preguntas con botones (RF-77).** Una pregunta es una solicitud más de `permisos`, así que aparece en «Te necesita» y vence igual que las otras. Se pregunta en todos los modos, también en Sin freno: no pide permiso, pide información. «Que decida la IA» la deja seguir sin respuesta. Si la pregunta es secreta, como una contraseña, se niega.
2. **Texto en vivo (RF-78).** Cada adaptador entrega los pedazos y nunca repite el mensaje entero que llega después. `hilos` los junta y guarda como mucho dos veces por segundo, sin partir una palabra ni un secreto: un registro por pedazo llenaría la base.

3. **Imágenes en el mensaje (RF-79).** Se pegan o se eligen, hasta seis. La pantalla las vuelve a dibujar antes de guardarlas: quedan en 2,000 píxeles y sin los datos ocultos de la foto, como el lugar. El motor solo acepta PNG, JPEG o WebP por su contenido. Se guardan como archivo junto a la base, y la que no se manda se borra al día siguiente. Si otra IA releva, las recibe también. Si la CLI no las admite, la IA y la persona lo saben.

4. **Respuesta con formato fijo (RF-80).** Hoy la usa la revisión de un pipeline: la IA contesta con un veredicto y una lista, no con una línea que haya que buscar en el texto. Claude y Codex la garantizan. A Antigravity se le sigue pidiendo la línea y se lee igual que antes. Si llega algo con otra forma, se muestra tal cual y el pipeline pregunta a la persona.

5. **Seguir por otro camino (RF-81).** Desde cualquier turno terminado se abre otro hilo con la conversación hasta ahí y su propia copia, con los archivos como quedaron entonces. El original sigue igual y no se gasta nada hasta escribir. **Lo hace Malacate, no la CLI:** las suyas solo sirven para la misma IA y guardan la conversación por carpeta, y el camino nuevo vive en otra. La IA que siga recibe lo anterior en el mismo paquete que ya se usa al relevar. Se guardan los archivos de los últimos diez turnos; de los más viejos se dice que ya no se puede.

6. **Sus propios revisores (RF-82).** En «Cambios», «Pedir una revisión» ofrece los que trae cada CLI: Claude revisa código o seguridad, y Codex, código. Nunca empiezan solos, van en Plan y avisan que gastan. Trabajan en una sesión de paso: no reemplazan la conversación de esa IA, que después recibe lo que encontraron. Si esa IA se queda sin cuota, la que releva hace la revisión como un mensaje común. Quedan fuera los que suben código a la nube.

## Opciones consideradas

- **Un evento aparte para el texto a medias, sin guardarlo:** al cerrar la app se perdería lo ya leído, y habría dos caminos para lo mismo.
- **Guardar las imágenes dentro de la base:** crecería sin control y cada copia de seguridad las cargaría.
- **Contestar las preguntas en el cuadro de mensaje:** la IA está esperando en ese turno; un mensaje nuevo iría a la cola.

## Consecuencias

- Las formas exactas salen de la documentación de cada CLI. Falta comprobarlas con las reales.
- Malacate no puede saber si una imagen enseña algo privado: lo avisa antes de mandarla.
- Falta mandar la imagen de un elemento del navegador: pide usar directamente la pieza web de cada sistema.
- Antigravity manda sus opciones como un permiso común: ahí no hay botones propios.
