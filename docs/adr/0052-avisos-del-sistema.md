# 0052: Avisos del sistema con la biblioteca de cada uno

- Estado: aceptado
- Fecha: 2026-12-29
- Decisores: [MiguelRumbo] que existan; [Claude] cómo se arman
- Afecta a: app, ajustes 0.15.0

## Contexto y problema

Si la persona está en otra ventana, no se entera de que un hilo terminó o la necesita. El aviso tiene que llegar por el sistema y, al tocarlo, traer Malacate.

## Opciones consideradas

1. `tauri-plugin-notification`. Es el oficial, pero en escritorio no informa cuando se toca el aviso.
2. Las bibliotecas que ese complemento usa por dentro: `tauri-winrt-notification` en Windows y `notify-rust` en Linux.
3. Abrir un programa del sistema (`notify-send`, PowerShell). En Windows tarda y no informa el toque.

## Decisión

La 2. Todo en `app/src-tauri/src/notificar.rs`.

- **Solo si Malacate no está al frente.** Al frente ya lo dice por dentro.
- **Tres cosas:** un hilo terminó, se detuvo por algo que no hizo la persona, o falta ella (un permiso o una parada de un pipeline). Los hilos que dirige el chat principal y los ayudantes no avisan al terminar: avisa quien los reúne.
- **Lo que pasa en dos segundos sale en un aviso,** con hasta tres nombres.
- **Nunca lleva lo que dijo la IA,** solo el título del hilo o el nombre del proyecto: se ve aunque se comparta la pantalla.
- **Se apaga en Ajustes › Hilos.** Viene encendido.

## Consecuencias

- Dos dependencias más, una por sistema.
- Windows solo enseña avisos de programas instalados. La app de desarrollo los muestra a nombre de PowerShell.
- El aviso trae la ventana, no abre el hilo: el que terminó o pide ya está señalado ahí.
