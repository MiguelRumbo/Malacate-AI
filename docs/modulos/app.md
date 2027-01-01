# `app`: la ventana

- Estado: en construcción; probada con IAs simuladas
- Contrato: no ofrece ninguno; consume los de los demás módulos
- Decisiones: [ADR 0002](../adr/0002-rust-tauri-react.md), [ADR 0011](../adr/0011-dependencias-de-la-ventana.md), [ADR 0072](../adr/0072-rediseno-simple-con-imagen-y-vidrio.md)

## Propósito

Junta los módulos, abre la ventana y dibuja lo que pasa. No decide nada: cada comando llama a un solo servicio.

## Dónde está cada cosa

| Parte | Archivo |
|---|---|
| Unir los módulos concretos | `app/src-tauri/src/taller.rs` |
| Lo que la pantalla puede pedir | `app/src-tauri/src/comandos.rs` |
| Ventana, avisos y cierre | `app/src-tauri/src/main.rs` |
| Comprobar e instalar una versión nueva | `app/src-tauri/src/actualizar.rs` ([ADR 0038](../adr/0038-malacate-se-actualiza.md)) |
| Seguir sin la ventana, y el icono junto al reloj | `app/src-tauri/src/bandeja.rs` ([ADR 0058](../adr/0058-seguir-con-la-ventana-cerrada.md)) |
| IAs simuladas | `app/src-tauri/src/demo.rs` |
| Hablar con el motor desde la pantalla | `app/src/puente.ts`, el único que importa Tauri |
| Piezas, pantallas y textos | `app/src/ui/`, `app/src/modulos/` y los archivos sueltos de `app/src/`, `app/src/textos/es.ts` |

## Cómo funciona

1. Toma el candado de la carpeta de datos antes de abrir la base: una segunda app vencería los permisos de la primera.
2. Abre los módulos. Si algo falla, lo dice en un diálogo y se cierra sin cambiar nada.
3. Pasa cada `Aviso` a la pantalla por un único evento, `aviso`.
4. Con la X se esconde la ventana y todo sigue; vuelve desde el icono junto al reloj, al tocar un aviso o abriendo Malacate otra vez. «Salir» en el icono, o la X con ese ajuste apagado, la cierran del todo: si una IA trabaja, pregunta, detiene los turnos y espera a que terminen sus procesos. Si el sistema no enseña iconos, la X pregunta solo cuando hay algo en marcha.

## Pantallas

Cada una abre con una frase, el dato que manda, y tiene una sola acción principal. Lo demás está en «Más». El porqué está en el [ADR 0072](../adr/0072-rediseno-simple-con-imagen-y-vidrio.md) y las láminas en [`diseno/pantallas/`](../../diseno/pantallas/), de la 37 en adelante.

