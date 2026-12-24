# 0025: Agentes con oficio, sin IA propia

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] agentes que funcionen con varias IAs (RF-51) y seguir con la etapa 4; [Claude→MiguelRumbo] cómo se construyen y los ocho de fábrica
- Afecta a: agentes 0.1.0 (nuevo), hilos 0.12.0, delegacion 0.3.0, app

## Contexto y problema

Cada CLI tiene sus propios agentes, en su carpeta y con su formato. Uno de Claude no sirve en Codex, y al cambiar de IA por falta de cuota se pierde.

## Decisión

1. **Un agente es una ficha de Malacate:** nombre, figura, instrucciones, tipo de trabajo, hasta dónde llega y, si se quiere, una IA fija. No se escribe nada en las carpetas de las CLIs.
2. **Quien trabaja lo decide el reparto** con el tipo de trabajo del agente. Con IA fija es esa, mientras el proyecto la permita; si no, la que toque.
3. **Sus instrucciones van al empezar cada conversación,** también cuando otra IA sigue el trabajo. Así el relevo no le cambia el oficio.
4. **Nunca puede más que quien lo pide:** vale el modo más estricto entre el suyo, el del turno que lo pide y el del proyecto. En su hilo, la persona puede darle otro.
5. **Dos formas de usarlo:** la persona abre un hilo con él, o una IA lo pide por su nombre con `delegar`. La IA solo ve el nombre y las primeras 160 letras de lo que hace, porque eso va en cada conversación.
6. **Son del proyecto y los escribe la persona.** Un archivo de agentes que traiga el repositorio no se lee.
7. **Ocho de fábrica,** los de la lámina 32. Se cambian, se apagan o se quitan, y quitarlos no los trae de vuelta.

## Opciones consideradas

- **Crear los archivos de agentes de cada CLI:** tres formatos, y ensucia el repositorio o la configuración personal.
- **Leer los agentes del repositorio y pedir aprobación:** queda para cuando haga falta. No leerlos ya cumple que uno ajeno no valga sin permiso.

## Consecuencias

- Quitar un agente deja sus hilos sin sus instrucciones.
- Cambiar sus instrucciones no llega a una conversación ya empezada, sino a la siguiente.
- Las capacidades por agente («GitHub y Stripe» en la lámina) quedan para cuando hagan falta: con el [4B](0027-conectores-que-abre-malacate.md), valen las del proyecto.
