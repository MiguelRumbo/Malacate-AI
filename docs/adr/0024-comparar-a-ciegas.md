# 0024: Comparar dos IAs a ciegas

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] comparar IAs es una de las cuatro ideas que quiere; [Claude→MiguelRumbo] cómo se esconde quién es quién
- Afecta a: comparaciones 0.1.0 (nuevo), hilos 0.11.0, aprendizaje 0.2.0, avisos 0.5.0, ajustes 0.7.0, app

## Contexto y problema

Ver quién hizo un trabajo cambia cómo se juzga. Para elegir por el resultado hay que no saberlo, y muchas cosas lo delatan: el color del hilo, la rama, la firma, el orden, cuál acaba antes y la propia IA diciendo su nombre.

## Decisión

1. **Módulo aparte de `pipelines`.** Solo necesita hilos; así funciona sin construir los pipelines.
2. **Se esconde en el motor, no en la pantalla.** Un hilo «ciego» no sale en la lista, el mapa ni los archivos, y en lugar de sus avisos va uno que solo dice «algo cambió en una comparación». La pantalla no puede enseñar lo que no recibe.
3. **Las letras se sortean** antes de abrir los hilos, y los dos llevan el mismo título.
4. **Nada se enseña hasta que acaban las dos.** El tiempo también delata.
5. **Los nombres se tapan** (`▒▒▒`) en el resumen, los nombres de archivo y las líneas, por palabras completas y solo hasta elegir.
6. **Cada una trabaja sola con la IA pedida:** sin relevo, sin esperar cuota y sin ayudantes. Si una no acaba, se dice y no cuenta.
7. **Un permiso se enseña entero,** aunque deje ver quién lo pide. Decidir bien importa más.
8. **Al elegir,** la otra va a la papelera. Primero se mueven las carpetas y luego se guarda la elección: si algo falla, no se eligió nada.
9. **La elección se cuenta aparte.** El aprendizaje la enseña como un gusto y no cambia ninguna regla.

## Opciones consideradas

- **Esconder solo en la pantalla:** un descuido en cualquier vista nueva lo revelaría.
- **Reescribir la firma de los commits:** cambia el historial. No se enseñan los commits mientras se compara.

## Consecuencias

- Cuesta dos trabajos y ocupa dos lugares de los que trabajan a la vez. Se dice antes.
- La cuota de cada IA sigue a la vista y puede dar una pista. También el estilo al escribir.
- Un proyecto que hable de estas IAs verá palabras suyas tapadas en la comparación.
- «Comprobaciones» de la lámina 31 espera a que Malacate sepa correr pruebas (corte 5A).