| Pantalla | Qué enseña | Archivos |
|---|---|---|
| Barra lateral | Buscar, Inicio con cuántas cosas esperan, los proyectos con sus hilos, «Tus IAs» con la que va más llena, y Ajustes. Docker y Bases de datos, solo si están prendidas. En una ventana angosta quedan los iconos | `Barra.tsx`, `modulos/proyectos/BarraProyectos.tsx`, `modulos/motores/MiniIas.tsx` |
| Inicio | Lo que espera a la persona, de todos los proyectos: permisos, que se responden ahí, hilos detenidos y los listos sin ver. Al lado, lo que trabaja solo y lo que sigue en la Agenda. Abajo, la caja de escribir | `modulos/inicio/Inicio.tsx`, `App.tsx` |
| Inicio: Agenda | La semana y cada programado con su interruptor, cómo le fue y cuánto puede gastar | `modulos/agenda/` |
| Proyecto: Conversación | Los turnos que quedaron atrás pliegan sus acciones; con más de ocho, un riel en miniatura para saltar. Nudo de relevo con el paquete, espera de cuota con «No esperar», propuestas y ayudantes. Lo que ocupa la conversación está junto a la caja | `modulos/hilos/`, `ui/Riel.tsx` |
| Proyecto: Trabajo | El mapa de los trabajos frente a lo publicado, los pull requests e issues, y lo que empieza después. En «Más», las copias a medias, la papelera y los repositorios. GitHub se consulta al entrar | `modulos/git/Trabajo.tsx`, `Mapa.tsx`, `Copias.tsx`, `modulos/github/EnGitHub.tsx` |
| Pull request | Si se puede juntar o qué le falta, sus comprobaciones, comentarios y la vigilancia | `modulos/github/PullRequest.tsx`, `Falta.tsx`, `modulos/agenda/Vigilar.tsx` |
| Proyecto: Contexto | Una sola lista con las decisiones, los archivos y las reglas de los archivos de IA; a la derecha, la elegida y lo que una IA propone guardar. Quién manda está en «Más» | `Contexto.tsx`, `modulos/contexto/`, `modulos/instrucciones/` |
| Proyecto: Equipo | Los oficios, qué IA hace cada uno, quién sigue si una se agota y los pipelines | `modulos/agentes/` |
| Equipo: Quién hace qué | Qué toca en cada nivel y de dónde sale, las reglas de la persona, el orden si una se agota y la pregunta de lo aprendido | `modulos/reparto/`, `modulos/motores/Relevo.tsx`, `modulos/aprendizaje/` |
| Equipo: Pipelines | Los guardados, sus pasos y los que corren | `modulos/pipelines/` |
| Ajustes del proyecto: Permisos | Hasta dónde alcanzan, cuándo preguntan, lo que siempre pregunta y las Excepciones. «Comprobar ahora» prueba el bloqueo en este equipo | `PermisosDelProyecto.tsx`, `Excepciones.tsx`, `modulos/permisos/`, `modulos/aislamiento/` |
| Ajustes del proyecto: Conectores y skills | Una fila por herramienta y una hebra por IA; el nudo dice que ya está lista. Lo que ya trae cada cuenta sale en la misma lista | `modulos/capacidades/` |
| Hilo | Conversación, Cambios, Vista previa y Terminal (Alt+1 a Alt+4); Alt+5 abre los detalles. Lo demás (cambiar nombre, archivar, deshacer el último turno, los detalles) está en una pestaña a la derecha que se pliega. El chat del proyecto enseña las caras de quienes trabajan. El escudo solo aparece si una IA trabaja sin bloqueo | `VistaHilo.tsx`, `ui/Lateral.tsx`, `ui/Abanico.tsx` |
| Hilo: Cambios | Los archivos y el que se lee, con notas por línea; o los pasos que contó la IA, con el antes y el después | `modulos/git/Cambios.tsx`, `ArchivosHilo.tsx` |
| Entregar | A dónde va: junto al proyecto, un pull request o solo guardarlo; antes enseña qué se publica | `Entregar.tsx` |
| Abrir hilo | Qué se quiere lograr y quién lo hace. Nombre, modo, dos IAs, una copia o un pipeline están en «Más opciones» | `modulos/hilos/AbrirHilo.tsx` |
| Comparar | Dos resultados sin decir de quién son. Ensayar una regla usa la misma pantalla | `modulos/comparaciones/` |
| Tus IAs | Cuánto lleva cada una y cuándo vuelve; a la derecha, los tokens del periodo. Pulsar una abre su detalle | `TusIas.tsx`, `modulos/motores/` |
| Tus IAs: En qué se fue | El detalle del consumo por hilo, modelo, día, skill o conector, con sus filtros | `modulos/consumo/` |
| Tus IAs: Instalar una IA | Los comandos oficiales, para copiar. Malacate no corre ninguno | `modulos/motores/GuiaCli.tsx` |
| Ajustes: General | El fondo, los colores, los avisos y seguir con la ventana cerrada. En «Avanzado», cuánto trabajo a la vez, el vidrio, que el chat cuente cada hilo y el tope del mes | `modulos/ajustes/General.tsx` |
| Ajustes: Herramientas | Todo lo que se prende y se apaga, cada cosa una sola vez | `modulos/ajustes/Herramientas.tsx` |
| Ajustes: Contraseñas | El banco | `modulos/credenciales/` |
| Ajustes: Datos y versión | Actualizar, los respaldos, qué se guarda del consumo y los créditos | `modulos/ajustes/Datos.tsx` |
| Buscar | Con Ctrl+K. Los nombres salen al instante; lo que se dijo, al dejar de escribir. En una terminal, Ctrl+K es de la terminal | `modulos/hilos/Buscar.tsx` |
| Docker, Bases de datos | Contenedores e imágenes; conexiones, tablas y consultas. La lista de contenedores se relee cada 4 segundos, solo a la vista | `modulos/docker/`, `modulos/bases/` |
| Avisos | Un hilo listo, 6 segundos, cuando no se está viendo. Si son varios se apilan, hasta 3 a la vista; se quitan deslizándolos o con la X. Con Malacate detrás, un aviso del sistema que al tocarlo trae la ventana ([ADR 0052](../adr/0052-avisos-del-sistema.md)) | `modulos/hilos/AvisoListo.tsx`, `app/src-tauri/src/notificar.rs` |

