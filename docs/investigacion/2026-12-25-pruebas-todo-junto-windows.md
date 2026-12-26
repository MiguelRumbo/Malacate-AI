# Pruebas de `prueba/todo-junto` en Windows 11

Rama `fb836a5`, Windows 11 26H2 (26300.10075), i9-14900KF, una pantalla, Docker Desktop 29.10.2. IAs simuladas, y Claude y Codex reales donde se dice. [Plan](../planes/2026-12-25-pruebas-todo-junto-windows.md). Durante las pruebas no se corrigió nada; [después, sí](#qué-se-corrigió).

## Fallas de Malacate

| # | Qué pasa | Pasos | Se esperaba | Salió | Gravedad |
|---|---|---|---|---|---|
| F1 | Leer registros y ejecutar en un contenedor tardan 2 s de más, siempre | Docker, elegir contenedor, ver registros o correr `ls /` | ~0.1 s, como `docker exec` (87 ms) | 2.06 y 2.09 s | Media |
| F2 | Con `localhost`, cada consulta a una base tarda 2 s de más | Conexión a PostgreSQL en `localhost`, `select 1` | ~0.05 s, como con `127.0.0.1` | 2.07 s. La app propone `localhost` | Media |
| F3 | Base apagada: aviso técnico y medio en inglés, y la conexión sigue como «Abierta» | Conectar, detener la base, consultar | Aviso claro de que está apagada | `error communicating with database: No se puede establecer una conexión… (os error 10061)` | Baja |
| F4 | Extensión apagada: en la conversación sale el nombre interno | Apagar Docker y pedir `docker prueba-malacate registros` | «Docker está apagado» | `malacate/extension_docker_registros`, Falló, Sin respuesta | Baja |
| F5 | «Abierto» dice que Antigravity sigue encerrada; en Windows la misma pantalla dice que no se puede | Ajustes, Aislamiento | Que coincidan | Se contradicen | Baja |

Causa de F1: en `crates/nucleo/src/programas.rs:38`, con `juntas` el lado de escritura del tubo de errores no se suelta hasta que acaba la función; el lector nunca termina y se agota la espera de 2 s. No es solo de Windows.

Causa probable de F2: la base escucha en `127.0.0.1` y `localhost` prueba primero `::1`, que Windows tarda unos 2 s en dar por rechazado.

## Pruebas automáticas

Código: 660 pasan, 27 fallan, 13 ignoradas. Pantalla: 286 de 286. Las 27 no son nuevas de esta rama.

## Tiempos, versión final

| Qué | Tiempo |
|---|---|
| Abrir la app | 0.27 s (1.5 s la primera vez) |
| Cambiar de pantalla | 1 a 13 ms; Docker, 188 ms |
| Órdenes internas | 1 a 2 ms |
| Tecla a pantalla | 1 ms |
| Respuesta larga | 6 ms por cuadro, ninguno de más de 8 ms |
| Conversación de 5,000 mensajes | 21 a 24 ms |
| Memoria y procesador en reposo | 258 MB (10 de la app, el resto de WebView2); 0.1 % de un núcleo |
| Uso de Docker (`docker stats`) | 2.0 s; Docker solo tarda 1.8 s |
| Programa | 34 MB |

## Esta PC, no Malacate

`rustc` se cae (`0xc0000005`) al compilar en modo final `mxc-sdk`, `tokio` o `windows`, con Rust 1.100.1 y 1.98.1. Solo con los núcleos eficientes compiló 3 de 3 veces; solo con los rápidos, 1 de 2. GitHub compila lo mismo sin problema. Apunta al procesador; no está demostrado.

## Falta

MySQL y MariaDB, porque hay que descargar sus imágenes. No se puede aquí: Wayland, DynamoDB y Antigravity. Varias pantallas no se probó.

## Segunda parte: mouse, Docker cerrado e IAs reales

Pasó: Docker cerrado y vuelto a abrir; prestar una ventana, escribir en ella, preguntar antes de borrar, «Tomar el control», «Quitar permiso» y cerrar la ventana a la mitad; no ofrecer terminales. Con el Claude real, las tres salidas del bloqueo fallaron como debían: leer y escribir fuera del proyecto y usar Docker (la lectura la rechazó la herramienta de Claude, no Windows, así que demuestra menos). Claude y Codex corrieron a la vez en dos hilos. Mensajes gastados: 2 de 15.

| # | Qué pasa | Salió | Gravedad |
|---|---|---|---|
| F6 | Mover el mouse casi nunca toma el control | Solo cuenta si se mueve justo durante un paso. Con 3 s de movimiento la IA esperó y siguió (`raton_libre`, en `escritorio/src/ia.rs`) | Media |
| F7 | El conector de Blender no abre en Protegido en Windows | Siguiendo la guía: `uv` no puede crear su enlace (`os error 5`). Con un Python fijo: «No contestó en 2 minutos». Fuera del bloqueo contesta en 2.3 s. El permiso de puerto en Windows pasa por un proxy web y Blender usa una conexión directa | Alta |
| F8 | Claude en Windows usa PowerShell y Malacate no lo reconoce | Pregunta en cada comando, la tarjeta solo dice «PowerShell» sin enseñar el comando, y no se puede recordar | Alta |
| F9 | Codex no puede leer ni escribir en Auto | `elevated Windows sandbox requires effective :root read access`, con `sandbox = "elevated"` en su configuración. Lo que Malacate le manda es igual en `main` | Alta |
| F10 | Codex en Windows también pregunta por cada lectura | «No se pudo comprobar qué hace este comando»: lo manda con `powershell.exe -Command` | Media |
| F11 | Dentro del bloqueo, los comandos de PowerShell que salen bien dicen `Exit code 5` | `git status` devuelve su resultado y aun así cuenta como falla | Media |
| F12 | El bloqueo deja una carpeta `Microsoft/` en la copia del hilo | Es la caché de PowerShell; aparece en `git status` | Baja |

## Tercera parte: Blender y la landing

Con permiso de MiguelRumbo, el conector de Blender salió del bloqueo y Codex pasó a Sin freno, solo en los datos de prueba. Mensajes gastados en total: 6 de 15.

- Claude modeló la tarjeta y las monedas con 58 llamadas al conector. Consumo contó las mismas 58, con sus tokens, y los 6 turnos.
- Codex no pudo usar el conector (F13). Escribió el guion de la bóveda y la página; quien probaba leyó el guion y lo corrió en el mismo Blender mientras Claude trabajaba en su escena. No se estorbaron.
- La landing está en `Banco-Simulado/inicio.html`. Los objetos 3D son 48 imágenes por objeto que cambian con el desplazamiento, sin librerías: 3.4 MB en total.
- La página se revisó en el navegador integrado a 1280 y 375 px, y sin imágenes. No se probó con «menos movimiento» encendido ni en un celular real.

| # | Qué pasa | Salió | Gravedad |
|---|---|---|---|
| F13 | Codex encerrado en Windows se queda sin conectores, ayudantes ni préstamos | El puente sale por `MALACATE_SALIDA` (`delegacion/src/puente.rs`), y Codex no pasa esa variable a los servidores MCP que abre. Comprobado con un servidor de mentira, sin gastar cuota: la recibe vacía | Alta |

## Permisos: cómo está hoy y la idea de dos capas

Pedido de [MiguelRumbo]: primero los permisos propios de cada IA y encima un filtro de Malacate.

| IA | Modos propios | Qué usa Malacate en Auto | En Sin freno |
|---|---|---|---|
| ChatGPT (visto en su app) | Solicitar aprobación, Aprobar por mí, Acceso completo | «Preguntar cuando haga falta» con un perfil propio más cerrado | Sin preguntas y sin su encierro |
| Claude (visto en `claude --help`) | `plan`, `manual`, `acceptEdits`, `auto`, `dontAsk`, `bypassPermissions` | `manual`, y obliga a consultar cada herramienta | `bypassPermissions` |

Hoy la primera capa casi no se usa: Malacate apaga el criterio propio de cada IA y decide todo con su lista de comandos conocidos. Por eso en Windows pregunta tanto (F8 y F10). En Sin freno pasa al revés: su lista fija también se apaga.

El filtro sobre cada IA se comprobó después: [detalle](2026-12-25-filtro-sobre-cada-ia.md) y [plan](../planes/2026-12-25-permisos-en-dos-capas.md).

## Qué se corrigió

MiguelRumbo pidió arreglar todo. Comprobado sin gastar cuota.

| # | Cómo quedó |
|---|---|
| F1 | Corregido: el tubo se suelta a tiempo |
| F2 | Corregido: si la base contesta en `127.0.0.1`, se va directo. Con el certificado comprobado no, porque ahí importa el nombre |
| F3 | El aviso ya es claro. Sigue «Abierta» a propósito: significa que Malacate tiene su contraseña a la mano, y al encender la base se vuelve a consultar sin escribirla |
| F4 | Dice «Docker, que está apagado» |
| F5 | Los dos textos coinciden |
| F6 | Un segundo de mover el mouse basta para tomar el control |
| F7 | **No tiene arreglo dentro del bloqueo:** Windows no deja que un programa encerrado se conecte directo a Blender. Ahora el error dice cómo dejarlo fuera, y la guía también |
| F8, F9, F10 | Corregidos con los [permisos en dos capas](../adr/0045-permisos-en-dos-capas.md) |
| F11 | El 5 no es el resultado del comando: `cmd` se cae al terminar dentro del bloqueo. La IA lo sabe y ya no cuenta como falla. No se puede saber si el comando terminó bien |
| F12 | Corregido: la caché va a la carpeta propia de la IA |
| F13 | Corregido: Codex recibe conectores y ayudantes por una dirección web local |
