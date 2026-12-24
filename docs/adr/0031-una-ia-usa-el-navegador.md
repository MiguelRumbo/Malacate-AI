# 0031: Una IA usa su propia página

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] que la IA pueda controlar un navegador dentro de Malacate; [Claude→MiguelRumbo] cómo, y qué se pregunta
- Afecta a: navegador 0.2.0, permisos 0.7.0, ajustes 0.11.0, hilos, app

## Contexto y problema

La vista previa solo la maneja la persona. Una IA que arregla una pantalla necesita abrirla, leerla y pulsar. Pero una página puede comprar, publicar, llevarse datos o darle órdenes.

## Decisión

1. **Una ventana por hilo, que la persona ve,** con la misma pieza web de la app. Nace vacía: sin sesiones, contraseñas ni lo que dejó otra IA. Al cerrarla se borra todo. Tres a la vez.
2. **Cuatro herramientas, iguales para las tres IAs:** `abrir`, `leer`, `pulsar` y `escribir`. La página llega como texto con sus elementos numerados. No hay forma de ejecutar código propio en ella.
3. **Qué se pregunta:**

| | Este equipo | Internet |
|---|---|---|
| Leer, o seguir un enlace del mismo sitio | no | no, si ya se dejó abrir |
| Abrir | no | sí; se puede recordar el sitio |
| Pulsar | no | cada vez |
| Escribir | no | cada vez, con el texto a la vista |

En Preguntar también se pregunta por lo de este equipo; en Plan solo se mira. **Sin freno no quita las preguntas de internet.**

4. **Se aprueba lo que de verdad se va a pulsar.** Malacate lee el elemento antes de preguntar y otra vez antes de pulsar. Si cambió, no hace nada.
5. **Nunca escribe contraseñas, códigos ni tarjetas.** Tampoco ve lo que tienen: solo si están llenos.
6. **«Tomar el control»** detiene a la IA donde esté. Al devolverlo sigue sola, pero no entra a un sitio que la persona abrió sin pedirlo.
7. **En internet solo `https` y con nombre.** Ni números, ni puertos raros, ni aparatos de la red de casa.

## Opciones consideradas

- **Manejar el Chrome instalado:** acepta más sitios y sirve con `isTrusted`. Es el segundo paso: hay que encontrarlo en cada sistema, y en la nube no hay uno para probarlo.
- **Usar el navegador de la persona, con sus sesiones:** cómodo, y un error llegaría a su correo o a su banco.
- **Traer un navegador propio:** más de 150 MB y sus actualizaciones de seguridad a nuestro cargo.

## Consecuencias

- Algunos sitios, como el acceso de Google, rechazan navegadores incrustados. Los que exigen una pulsación «de verdad» tampoco responden.
- Un sitio que se dejó abrir puede recibir datos en la propia dirección de sus enlaces. Por eso recordarlo dice que vale para cualquier página de ese sitio.
- Cada turno le cuenta a la IA cuatro herramientas más. Se apaga en Ajustes.
- La IA no ve imágenes de la página todavía.
- Falta verlo en Windows y macOS, y con IAs reales.