Una pantalla que junta varios módulos vive en `app/src/`, fuera de `modulos/`: un módulo no usa a otro.

### Dónde quedó lo de antes

Las guías y los ADR anteriores al 2027-01-01 nombran las pantallas de la 0.4.0.

| Antes | Ahora |
|---|---|
| Te necesita, En marcha, Agenda | Inicio |
| Motores | Tus IAs. Qué IAs usa un proyecto y en qué orden siguen: Equipo, Quién hace qué |
| Consumo | Tus IAs, En qué se fue |
| GitHub | Trabajo |
| Contexto: Archivos, Memoria. Equipo: Archivos de IA | Contexto |
| Equipo: Agentes, Reparto, Aprendizaje | Equipo, y Quién hace qué |
| Equipo: Integraciones; Conectores y skills en la barra | Ajustes del proyecto, Conectores y skills |
| Ajustes del proyecto: Aislamiento y Permisos | Ajustes del proyecto, Permisos |
| Extensiones, y los interruptores de Ajustes generales | Ajustes, Herramientas |
| Panel de la derecha: Cambios, Navegador, Terminal | Partes del hilo |
| Panel de la derecha: Detalles | La pestaña del hilo |
| Nube | Se retiró |

## La imagen y el vidrio

- `ui/fondos.ts` elige la imagen según el fondo, la hora y si los colores son claros u oscuros. `ui/hora.ts` dice qué hora toca; se revisa cada minuto.
- Cada imagen viaja dos veces: nítida, y chica ya desenfocada. Las tarjetas enseñan la segunda con `background-attachment: fixed`. Por eso ningún antepasado de una tarjeta puede llevar `transform`, `filter` ni `will-change`.
- `ui/useLento.ts` mide los cuadros al desplazarse y apaga el vidrio si el equipo no alcanza 25 por segundo.
- Para cambiar o agregar un fondo: pon sus cuatro horas en una carpeta, como `sierra-dia.png`, de 2560 de ancho o más, y corre `python3 diseno/fondos.py CARPETA`. Recorta a 16:10, guarda hasta 3840 de ancho, hace las versiones chicas y desenfocadas, e imprime los renglones de `ui/fondos.ts`. Uno nuevo pide además un valor en `Fondo` (`contratos/src/ajustes.rs`) y su nombre en los textos.

## Movimiento

