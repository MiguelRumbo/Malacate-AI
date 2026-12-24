# 0027: Malacate abre los conectores, no las IAs

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] conectores sin guardar claves («Sí, sin guardar claves»); [Claude→MiguelRumbo] cómo se construyen
- Afecta a: capacidades 0.1.0 (nuevo; el punto 11 es 0.2.0), permisos 0.6.0, delegacion 0.4.0, ajustes 0.9.0, hilos, app

## Contexto y problema

Cada CLI abre sus propios conectores (servidores MCP), con su formato, sus permisos y su manera de guardar claves. El plan era entregarle a cada una los de Malacate en cada turno. Así el freno sería distinto en cada IA, la clave quedaría al alcance de la CLI y, con el encierro de Antigravity, el programa correría dentro de la jaula y sin internet garantizado.

## Decisión

1. **Malacate es el único que abre el programa.** Ofrece sus herramientas a la IA por el mismo servidor de los [ayudantes](0016-servidor-de-ayudantes.md), que ya se crea en cada turno. Las tres IAs ven lo mismo.
2. **No se guarda ninguna clave, solo el nombre de la variable de entorno.** El programa recibe las variables nombradas y una lista corta de las comunes (`PATH`, `HOME`, idioma…), nada más. La IA nunca ve su valor: si aparece en una respuesta o un error, se tapa.
3. **Un conector nace apagado.** Se enciende viendo qué programa abre, con cada argumento en su línea. Cambiar el programa, un argumento o una variable lo apaga y borra sus permisos.
4. **Cada uso pregunta,** con los datos completos a la vista. «Permitir siempre esta herramienta» vale en Auto, en ese proyecto y para esa herramienta. Lo que el conector diga de sí mismo («solo lectura») no cuenta.
5. **Si el conector cambia cómo describe una herramienta, su permiso se olvida** y ese uso se rechaza: la IA y la persona vieron otra cosa.
6. **Lo que contesta es dato.** Cada línea viaja marcada como información del conector, y se corta en 200,000 letras.
7. **Se abre cuando se usa y se cierra al acabar el turno,** con todo su grupo de procesos. Corre en una carpeta de Malacate, no en la del proyecto: un repositorio no puede plantar una versión suya del programa.
8. **Se configura una vez para todos los proyectos;** en cada proyecto se elige qué IAs lo usan. Los ayudantes que pide una IA también los reciben. Las comparaciones a ciegas, no: cambiaría lo que se compara.
9. **Una skill se copia a los datos de Malacate** y llega a la IA como una carpeta que puede leer, con su nombre y descripción al empezar la conversación. Sin enlaces ni credenciales, hasta 500 archivos y 10 MB.
10. **Lo que cada CLI ya tiene solo se muestra** cuando la persona pulsa «Buscar». Un conector con una clave escrita dentro se ve por su nombre y no se copia. Los plugins no se convierten.
11. **También sirve una dirección de internet** (agregado después). Se conecta el `curl` del equipo: trae sus certificados y su proxy, y la app no suma una librería de red.
    - Solo `https://`, o `http://` de este equipo. No sigue redirecciones: la clave es para la dirección que se aprobó.
    - Una clave como mucho, por su variable. Va en `Authorization: Bearer`, y `curl` la recibe por su entrada, no en sus argumentos.
    - Sin iniciar sesión en una página (OAuth): se dice y no se intenta.

## Opciones consideradas

- **Pasar los conectores a cada CLI:** tres formatos y tres frenos; la clave llega a la CLI.
- **Guardar las claves en el llavero del sistema:** más cómodo, pero MiguelRumbo eligió no guardarlas.
- **Una librería de red para los de internet:** más control, a cambio de una dependencia grande. `curl` ya viene con Windows y macOS, y en Linux casi siempre está.

## Consecuencias

- El programa de un conector corre **con los permisos de la persona** y con internet. Encenderlo es confiar en quien lo hizo, y así se dice al aprobarlo.
- Un conector que guarda algo entre turnos en memoria lo pierde.
- La persona tiene que poner la variable antes de abrir Malacate ([guía](../guias/conectores.md)).
- `npx` y parecidos pueden bajar otra versión del programa entre un uso y otro. Conviene fijarla en los argumentos (`paquete@1.2.3`).
