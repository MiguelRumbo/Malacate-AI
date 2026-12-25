# 0029: Una terminal para la persona y medidores en los tres sistemas

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] una librería para cada cosa; [Claude→MiguelRumbo] cuáles, y que la terminal sea suya y no de las IAs
- Afecta a: terminal 0.1.0 (nuevo), ajustes 0.10.0, nucleo, app

## Contexto y problema

La pestaña Terminal solo enseñaba lo que corrieron las IAs. Para probar algo había que salir de Malacate. Y la CPU y la memoria solo se leían en Linux.

## Decisión

1. **Una terminal de verdad por hilo, en su carpeta,** con el intérprete de comandos de la persona. Se abre cuando ella lo pide, nunca sola.
2. **Es de la persona, no de las IAs.** Corre con sus permisos y sin el freno de Malacate. Lo que se escribe y lo que sale no va a la conversación, a la memoria ni a la base.
3. **Dos piezas para la terminal:** `portable-pty` la abre en los tres sistemas y `@xterm/xterm` la dibuja. Una sola no hace las dos cosas. `@xterm/xterm` se carga al abrir la primera.
4. **`sysinfo` mide CPU, memoria y disco** en Windows y macOS. En Linux se siguen leyendo de `/proc` y no se compila.
5. **La pantalla pregunta y el motor contesta** lo que haya nuevo, o espera hasta 10 segundos. Así una salida enorme no inunda la ventana. Se conservan los últimos 512 KB.
6. **La política de la ventana no se afloja.** `@xterm/xterm` escribe estilos en la página, que está prohibido; sus reglas se pasan a hojas que solo puede crear el código de la app.

Las tres piezas son MIT.

## Opciones consideradas

- **Escribir la terminal sin librerías:** abrirla pide código `unsafe`, prohibido en el proyecto, y uno distinto por sistema.
- **Abrir la terminal del sistema en esa carpeta:** más simple, pero saca de la app, que es lo que se quería evitar.
- **`tauri-plugin-shell`:** ejecuta programas, no abre una terminal.
- **Permitir estilos escritos en la página:** una línea menos de código a cambio de una defensa menos.

## Consecuencias

- Quien controle la ventana de Malacate podría ejecutar programas. Por eso la terminal se puede apagar en Ajustes y la pantalla nunca muestra HTML de una IA o de una página.
- Al cerrar la app se cierran las terminales y lo que corría en ellas. Al mandar un hilo a la papelera, la suya también.
- Un enlace en la salida no se puede pulsar: puede decir una dirección y llevar a otra.
- Falta verlo en Windows y macOS: aquí solo se revisó que el código encaja en los dos.
