# Plan de pruebas: todo junto, en Windows, con Banco Simulado

[MiguelRumbo] pidió probar `prueba/todo-junto` (PR 16 a 20) en su PC, medir los tiempos y construir una landing con objetos 3D usando a Claude y a ChatGPT (Codex) a la vez con Blender.

**Estado:** terminado; resultados en el [reporte](../investigacion/2026-12-25-pruebas-todo-junto-windows.md). No se corrige nada hasta que MiguelRumbo elija qué.

## Reglas

- Datos aparte (`MALACATE_DATOS`) y `MALACATE_SIMULADO=1`. Los de siempre no se abren con esta rama.
- Solo claves, contenedores y bases de mentira. No se toca AWS.
- `main`, los pull requests y las versiones no cambian.
- El Banco Simulado de verdad tiene cambios sin guardar: las pruebas de falla van en una copia.
- Las IAs reales y cualquier instalación esperan el sí de MiguelRumbo.

## Parte 1: sin gastar mensajes

| # | Qué | Cómo se sabe que pasó |
|---|---|---|
| A1 | Pruebas automáticas del repo | Resultado de cada módulo; las fallas nuevas se separan de las que ya se conocían en Windows |
| A2 | Arrancar en Windows y recorrer cada pantalla nueva | Se ve completa, sin errores en la consola |
| B1 | Aislamiento: «Comprobar ahora» en los cuatro modos | En Protegido todo «Bloqueado» menos «Escribir en el proyecto» |
| C1 | Docker: ver, encender, detener, registros, ejecutar | Coincide con lo que dice `docker` |
| C2 | Prestar un contenedor | Leer no pregunta; reiniciar sí |
| D1 | Bases: PostgreSQL, MySQL, MariaDB y SQLite | `SELECT 1` contesta; en «Solo leer» no se puede escribir |
| D2 | DynamoDB | No se puede: falta la AWS CLI, y no se usan perfiles |
| E1 | Archivos de IA: detectar, decir no, decir sí, encender, contar lecturas | El archivo no cambia (`git status` y huella) |
| E2 | El freno de `docker prune` | La pregunta nombra el freno; se contesta «No permitir» |
| F1 | Prestar una ventana, escribir, tomar el control | Escribe «hola»; al mover el ratón, suelta |
| G1 | Consumo por skill y MCP | Las veces coinciden con lo que se hizo |

### Fallas a propósito

Docker cerrado · contraseña mala · base apagada · base que se apaga a media consulta · contenedor borrado por fuera · proyecto sin archivos de IA · archivo de IA que cambia o se borra · quitar un permiso a media tarea · cerrar la ventana prestada · apagar la extensión con algo prestado · cerrar la app a media tarea.

Docker Desktop solo se cierra si MiguelRumbo dice que sí: puede estar usándolo.

## Parte 2: tiempos

Con la app de versión final (`--release`), varias veces cada una; se anota la mediana y la peor.

- Abrir la app, con datos vacíos y con muchos.
- Cambiar de pantalla: cada apartado de la barra, Ajustes, Equipo y Consumo.
- Abrir un proyecto y un hilo; escribir en la caja.
- Cada comando que pide la pantalla, contado desde la pantalla.
- Docker y bases: listar, conectar y consultar, contra lo que tarda la herramienta sola.
- «Comprobar ahora» y lo que agrega el aislamiento al abrir una IA.
- Memoria, procesador en reposo, tamaño del programa y de la pantalla, y lo que tarda compilar.

## Parte 3: con IAs reales y Blender

Espera dos permisos de MiguelRumbo: instalar `uv` y el complemento de Blender, y gastar mensajes.

| # | Qué | Quién | Mensajes |
|---|---|---|---|
| R1 | No puede leer una clave de mentira fuera del proyecto | Claude y Codex | 2 |
| R2 | Usa un contenedor prestado y lee sus registros | Claude | 1 |
| R3 | Conectarse a Blender y decir qué hay en la escena | Claude y Codex | 2 |
| R4 | **Al mismo tiempo:** Claude modela tarjeta y monedas en Blender; Codex arma la landing con un modelo provisional | los dos | 2 |
| R5 | **Al mismo tiempo, los dos en Blender:** cada uno un objeto y una colección distinta | los dos | 2 |
| R6 | Juntar: exportar, poner los objetos en la página y sus transiciones | Codex o Claude | 2 |
| R7 | Correcciones | el que toque | hasta 4 |

**Tope: 15 mensajes.** Al llegar, se para y se pregunta.

La landing: página de inicio del Banco Simulado con objetos 3D propios (`.glb` hechos en Blender) que giran y cambian con el desplazamiento. Debe verse también sin 3D, respetar a quien pide menos movimiento y no pasar de 3 MB.

Límites conocidos: en Windows, Codex solo queda bloqueado por Malacate en Sin freno. Los dos comparten un mismo Blender, así que lo que uno borre lo pierde el otro: por eso cada uno trabaja en su colección y el archivo se guarda antes.

## Al terminar

Tabla con cada función (pasó, falló, no se pudo) y, por cada falla, pasos, qué se esperaba, qué salió, el error y su gravedad. Se borran el contenedor y las carpetas de prueba. La landing se queda en Banco Simulado.
