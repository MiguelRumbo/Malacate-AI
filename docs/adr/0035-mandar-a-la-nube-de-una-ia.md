# 0035: Mandar un trabajo a la nube de una IA

- Estado: reemplazado por el [0072](0072-rediseno-simple-con-imagen-y-vidrio.md), que la retiró
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] que exista, y que un proyecto del trabajo nunca salga; [Claude→MiguelRumbo] las reglas de abajo
- Afecta a: nube 0.1.0 (nuevo), terminal 0.2.0, git, github, ajustes 0.12.0, avisos 0.9.0, app

## Contexto y problema

Claude y Codex pueden trabajar en los servidores de su empresa aunque este equipo esté apagado. Eso sube código, y lo que cada CLI deja hacer desde fuera es poco y cambia seguido: [qué se encontró](../investigacion/2026-12-24-sesiones-de-nube.md).

La que más pesa: al mandar una tarea, la CLI de Claude puede subir la carpeta donde corre **con todo su historial y los cambios sin guardar**, si no logra llegar al repositorio por GitHub.

## Decisión

1. **Viene apagada**, y además cada proyecto dice qué IA puede recibirlo. Sin los dos permisos no sale nada.
2. **Solo va lo que ya está en GitHub.** La rama del hilo debe estar publicada con el mismo commit que la persona vio. Si algo cambió en medio, se vuelve a enseñar.
3. **La CLI corre en una copia suelta** que solo tiene esa rama. Si decide subir la carpeta, no hay en ella otras ramas, cambios sin guardar ni lo que el hilo tenga aparte. La copia se borra al terminar.
4. **Corre en la terminal del hilo, a la vista.** Puede pedir algo o fallar, y Malacate no lo interpreta. No la opera ninguna IA.
5. **El encargo es un solo argumento.** Ninguna consola lo lee, y no puede volverse una opción ni una sesión que ya existe.
6. **Se guarda dónde verlo**, y solo si es una dirección de `claude.ai/code/` o `chatgpt.com/codex/`. El encargo se guarda con los secretos tapados.
7. **Volver es por GitHub:** la IA abre un pull request y Malacate lo pasa a un hilo. Es igual para las dos y no depende de lo que cada CLI sepa traer.
8. **Antigravity queda fuera:** su agente remoto solo se maneja desde su pantalla y no usa la carpeta.

## Opciones consideradas

- **Listar las sesiones y su avance:** ninguna de las dos CLI lo ofrece hoy. Leer sus páginas o servidores internos pediría sus claves.
- **Traer con `claude --teleport`:** cambia la rama de la carpeta y abre su propia pantalla. Solo serviría para una.
- **Correrla en la copia del hilo:** es donde están los cambios sin guardar.
- **Mandarlo sin enseñar la terminal:** la primera vez puede pedir entrar o elegir un entorno, y nadie lo vería.

## Consecuencias

- Hace falta GitHub: un proyecto sin él no puede usar la nube.
- La copia suelta baja la rama de este mismo equipo, así que manda rápido, pero ocupa disco mientras corre.
- Malacate no sabe si terminó. Lo dice la página de esa IA o el pull request.
- Lo que hace la IA allá no pasa por los permisos de Malacate.
