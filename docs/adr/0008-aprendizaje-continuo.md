# 0008: Aprendizaje continuo con conteos y límites

- Estado: aceptado por MiguelRumbo el 2026-12-23
- Fecha: 2026-12-23
- Decisores: [MiguelRumbo] que la app aprenda sola de las IAs y de su forma de trabajar, y ajuste casi en tiempo real; [Claude→MiguelRumbo] cómo hacerlo y hasta dónde
- Afecta a: aprendizaje (nuevo), proyectos, hilos, cuotas

## Contexto y problema

MiguelRumbo quiere que Malacate vea cómo rinde cada IA, cuánto gasta y cómo trabaja él, y que mejore el reparto sin pedírselo. Su ejemplo: si usa sobre todo Claude y Codex, que Antigravity documente.

La [investigación](../investigacion/aprendizaje-continuo.md) encontró que recordar y capturar correcciones sí funciona. De varios proyectos que prometen «volverse más listos» no halló una medición. También advierte que con pocas tareas dos IAs iguales parecen distintas por casualidad.

## Opciones consideradas

1. Contar resultados y proponer reglas simples, sin llamar a un modelo.
2. Que un modelo lea las conversaciones y escriba sus propias reglas.
3. Un algoritmo que pruebe IAs al azar para aprender cuál conviene.

## Decisión

La 1, en un módulo nuevo y apagable: `aprendizaje`. Lee lo que `hilos` ya guarda y la cuota, cuenta y crea ajustes. Un ajuste aceptado es una regla más del proyecto; `reparto` sigue siendo la única puerta que elige.

| Nivel | Qué incluye |
|---|---|
| **Lo hace solo y avisa** | Repartir según la cuota en tareas donde las IAs empatan y ya están encendidas en el proyecto; preseleccionar lo que la persona siempre elige; subir el esfuerzo tras un fallo; apagar un ajuste propio que falla |
| **Pregunta la primera vez** | Cambiar quién programa, bajar modelo o esfuerzo para ahorrar, y guardar una costumbre como regla. Si se acepta, sigue solo |
| **Nunca lo toca** | Permisos y frenos, IAs apagadas, dinero o cuentas, revisión por otra empresa, memoria propia de cada CLI y datos de otros proyectos |

Una regla escrita por la persona siempre gana sobre un ajuste aprendido.

La investigación recomendaba solo sugerir el ejemplo de Antigravity. Se eligió hacerlo solo porque MiguelRumbo pidió autonomía, la IA ya está permitida en ese proyecto y la evidencia no distingue a las tres al documentar. Se avisa y se deshace con un clic.

«Tiempo real» vale para la cuota, los fallos y las preferencias. Decir qué IA trabaja mejor exige unas 30 tareas parecidas por IA como mínimo, y aun así solo detecta diferencias grandes. El conteo vuelve a cero cuando cambia la versión del modelo.

## Consecuencias

### Positivas

- Aprender no gasta cuota ni envía datos a nadie.
- Cada ajuste dice qué se observó, con cuántos casos y desde cuándo.

### Negativas

- Los umbrales se [midieron con personas inventadas](../investigacion/2026-12-24-umbrales-del-aprendizaje.md); se corrigen con el uso.
- Las señales engañan: aceptar un cambio no prueba que esté bien.
- Guardar hábitos puede sentirse como vigilancia. Por eso se ve, se pausa y se borra.

## Enlaces

- [Módulo aprendizaje](../modulos/aprendizaje.md)
- [Reparto por reglas](0007-reparto-y-delegacion.md)
