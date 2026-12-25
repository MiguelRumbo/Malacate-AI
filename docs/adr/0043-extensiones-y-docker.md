# 0043: Extensiones que se prenden y se apagan, y Docker con su programa

- Estado: propuesto
- Fecha: 2026-12-25
- Decisores: [MiguelRumbo] un apartado para prender y apagar módulos, y administrar Docker desde Malacate; [Claude→MiguelRumbo] cómo
- Afecta a: extensiones 0.1.0 y docker 0.1.0 (nuevos), permisos 0.12.0, hilos, nucleo, app

## Contexto y problema

MiguelRumbo quiere sumar herramientas a Malacate como en un editor de código, y que cada una se pueda apagar. La primera es Docker. Una herramienta así sirve a la persona, y también a una IA si la persona quiere, pero puede borrar cosas que no se recuperan.

## Decisión

1. **Una extensión es un módulo de Malacate**, compilado con la app. No se baja código de otros.
2. **Vienen apagadas.** Lo comprueba el propio módulo en cada llamada, no solo la pantalla. Apagarla detiene lo que tenía abierto.
3. **Agregar otra son cuatro cosas:** su nombre en `Extension`, su módulo, cómo se ofrece a las IAs (`Suplemento`, opcional) y su pantalla.
4. **Nada llega a una IA hasta que la persona lo presta**, contenedor por contenedor: *nada*, *solo leer*, o *leer y pedir cambios*.
5. **Leer pasa en Auto; cambiar siempre pregunta**, también en Sin freno, y no se puede permitir «para siempre». En Plan se niega. Es más estricto que lo demás a propósito: lo que se rompe está fuera del proyecto y Git no lo recupera.
6. **Docker se usa con su programa oficial**, como `gh` ([ADR 0020](0020-github-con-el-programa-oficial.md)). Así respeta su contexto y su sesión, y no hace falta una librería.
7. **Malacate no crea contenedores ni borra volúmenes.** Un contenedor nuevo puede montar todo el disco, y un volumen borrado no vuelve.

## Opciones consideradas

- **Extensiones que se bajan, como las de VS Code:** correrían código ajeno dentro de Malacate. Haría falta encerrarlo y firmarlo primero.
- **Guardar los interruptores en Ajustes:** cada extensión nueva cambiaría ese contrato.
- **Una librería de Docker para Rust (`bollard`):** hay que resolver aparte los contextos, Docker Desktop y los equipos remotos.
- **Un conector MCP de Docker:** ya se puede agregar en Conectores, pero no da pantalla a la persona y corre con todos sus permisos.

## Consecuencias

- Hace falta tener `docker` instalado. En Windows, Docker Desktop.
- **Quien puede ejecutar dentro de un contenedor puede hacer lo que ese contenedor pueda**, también tocar carpetas que tenga montadas. Por eso cada comando de una IA se pregunta.
- Lo que una IA lee de un registro llega a su empresa. La pantalla lo dice antes de prestar.
