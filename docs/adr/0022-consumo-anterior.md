# 0022: Sumar el consumo anterior a Malacate

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] seguir con la etapa 3; [Claude→MiguelRumbo] qué se lee y qué no
- Afecta a: consumo 0.3.0, hilos 0.9.0, app

## Contexto y problema

Claude y Codex anotan sus sesiones en este equipo. Ahí están los tokens de antes de Malacate, pero junto a las conversaciones enteras, de este y de otros proyectos.

## Decisión

1. **Nada se lee hasta que la persona lo pide,** proyecto por proyecto. Primero ve qué hay; sumarlo es otro paso.
2. **Una lista fija de campos.** El lector declara solo modelo, esfuerzo, fecha, carpeta, identificadores y tokens. Lo demás se salta sin guardarlo ni mostrarlo, tampoco en un error.
3. **De otros proyectos no se lee.** Claude separa por carpeta y las ajenas no se abren. Codex las mezcla: se lee la primera línea, que dice de qué carpeta es, y ahí se deja.
4. **«Antes» termina con el primer mensaje del proyecto en Malacate.** Desde ahí la app ya mide; así nada se cuenta dos veces.
5. **Va en su propia tabla.** Volver a sumar reemplaza. El aprendizaje no lo ve: no se sabe cómo acabó cada turno.
6. **Lo que no se sabe se dice:** esos turnos no tienen tiempo ni hilo.

## Opciones consideradas

- **Excluir las sesiones que abrió Malacate por su identificador:** la app no conserva los de sesiones que ya reemplazó.
- **Leer Antigravity:** sus registros no dicen de qué proyecto son.

## Consecuencias

- No se suma lo que se use fuera de Malacate después de empezar con él.
- Las CLIs borran registros viejos: puede faltar.
- Un formato nuevo se dice como «no se entendió». El de Codex viene de la [investigación](../investigacion/telemetria.md) y no se ha comprobado con registros de la persona, porque contienen conversaciones.
- Cada archivo de ayudantes de Claude cuenta como un turno más.
