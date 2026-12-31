# Que una IA use otra app

Hay dos formas. Con Blender sirven las dos, también juntas.

| | Con ratón y teclado | Por su conector |
|---|---|---|
| Sirve para | Cualquier app con ventana, y probar la que estás haciendo | Las que tienen conector, como Blender |
| Rapidez | Un clic a la vez | Una escena completa en un paso |
| Lo que ves | Cómo se mueve el ratón | El resultado |
| Dónde | Windows, y Linux con X11 | Cualquiera |

## Con ratón y teclado

1. En **Ajustes generales, GitHub y vista previa**, en Otras apps, enciende «Dejar que las IAs usen la ventana que les prestes».
2. Abre la app, por ejemplo Blender, y déjala sin minimizar.
3. En un hilo pídelo: «usa mi Blender y ponle techo a la casa».
4. Malacate pregunta qué ventana le prestas. Elige y pulsa **Prestar esta ventana**.
5. La barra del hilo enseña lo que ve la IA. Mueve el ratón mientras hace algo, o pulsa **Tomar el control**, para detenerla.

Antes de borrar, enviar, comprar o cerrar, vuelve a preguntar. Para quitarle la ventana, **Quitar permiso**.

**Lo que se vea en esa ventana se le manda a esa IA.** No prestes una con datos que no quieras compartir.

**En Linux,** escribe `echo $XDG_SESSION_TYPE`. Si dice `wayland`, no se puede: cierra tu sesión y, donde pones tu contraseña, elige «Xorg» o «X11», si aparece.

## Blender por su conector

Usa [MCP for Blender](https://github.com/ahujasid/blender-mcp), un proyecto de la comunidad. Se probó la versión 2.7.0 con Blender 4.0.

1. Instala `uv`, que es quien lo abre. En Windows, con PowerShell: `winget install --id=astral-sh.uv -e`. En Linux, según [su página](https://docs.astral.sh/uv/getting-started/installation/).
2. Con Blender cerrado, ponle su complemento:

   ```bash
   uvx mcp-for-blender@2.7.0 install-addon
   ```

3. Abre Blender. En **Edit, Preferences, Add-ons**, enciende «Interface: MCP for Blender».
4. En la vista 3D pulsa la tecla **N**, abre la pestaña **MCP for Blender** y pulsa **Connect to MCP server**. Se hace cada vez que abres Blender.
5. En Malacate: **Conectores y skills, Agregar, Conector, Llenar con el de Blender**. Guarda, enciéndelo y elige qué IAs lo usan.
6. **Solo en Windows:** en la pestaña **Ajustes** del proyecto, **Aislamiento**, deja el conector de Blender fuera del bloqueo. Adentro, Windows no le permite hablar con Blender. Afuera alcanza lo mismo que tú; las IAs siguen encerradas y cada uso se te pregunta.
7. Pídelo: «hazme este diseño en Blender», con tu imagen.

La IA manda a Blender código de Python, que corre **con tus permisos**, y Malacate te enseña cada uso hasta que lo permitas para ese proyecto. Guarda tu archivo antes. Mientras ese botón esté encendido, otro programa de tu equipo también podría mandarle órdenes a Blender: apágalo al terminar.

Malacate le pide que no mande estadísticas a sus autores.

### Si algo falla

| Pasa… | Qué hacer |
|---|---|
| En Windows: «No contestó en 2 minutos» o «El programa se cerró» | Falta el paso 6 |
| No se pudo abrir | Falta `uv`, o Malacate se abrió antes de instalarlo: ciérralo y ábrelo |
| Dice que no puede hablar con Blender | Falta pulsar **Connect to MCP server** |
| El complemento no enciende, en un Blender instalado con `apt` | `sudo apt install python3-requests python3-numpy`. El de blender.org ya los trae |

## Verlo sin gastar

En la [app simulada](probar-la-rama.md), enciende el ajuste, abre una app **de prueba** y escribe en un hilo «ventana pulsa 200 150». La IA es de mentira; **el ratón y la app son de verdad**. Con «ventana borra» ves la pregunta antes de lo delicado.