Qué se mueve y cuánto tarda está en el [sistema visual](../../.interface-design/system.md#movimiento).

| Archivo | Qué hace |
|---|---|
| `ui/movimiento.ts` | `seMueve` (respeta «reducir movimiento»), los tiempos y la cortina de claro a oscuro |
| `ui/Cifras.tsx` | Las cifras que ruedan y el título que se aclara. Un lector de pantalla recibe solo el texto final |
| `ui/Pliega.tsx` | Cierra el hueco de lo que se quita. Sus hijos directos son elementos con `key` |
| `ui/levantar.ts`, `ui/Asa.tsx` | Arrastrar un renglón marcado con `data-mueve` |

Toda animación va dentro de `@media (prefers-reduced-motion: no-preference)` o pregunta a `seMueve`; `reglas.test.ts` lo revisa.

## Ayudantes

Un hilo con `padre` no sale en la barra ni como copia retomable en Trabajo (se ve como «Ayudante de …» con su botón para abrirlo). Sí cuenta en Inicio y en el estado del proyecto. El chat principal es el que no tiene copia **ni** padre (`esPrincipal`): un ayudante en Plan puede no tener copia propia.

La tarjeta de propuesta y la línea de ayudante reciben lo que necesitan por contexto (`modulos/hilos/trato.ts`), para no volver a dibujar los turnos. El puente usa `abrir_propuesta` y `ensayar_reparto`. La pantalla espera un aviso `Hilo` por cada ayudante nuevo y un evento `PropuestaAbierta` al abrir una propuesta.

## Consumo

- La pantalla no calcula dinero: enseña `equivalente` y `ahorro_cache` del informe. Sí suma los cuatro tipos de token y saca porcentajes.
- «Equivalente por API» va siempre con «No es lo que pagaste». Sin turnos con precio dice «Sin precio»; sin turnos que informen tokens, «Sin dato».
- Los periodos empiezan a medianoche de este equipo. Cada respuesta se guarda con su filtro: una vieja no se enseña.
- El orden de las IAs es fijo. El detalle se puede ordenar por columna; lo que no se sabe queda al final.
- «Conectores y skills» (RF-88) pide `usos` solo al abrirse. Cada clase es una sección de la lista `CLASES` de `Usos.tsx`; ahí cabe la cuenta de lecturas de los archivos de IA cuando exista.
- No hay, porque el contrato no los da: número de tareas, barras por día e IA, línea de tiempo con relevos, mapa de días por horas, medianas, sesiones ni trabajo corregido. Tampoco el consumo dentro del hilo.
- El contrato no separa «la IA no informa este dato» de cero: la caché escrita que una IA no da se ve como 0.

## Límites de la pantalla

- Solo puede escuchar avisos y llamar a los comandos de la lista. No tiene permisos de archivos ni diálogos. La terminal de la persona es la única forma de ejecutar algo y se apaga en Ajustes ([ADR 0029](../adr/0029-terminal-propia-y-medidores.md)).
- `registrar_proyecto` no recibe una ruta: usa la carpeta que la persona eligió en el diálogo del sistema.
- La política de contenido no admite nada de internet ni código en línea. La ventana no navega a otra página ni abre otras.

## Cómo probarlo

`npm --prefix app test` y `npm --prefix app run tipos`. Sin Tauri, `npm --prefix app run dev` abre la pantalla con datos inventados; `?escena=` y el nombre de una escena de `puente.ts` (`inicio`, `hilo`, `permiso`, `relevo`, `espera`, `vacio`…) elige qué enseña.

La ventana real:

```bash
npm --prefix app ci --ignore-scripts && npm --prefix app run build
MALACATE_SIMULADO=1 cargo run -p malacate
```

Con `MALACATE_DATOS=<ruta completa>` guarda y lee sus datos ahí, en cualquier sistema; si la ruta no está completa, no abre. Las copias de los hilos siguen en `~/Malacate`.

Con `MALACATE_SIMULADO=1` las IAs son de mentira, no gastan cuota y los datos van aparte. Un mensaje con «cambia», dentro de un hilo aparte, escribe `malacate-demo.md` en su copia para probar Cambios (en tu carpeta nunca escribe); con «publica», pide permiso; con «comando», uno que se puede permitir siempre; con «largo», «cuota», «espera» o «falla» se prueban Detener, un límite de una hora, uno de 12 segundos y el error. GitHub también es inventado: se puede publicar, comentar y juntar sin que nada salga del equipo; lo que se guarda en Git sí queda en la copia del hilo.

### Manejar la ventana real sin manos

Para comprobar un corte sin gastar cuota, en Linux:

1. Datos aparte: `MALACATE_DATOS=<carpeta temporal>`, y `HOME=<otra>` si vas a abrir hilos: sus copias van a `~/Malacate`. El diálogo de carpetas es del sistema; para saltarlo, agrega una fila a `proyectos` en la base simulada con la app cerrada.
2. Abre con `WEBKIT_INSPECTOR_HTTP_SERVER=127.0.0.1:9321` (solo en compilaciones de desarrollo) y conéctate a `/socket/1/1/WebPage`. Los mensajes van dentro de `Target.sendMessageToTarget`; `Runtime.evaluate` escribe y pulsa, `Page.snapshotRect` toma la foto.
3. Para el cierre a la mitad, mata el proceso durante una respuesta «larga» y vuelve a abrir.
4. Una lista numerada no trae sus números en `innerText`: cuenta los `li`.

## Pendientes y riesgos

- Comprobada solo en Linux.
- «Lo de las IAs» reconoce los comandos de Claude y Codex por cómo los nombran. Con Antigravity no se ha visto ninguno real.
- Lo que se cambia en una propuesta sin abrirla se pierde al salir de la conversación.
- Agentes busca el motivo en los últimos 500 eventos de quien pidió el ayudante.
- El instalador `.deb` está configurado, pero no se ha probado.
- Los instaladores llevan la licencia y las de terceros ([ADR 0047](../adr/0047-licencia.md)). El de Windows la muestra antes de instalar. Falta verlo en un instalador hecho con este cambio.
