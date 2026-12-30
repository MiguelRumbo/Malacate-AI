# Plan: cinco mejoras tomadas de T3 Code

**Estado:** construidas las cinco, con IAs simuladas. Falta probarlas con IAs reales y en Linux. **Lo pidió MiguelRumbo** el 2026-12-29: las cinco de la [comparación](../investigacion/2026-12-29-t3-code.md), en orden. Si hace falta decidir algo, se le pregunta con una recomendación.

| # | Mejora | Requisito | Dueño |
|---|---|---|---|
| 1 | Avisos del sistema | RF-106 | `app` |
| 2 | Deshacer lo de un turno | RF-107 | `git`, `hilos` |
| 3 | Buscar en todo | RF-108 | `hilos`, `app` |
| 4 | Preparar la copia de cada hilo | RF-109 | `proyectos`, `hilos`, `aislamiento` |
| 5 | Vigilar el pull request | RF-110 | `agenda`, `github` |

## Decisiones de [Claude]

**1. Avisos.** Solo cuando Malacate no está al frente, y solo si un hilo termina, se detiene o pide algo. Los que llegan juntos salen en uno. Nunca llevan lo que dijo la IA: el aviso se ve con la pantalla compartida. Se apagan en Ajustes.

**2. Deshacer.** Regresa los archivos a como estaban antes del último turno que los tocó. Antes guarda cómo están, así que se puede rehacer. No borra commits ni toca lo que Git ignora. La conversación se queda, y la IA que siga se entera de que se deshizo. Lo que la persona cambió después de ese turno también regresa: se enseña la lista antes.

**3. Buscar.** `Ctrl+K`. Proyectos, hilos y lo que se dijo, sin distinguir acentos. Todo en este equipo; no gasta. Los hilos de una comparación a ciegas no salen.

**4. Preparar la copia.** Un comando por proyecto, que escribe la persona o acepta de una sugerencia, como `npm ci --ignore-scripts`. Apagado de fábrica. Corre una vez, antes del primer turno de cada hilo nuevo, con el mismo bloqueo que las IAs. Si falla, el hilo sigue y se dice. Nunca en un hilo que nace de un pull request ([ADR 0054](../adr/0054-preparar-la-copia-de-cada-hilo.md)).

**5. Vigilar.** Se enciende por hilo. Mira cada 5 minutos y le escribe al hilo si una comprobación falla, si choca o si alguien pide cambios. Hasta 3 veces por pull request; después avisa a la persona. No publica ni une: eso sigue pidiendo un sí. Lo que venga de GitHub va como dato, y en un repositorio público lo que escriben lo lee la persona ([ADR 0055](../adr/0055-vigilar-un-pull-request.md)).

## Orden

Una por una, cada una con sus pruebas, su documento y su commit. Al final, todo junto en la app con IAs simuladas.
