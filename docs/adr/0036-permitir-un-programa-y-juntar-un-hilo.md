# 0036: Permitir un programa en un hilo y juntar un hilo con el proyecto

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] corregir lo que falló en la [prueba con Trip-Rank](../investigacion/2026-12-24-prueba-real-con-trip-rank.md); [Claude→MiguelRumbo] las reglas de abajo
- Afecta a: permisos 0.10.0, git 0.9.0, hilos 0.20.0, motores 0.7.0, app

## Contexto y problema

En Auto, una IA real pidió permiso más de 50 veces para una tarea que casi todo el tiempo leía. Y al terminar un hilo, sus archivos se quedaban en su copia sin que nadie lo dijera.

## Decisión

1. **Se reconocen más comandos que solo leen**, y desde lo adjunto se puede copiar hacia un archivo nuevo de la copia.
2. **«Permitir «npx tsc» en este hilo».** Vale para ese programa con esa orden, en ese hilo, en Auto y hasta cerrar Malacate: vive en memoria. Solo se ofrece si con eso bastaría para dejar pasar el comando.
3. **Los frenos ganan siempre.** Publicar, borrar sin vuelta atrás, salir de la copia, contraseñas y los frenos de la persona siguen preguntando aunque el programa esté permitido.
4. **Lo que lanza otros programas nunca se permite así** (`xargs`, `eval`, `exec`…), ni un intérprete con el código escrito en el mismo comando (`python -c`).
5. **Un hilo lee las copias de los otros hilos del proyecto**, sin escribir en ellas. Quien compara a ciegas no ve a nadie ni es visto.
6. **Juntar es todo o nada, y solo en este equipo.** Se guarda lo pendiente del hilo, la unión se calcula en la memoria de Git y la rama del proyecto solo avanza si no choca y no pisaría nada sin guardar. No corre ganchos ni usa la red.
7. **Si choca, se dice qué archivos** y no se toca la carpeta del proyecto. Lo resuelve la IA del hilo en su copia.
8. **Las librerías las instala la persona**, con un botón que escribe `npm ci --ignore-scripts` en su Terminal. No se ofrece si el hilo cambió `package.json`, `package-lock.json` o `.npmrc`: correría con los permisos de la persona algo que escribió una IA.
9. **Un motor dice si trabaja sin internet** (`sin_internet`). Con eso se avisa antes de permitirle una descarga.

## Opciones consideradas

- **Recordar el programa para siempre:** un permiso amplio que nadie vuelve a mirar.
- **Dar internet al encierro de Codex:** también podría sacar lo que lee.
- **Instalar solo al crear la copia:** corre código de terceros sin que nadie lo pida.
- **`git merge` en la carpeta del proyecto:** si choca, la deja a medias.

## Consecuencias

- Permitir `python3` en un hilo deja correr cualquier archivo de su copia, también uno que la IA acaba de escribir. Lo que haga por dentro no se ve; la ayuda del botón dice hasta cuándo vale.
- La unión pide Git 2.38.
- Solo se ofrecen librerías de `npm`, con el archivo en la raíz del proyecto.
