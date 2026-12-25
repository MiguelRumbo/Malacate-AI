# 0020: GitHub con el programa oficial

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] seguir con la etapa 3; [Claude→MiguelRumbo] cómo se habla con GitHub y qué se confirma
- Afecta a: github 0.1.0, git 0.6.0, ajustes 0.5.0, app

## Contexto y problema

Revisar y publicar pide hablar con GitHub en nombre de la persona. Guardar su clave en Malacate rompería RNF-02, y publicar es lo único de la app que no se puede deshacer del todo.

## Decisión

1. **Se usa `gh`, el programa oficial, con la sesión que la persona ya inició.** Malacate no lee, no pide ni guarda la clave. Al subir una rama, `gh` se la contesta directamente a Git.
2. **El repositorio sale de la dirección de `origin`,** y solo se entiende la de github.com. `gh` corre fuera del proyecto, sin variables heredadas que lo desvíen, con 45 segundos y 16 MB como tope.
3. **Se publica desde un repositorio prestado y vacío** que toma los objetos de la copia: ni sus ganchos ni su configuración participan. Nunca se fuerza, y nunca se sube a la rama principal.
4. **Primero se ve, después sale.** La pantalla dice a dónde va, quién lo verá, qué commits, qué archivos y cuáles parecen llevar una contraseña. Lo que se publica es ese commit exacto; si cambió algo, no sale nada.
5. **Solo se publica lo guardado en Git.** Guardar es un paso aparte, a nombre de la persona y sin correr ganchos.
6. **Unir pide dos pulsaciones y el commit que se vio** (`--match-head-commit`). Solo se ofrece si el veredicto es «se puede unir».
7. **El veredicto es una función sin efectos.** Una comprobación omitida no detiene, porque GitHub tampoco la detiene, pero siempre se dice que no se ejecutó.
8. **Nada se consulta solo.** Se lee al abrir la pantalla, al elegir algo y con el botón de volver a leer.
9. **Lo que se escribe en GitHub es dato.** Al pasarlo a un hilo va en una cerca que su texto no puede cerrar, y queda en la caja para que la persona lo lea antes de enviarlo.

## Opciones consideradas

- **La API de GitHub con una clave propia:** obliga a guardar un secreto y a registrar la app.
- **`git push` desde la copia:** correría sus ganchos y obedecería una configuración que una IA pudo cambiar.
- **Un aviso en cada comentario:** el botón ya dice «Publicar comentario» y a un lado quién lo verá.

## Consecuencias

- Hace falta instalar `gh` e iniciar sesión. La pantalla lo dice.
- GitHub Enterprise y otros servidores quedan fuera por ahora.
- Un proyecto con Git LFS o filtros no se guarda desde Malacate: se dice y no se toca nada.
