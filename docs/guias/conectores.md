# Agregar un conector

Un conector da acceso a otro servicio: tus issues, tu base de datos, tus documentos. Se configura una vez en **Conectores y skills**, en la barra de la izquierda, y eliges qué IAs lo usan en cada proyecto.

## Los pasos

1. Busca en la página del conector cómo se abre. Suele venir como `command` y `args`, por ejemplo `npx` con `-y` y `nombre-del-paquete@1.2.3`.
2. En esa pantalla, **Agregar, Conector**. En «Programa» va el `command`. En «Argumentos», cada uno en su línea.
3. En «Nombres de sus claves» escribe **el nombre** de la variable que pide, como `GITHUB_TOKEN`. Nunca la clave: Malacate no la guarda y la rechaza si la reconoce.
4. Pon la clave en tu equipo, como se explica abajo, y vuelve a abrir Malacate.
5. Pulsa **Encender**, revisa qué programa abre y apruébalo solo si confías en quien lo hizo: corre con tus permisos.

Si ya lo tienes en una de tus IAs, sale en **Lo que ya trae cada IA**, y «Configurar aquí» llena la ficha por ti.

La primera vez que una IA use cada herramienta, Malacate te pregunta y te enseña lo que va a mandar. Vale también para los de tu cuenta.

## Los de tu cuenta de Claude o de ChatGPT

Los que conectaste en claude.ai o en ChatGPT no se configuran otra vez:

1. En **Lo que ya trae cada IA**, pulsa Claude o Codex.
2. Pulsa **Buscar en mi cuenta**. No gasta mensajes.
3. Enciende los que quieras usar en ese proyecto.

Lo que contesten le llega directo a la IA, así que enciende solo los que necesites. Si uno dice que le falta algo, arréglalo en la página de tu cuenta y busca otra vez.

## Poner la clave en tu equipo

Malacate lee las variables con las que se abrió. Si cambias una, ciérralo y ábrelo otra vez.

**Linux, abriéndolo desde el menú.** Crea el archivo `~/.config/environment.d/malacate.conf` con una línea por variable, cierra tu sesión y vuelve a entrar:

```bash
GITHUB_TOKEN=aquí-va-tu-clave
```

Que solo tú puedas leerlo:

```bash
chmod 600 ~/.config/environment.d/malacate.conf
```

**Linux, abriéndolo desde una terminal.** Vale solo para esa vez, y la clave no queda en el historial:

```bash
read -rs GITHUB_TOKEN && export GITHUB_TOKEN && cargo run -p malacate
```

**Windows.** Busca «Editar las variables de entorno de esta cuenta», agrega una nueva y vuelve a abrir Malacate. Falta probarlo. Ahí la clave queda en el registro, que las IAs leen aunque trabajen aisladas ([por qué](../modulos/aislamiento.md#lo-que-sigue-expuesto)): para una clave delicada, abre Malacate desde una PowerShell donde la pusiste con `$env:NOMBRE = "…"`.

Las demás aplicaciones que abras también podrán leer una variable puesta de forma permanente. Usa una clave con los permisos justos.

## Si algo falla

| Dice… | Qué hacer |
|---|---|
| Falta conectar | Falta la variable, o no la vio al abrirse. Vuelve a abrir Malacate |
| No se pudo abrir | Lee el motivo en su detalle. Lo más común: el programa no está instalado |
| Apagado: falta que lo apruebes | Cambiaste lo que abre. Revísalo y enciéndelo otra vez |
| Pide una clave… | Algunos solo dejan entrar iniciando sesión en una página. Esos todavía no se pueden |
| Falta «curl» | En Linux, instálalo con el gestor de tu sistema. Windows y macOS ya lo traen |

## Blender

Su ficha ya viene lista: **Agregar, Conector, Llenar con el de Blender**. Antes hay que ponerle su complemento a Blender, como dice [esta guía](usar-otras-apps.md#blender-por-su-conector).

## OpenPencil: «forbidden path»

OpenPencil solo abre y guarda en las carpetas que tú le autorizas, y **no cuenta las de adentro**: autorizar `mi-proyecto` no sirve para `mi-proyecto/diseno`. Se comprobó con la versión 0.18.0.

1. Abre OpenPencil y elige como carpeta de trabajo justo la que guarda tus diseños, por ejemplo `mi-proyecto/diseno`.
2. Pide el dibujo desde el chat del proyecto. La copia de cada hilo es otra carpeta y necesitaría su propio permiso.

Sin el conector, la IA también puede dibujar con el programa `openpencil` de la terminal, que trabaja en la copia del hilo sin pedir carpeta.

## Si solo te dan una dirección

Pégala en **Programa o dirección**, por ejemplo `https://ejemplo.com/mcp`. Si pide una clave, escribe el nombre de su variable; Malacate la manda como `Authorization: Bearer`. Antes de encenderlo ves a dónde se conecta.
