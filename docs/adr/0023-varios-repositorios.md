# 0023: Varios repositorios en un proyecto

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] seguir con la etapa 3; [Claude→MiguelRumbo] cómo se guardan y qué queda fuera
- Afecta a: proyectos 0.5.0, hilos 0.10.0, consumo 0.4.0, app

## Contexto y problema

Una tienda y su servidor suelen vivir en dos repositorios. Como dos proyectos, no comparten reglas, decisiones ni consumo.

## Decisión

1. **Uno es el principal** (`Proyecto.carpeta`) y los demás van en `Proyecto.otros`. El chat del proyecto trabaja en el principal.
2. **Cada carpeta es de un solo proyecto,** tampoco dentro de otra: la lista de IAs permitidas vale por carpeta.
3. **Sumar uno pide la misma confianza** que registrar un proyecto, y usa la carpeta que la persona eligió en el diálogo, no una ruta escrita por la pantalla.
4. **Un hilo trabaja en uno solo,** el que se elige al abrirlo. Lo que ya sabe el proyecto viaja igual.
5. **De qué repositorio es un hilo se le pregunta a Git,** no se guarda: su copia lo dice.
6. **Quitar uno no borra nada.** Sus hilos siguen, pero no se pueden borrar ni restaurar hasta que vuelva.

## Opciones consideradas

- **Un hilo con copias en dos repositorios a la vez:** pide que la IA trabaje desde una carpeta que contiene ambas y que cambios, notas, unión y papelera sean por copia. Queda pendiente: se abre un hilo en cada uno.
- **Guardar el repositorio en el hilo:** una segunda verdad que se desactualiza si la carpeta se mueve.

## Consecuencias

- El mapa y GitHub se ven por repositorio.
- Las propuestas de una IA («Dividir en hilos») abren en el principal.
