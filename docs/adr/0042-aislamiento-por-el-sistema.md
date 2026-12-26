# 0042: Lo que una IA no debe tocar lo cierra el sistema operativo

- Estado: aceptado
- Fecha: 2026-12-25
- Decisores: [MiguelRumbo] bloqueo real, no por texto, con diferentes modos de uso, y la librería `mxc-sdk`; [Claude→MiguelRumbo] cómo
- Afecta a: aislamiento 0.1.0 (nuevo), motores 0.8.0, capacidades 0.3.0, pipelines, app, CI
- Cambia: el [ADR 0012](0012-encierro-de-antigravity.md), que solo encerraba a Antigravity

## Contexto y problema

Una IA que corre en el equipo alcanza lo mismo que la persona: `~/.aws/credentials`, sus llaves SSH, sus variables, Docker y la red de su casa. Pedirle por escrito que no lo toque no lo impide, y el permiso de Malacate decide sobre lo que la IA *pide*, no sobre lo que un programa hace por dentro. El caso real: las claves de AWS en el archivo de su CLI, que Claude podía leer.

## Decisión

1. **El límite lo pone el sistema, y abarca a todo lo que la IA lanza.** Vale para las tres IAs, los conectores y los comandos de un pipeline. Lo que no se da no existe adentro: no es una lista de prohibidos.
2. **Cuatro modos por proyecto:** Solo mirar, Cerrado, Protegido y Abierto. Sin elegir, vale Protegido donde el equipo lo cumple.
3. **En Linux, `bubblewrap`,** que Malacate ya usaba, y sin red. La única salida es un proxy de Malacate por un enchufe de archivo: decide a dónde se va y anota lo que no pasó.
4. **En Windows, los contenedores de proceso del sistema,** con la librería MXC de Microsoft. Pide Windows 11 con las actualizaciones de agosto de 2026. Su aviso de uso a Microsoft no se compila.
5. **La red se mide por la dirección, no por el nombre.** Este equipo, la red de casa y el servicio que entrega claves en la nube quedan fuera aunque un sitio público apunte ahí.
6. **Cada IA ve su propia sesión y nada de las otras.** Sin ella no contesta.
7. **Si no hay bloqueo, se dice.** Sin soporte no se puede elegir un modo que no se cumple, y lo que ya trabajó encerrado no se abre suelto.
8. **Se comprueba en el equipo de la persona.** «Comprobar ahora» se encierra a sí misma e intenta saltárselo de once maneras, con una clave de mentira.
9. **Docker es otro bloqueo.** Quien obedece a `docker` corre fuera del encierro. Un conector así se abre solo si su contenedor no monta el equipo, no pide privilegios y no recibe el enchufe de Docker.

## Opciones consideradas

- **Reglas en las instrucciones o en la configuración de cada CLI:** la IA, o un programa que lanza, puede no cumplirlas.
- **Todo en Docker:** obliga a instalarlo, no ve las herramientas del equipo y las CLIs perderían su sesión. Queda para los conectores.
- **El encierro propio de cada CLI:** el de Claude no existe en Windows, el de Codex no tapa las variables ni lo que la persona aprueba, y ninguno cubre conectores ni comandos de Malacate.
- **Otro usuario del sistema:** pide permisos de administrador y no limita la red.

## Consecuencias

- Una herramienta que guarda algo en la carpeta personal lo hace en una propia de ese proyecto: la primera vez baja otra vez sus librerías.
- Un conector que inicia sesión en el navegador necesita que la persona lo suelte.
- En Windows `.git` quedaba en solo lectura. Desde el 2026-12-25, por decisión de MiguelRumbo, la IA guarda en Git como en Linux; ganchos y configuración siguen cerrados ([cómo](../modulos/aislamiento.md#git-dentro-del-bloqueo)). La consola de Git no abre.
- **Codex** arma su propio encierro cuando consulta, y ese no cabe dentro de otro en Windows ni en un Ubuntu sin ajustar. Ahí entra solo en Sin freno. Se intentó que dejara el suyo y consultara cada comando, pero Codex ya no lo ofrece (0.180).
- **No es una máquina virtual.** Una falla del sistema operativo lo rompe. Lo que la IA lee se manda a su servicio, y lo que deja en el proyecto lo puede correr después la persona.
