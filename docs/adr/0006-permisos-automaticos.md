# 0006: Permisos automáticos con freno propio

- Estado: aceptado en lo general; falta comprobar el freno en cada CLI (etapa 0)
- Fecha: 2026-12-23
- Decisores: [MiguelRumbo] automático por defecto; [Claude→MiguelRumbo] lista de frenos
- Afecta a: permisos, motores, hilos

## Contexto y problema

El borrador pedía permiso ante toda acción sin regla. MiguelRumbo pidió lo contrario: que cada IA trabaje en automático y solo se detenga lo peligroso. Las tres CLIs tienen un modo así, pero ninguna garantiza que siempre pregunte antes de publicar o borrar.

## Opciones consideradas

1. Usar solo el modo automático de cada CLI.
2. Usar ese modo y agregar un freno de Malacate, igual para todas.
3. Saltar todos los permisos y confiar en el worktree.

## Decisión

La 2. Hay cuatro modos con el mismo nombre en toda la app: **Plan, Preguntar, Auto y Sin freno**. Auto es el inicial. Cada adaptador lo traduce a su CLI. Sin freno se enciende desde Ajustes, por proyecto y con aviso.

En Auto, estas acciones **siempre se detienen y preguntan**, sin opción de «recordar»:

- Publicar: `push`, pull request, despliegue o envío de mensajes.
- Borrar algo que no se pueda recuperar, o reescribir la historia de Git.
- Tocar archivos fuera de la copia del hilo.
- Usar permisos de administrador o cambiar el sistema.
- Leer credenciales.
- Gastar dinero.
- Cambiar sus propios permisos.

Lo demás sigue sin preguntar: leer, editar en su copia, probar e instalar librerías del proyecto. Todo queda registrado. La persona puede agregar frenos o permitir comandos concretos que no estén en la lista.

Si una CLI no permite interceptar una de esas acciones, la app lo dice y no ofrece Auto con ese motor hasta resolverlo.

## Consecuencias

### Positivas

- La persona solo ve lo que importa.
- El relevo no cambia el nivel de permiso.

### Negativas

- El freno depende de lo que cada CLI deje interceptar. Falta comprobarlo con acciones reales.
- En Codex, Preguntar no consulta cada comando.
- Instalar librerías sin preguntar acepta cierto riesgo. Se puede cambiar por proyecto.

## Enlaces

- [Módulo permisos](../modulos/permisos.md)
- [Capacidades de cada CLI](../investigacion/capacidades-cli.md)
