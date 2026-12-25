# 0039: Una IA usa la ventana de otra app

- Estado: aceptado
- Fecha: 2026-12-25
- Decisores: [MiguelRumbo] que la IA maneje Blender y otras apps con ratón y teclado, dentro de Malacate, con permiso una vez por ventana y las tres librerías nuevas; [Claude→MiguelRumbo] cómo
- Afecta a: escritorio 0.1.0 (nuevo), permisos 0.11.0, delegacion 0.5.0, capacidades 0.3.0, ajustes 0.14.0, hilos, app

## Contexto y problema

Un programa como Blender, o la ventana que se está desarrollando, solo se prueba viéndola y usándola. Las CLI no lo ofrecen igual en los dos sistemas. Y quien puede mover el ratón puede borrar, enviar o leer cualquier cosa que esté abierta.

Se probó antes [NOCA](https://github.com/NVIDIA/noca), en una máquina aparte: mueve bien el ratón, pero no nota que la ventana cambió, puede mandar la pantalla entera y, si se corta, deja un botón apretado.

## Decisión

1. **La persona presta una ventana.** La IA la pide y dice para qué; la persona la elige de una lista. El sí dura en ese hilo hasta que la quita, la cierra o cambia la IA. No se puede recordar para otra vez.
2. **La IA solo recibe esa ventana.** Lo que se le ponga encima va en gris y ahí no se pulsa. Los diálogos que abra el mismo programa después cuentan como suyos; sus otras ventanas, no.
3. **Una captura, un paso.** Siete herramientas iguales para las tres IAs: `pedir`, `ver`, `pulsar`, `arrastrar`, `mover`, `teclas` y `escribir`. Cada paso nombra la captura en que se basa y devuelve otra. Justo antes de actuar se compara la zona: si cambió, no se hace nada.
4. **Vuelve a preguntar antes de lo delicado:** borrar, enviar, comprar o cerrar. Lo dice la IA, y además se reconoce por sus palabras y por teclas como Supr o Ctrl+W. **Sin freno no quita esa pregunta.** En Plan solo se mira; en Preguntar se pregunta cada paso.
5. **Mover el ratón detiene a la IA.** «Tomar el control» y «Quitar permiso» están siempre a la vista. Al detenerse suelta teclas y botones.
6. **No se prestan** Malacate, las terminales, los programas de contraseñas ni los ajustes del sistema. Un navegador se presta con aviso, porque ahí están las sesiones.
7. **Viene apagado.** Se enciende en Ajustes.
8. **Un hilo a la vez** usa el ratón. Los demás esperan.

### Dependencias

| Librería | Para qué | Licencia |
|---|---|---|
| `x11rb` | Ventanas, captura, ratón y teclado en Linux con X11 | MIT o Apache-2.0 |
| `xcap` | Lista de ventanas y captura en Windows | Apache-2.0 |
| `enigo` | Ratón y teclado en Windows | MIT |
| `png` | Guardar la captura para la IA | MIT o Apache-2.0 |

Las de cada sistema se compilan solo ahí. Ninguna obliga a usar `unsafe` en nuestro código. `png` ya venía con Tauri.

### Blender por su conector

Se usa el [MCP for Blender](https://github.com/ahujasid/blender-mcp) como cualquier [conector](0027-conectores-que-abre-malacate.md). La ficha viene lista en la pantalla, con la versión fija. Para eso, un conector ahora puede devolver imágenes, y Malacate pide a todos que no manden estadísticas (`DISABLE_TELEMETRY`, `DO_NOT_TRACK`).

## Opciones consideradas

- **Traer NOCA dentro:** es Python, con sus propias dependencias, y habría que rodearlo de todo lo de arriba.
- **El permiso de escritorio remoto de Wayland:** da el ratón de toda la pantalla, no de una ventana. Queda para después.
- **Leer los botones por accesibilidad:** diría qué es cada cosa sin adivinar, pero Blender dibuja los suyos y no los ofrece. Es la mejora siguiente para las demás apps.

## Consecuencias

- **En Wayland no funciona.** Malacate lo dice y explica cómo entrar con X11.
- Mientras la IA da un paso, el ratón es suyo: comparten el mismo.
- Cada paso manda una imagen. Gasta más cuota que un conector: si la app tiene uno, conviene ese.
- **Si la IA llama «abrir» a un botón que borra, no se nota.** No se leen los botones. Se reduce viendo la imagen en la pregunta y mirando la barra.
- **No se distingue un campo de contraseña.** Se le pide no escribir ahí y no se prestan esos programas, pero no hay forma de comprobarlo.
- El MCP de Blender ejecuta código de Python con los permisos de la persona y su puerta en el equipo no pide clave. Lo dice la [guía](../guias/usar-otras-apps.md).
- Falta verlo con IAs reales, con varias pantallas, con la imagen ampliada y con GNOME o KDE.
