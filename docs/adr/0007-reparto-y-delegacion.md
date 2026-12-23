# 0007: Reparto por reglas y agentes de varias IAs

- Estado: aceptado por MiguelRumbo el 2026-12-23
- Fecha: 2026-12-23
- Decisores: [MiguelRumbo] que una IA despliegue agentes de otras con reglas modificables; [Claude→MiguelRumbo] cómo hacerlo
- Afecta a: reparto (nuevo), delegacion (nuevo), cuotas (antes `relevo`), hilos, motores

## Contexto y problema

Cada CLI solo lanza sus propios subagentes. MiguelRumbo quiere que la IA principal despliegue por su cuenta agentes suyos y de las demás, según las virtudes de cada una. El módulo `relevo` mezclaba dos preguntas: cuánta cuota queda y quién debe trabajar.

## Opciones consideradas

1. Reglas escritas en lenguaje claro y aplicadas por la app.
2. Que otro modelo decida en cada tarea.
3. Que la IA principal elija libremente.

## Decisión

La 1.

- **`cuotas`** responde cuánto queda en cada cuenta, ventana y grupo de modelos.
- **`reparto`** es la única puerta que decide quién trabaja: al empezar, al delegar y al relevar. Devuelve motor, modelo, esfuerzo y **el motivo**. «Relevo» sigue siendo el nombre del cambio de IA que deja un nudo.
- **`delegacion`** ofrece a las IAs una herramienta local por MCP con `delegar`, `estado` y `resultado`. `delegar` responde al instante con un número de ayudante, porque Codex corta a los 60 segundos.
- Un **ayudante** es un hilo hijo. La IA principal propone el tipo de tarea; las reglas eligen a la IA.

Límites que aplica la app, no la IA: un ayudante no puede delegar, no tiene más permisos que quien lo pidió, hay tres a la vez de inicio y dos nunca escriben en la misma copia. Ninguna regla puede usar una IA apagada en el proyecto.

Las reglas de fábrica salen de la [investigación](../investigacion/virtudes-ia.md) y se pueden editar, ordenar o apagar. Gana la más específica; si empatan, la de más arriba. Se comparan **empresas del modelo**, no programas, porque Antigravity también ofrece Claude. Donde la evidencia no distingue, gana la que tenga más cuota.

## Consecuencias

### Positivas

- Cada elección se puede explicar y corregir.
- Las reglas se prueban con una tabla de casos, sin gastar cuota.

### Negativas

- Las virtudes cambian con cada versión. Malacate debe medir resultados propios y avisar cuando contradigan una regla.
- Más agentes gastan más cuota; por eso el inicio es una sola IA.
- Que las tres usen bien `delegar` falta probarlo de verdad en la etapa 0.
- La investigación la hizo un modelo de Anthropic: otra IA debe revisar las reglas donde gana Claude.

## Enlaces

- [Virtudes de cada IA](../investigacion/virtudes-ia.md)
- [Capacidades de cada CLI](../investigacion/capacidades-cli.md)
