# 0057: La tarjeta de video se mide sin librerías nuevas

- Estado: aceptado
- Fecha: 2026-12-30
- Decisores: [MiguelRumbo] verla junto a CPU, memoria y disco; [Claude] cómo se lee
- Afecta a: equipo 0.2.0, nucleo, app

## Contexto y problema

«Este equipo» no decía cuánto trabaja la tarjeta de video, que es lo que se ocupa con un modelo local.

## Opciones consideradas

1. **`nvidia-smi`**, que viene con el controlador de NVIDIA en Windows y Linux. Contesta en unos 90 ms.
2. **Los contadores de Windows.** Sirven para todas las marcas, pero leerlos directo pide código `unsafe`, prohibido en el proyecto, y con sus programas tarda casi 2 segundos.
3. **Una librería nueva** para cada marca.

## Decisión

La 1, y en Linux también lo que el controlador de AMD deja en `/sys/class/drm`. Se enseña el uso y, debajo, su memoria. Si hay varias tarjetas, la que más trabaja. Se corta a los 2 segundos y solo se pregunta con el panel a la vista, como lo demás.

## Consecuencias

- En Windows, con AMD o Intel, dice «No disponible». En Linux, también con Intel.
- En una portátil con dos tarjetas, preguntar cada 5 segundos puede no dejar dormir a la de NVIDIA mientras el panel está a la vista. Sin medir.
