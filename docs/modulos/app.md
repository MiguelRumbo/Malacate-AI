# `app`: la ventana

- Estado: en construcción; etapa 2 completa, probada con IAs simuladas
- Contrato: no ofrece ninguno; consume los de los demás módulos
- Decisiones: [ADR 0002](../adr/0002-rust-tauri-react.md), [ADR 0011](../adr/0011-dependencias-de-la-ventana.md)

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
| Piezas, pantallas y textos | `app/src/ui/`, `app/src/modulos/`, `app/src/textos/es.ts` |

## Cómo funciona

1. Toma el candado de la carpeta de datos antes de abrir la base: una segunda app vencería los permisos de la primera.
2. Abre los módulos. Si algo falla, lo dice en un diálogo y se cierra sin cambiar nada.
3. Pasa cada `Aviso` a la pantalla por un único evento, `aviso`.
4. Con la X se esconde la ventana y todo sigue; vuelve desde el icono junto al reloj, al tocar un aviso o abriendo Malacate otra vez. «Salir» en el icono, o la X con ese ajuste apagado, la cierran del todo: si una IA trabaja, pregunta, detiene los turnos y espera a que terminen sus procesos. Si el sistema no enseña iconos, la X pregunta solo cuando hay algo en marcha.

## Pantallas

| Pantalla o pieza | Qué enseña | Archivos |
|---|---|---|
| Barra lateral | Cada IA se abre y se pliega, y la lista entera también; se recuerda en este equipo. Plegada, la ventana más cerca de acabarse. Abierta, hasta dos de un solo grupo de cuota: el que la detiene, el general o el más usado. OpenCode, lo que lleva en el mes o «Tu tope». Sin dato: «No disponible»; con el reinicio ya pasado: «falta leerlo» | `modulos/motores/ListaMotores.tsx`, `Medidor.tsx`, `cuotas.ts`, `gasto.ts` |
| Motores | Todas las ventanas, antigüedad del dato, «Actualizar», el tope de OpenCode (`Tope.tsx`), y el panel «Relevo» del proyecto | `modulos/motores/Motores.tsx`, `Relevo.tsx` |
| Conversación | Los turnos que quedaron atrás pliegan sus acciones («Trabajó 13 min, cambió 4 archivos…»); con más de ocho, un riel en miniatura para saltar. Nudo de relevo con el paquete (se pide al abrirlo), espera de cuota, «Seguir con otra IA», anillo de contexto; al pulsarlo, qué ocupa y «Liberar espacio» | `modulos/hilos/`, `ui/Anillo.tsx` |
| Agenda | Hoy y los seis días que siguen, un día, o la lista con su interruptor, cómo le fue la última vez y cuánto puede gastar | `modulos/agenda/` |
| Panel del hilo | A la derecha, con cuatro pestañas (Alt+1 a Alt+4). El borde se arrastra, doble clic vuelve a 432, y recuerda ancho y pestaña por proyecto en `localStorage`. Con menos de 1100 px cubre la conversación; con menos de 1280 empieza cerrado | `PanelHilo.tsx`, `ui/Panel.tsx`, `ui/recordar.ts` |
| Panel: Detalles | Carpeta, rama, contexto, conectores, quién sigue si la IA se agota, archivos que hizo cada una y «Este equipo» | `modulos/hilos/Entorno.tsx`, `EsteEquipo.tsx` |
| Panel: Cambios | Último turno, todo el hilo o sin guardar; un archivo a la vez, con comentario por línea y las notas sin enviar. «Deshacer el último turno» enseña antes qué regresa (`Deshacer.tsx`). Ampliado es la pantalla 07 del diseño | `modulos/git/Cambios.tsx`, `Codigo.tsx`, `Notas.tsx` |
| Panel: Archivos | Los de la copia, por carpeta o buscando, solo para leer | `modulos/git/ArchivosHilo.tsx` |
| Panel: Terminal | «La tuya», para escribir en la carpeta del hilo, y «Lo de las IAs», lo que ejecutaron ellas | `modulos/terminal/`, `modulos/hilos/Terminal.tsx`, `comandos.ts` |
| Aviso de hilo listo | 6 segundos, cuando termina uno que no se está viendo | `modulos/hilos/AvisoListo.tsx` |
| Aviso del sistema | Con Malacate detrás: qué hilo terminó, se detuvo o te necesita. Al tocarlo trae la ventana ([ADR 0052](../adr/0052-avisos-del-sistema.md)) | `app/src-tauri/src/notificar.rs` |
| Buscar | Con Ctrl+K o desde la barra. Los nombres salen al instante; lo que se dijo, al dejar de escribir. En una terminal, Ctrl+K es de la terminal | `modulos/hilos/Buscar.tsx` |
| Caja | Modelos de todas las IAs del proyecto. «Que elija Malacate» envía `ia: null`. Un relevo automático olvida la elección, no el modo. El modo nunca sube a uno con más libertad, y Acceso completo solo aparece si el proyecto lo encendió | `modulos/motores/eleccion.ts`, `Controles.tsx` |
| Extensiones, Docker, Bases de datos | Los interruptores; contenedores e imágenes; conexiones, tablas y consultas. Las dos últimas salen en la barra solo prendidas. La lista de contenedores se relee cada 4 segundos, solo a la vista | `modulos/extensiones/`, `modulos/docker/`, `modulos/bases/` |
| Accesos | «Te necesita» y «En marcha», de todos los proyectos, con su número | `App.tsx`, `modulos/hilos/EnMarcha.tsx` |
| Hilos en la barra | Bajo cada proyecto, que se pliega: marca, estado en palabras, tiempo y color de la IA (dos si hubo relevo). Primero lo que urge; el orden solo cambia con el cursor fuera. Los terminados se pliegan | `modulos/proyectos/BarraProyectos.tsx`, `ui/estados.ts` |
| Abrir hilo | Nombre, qué debe lograr, IA y modo (si la persona siempre elige lo mismo, ya viene puesto y lo dice). Avisa cuántos archivos sin guardar no viajan; sin Git, explica por qué no se puede | `modulos/hilos/AbrirHilo.tsx` |
| Te necesita | De todos los proyectos: los permisos, que se responden ahí mismo, y los hilos que se detuvieron sin que la persona lo pidiera. En la barra, cuántos son; con cero, no aparece | `modulos/hilos/Necesita.tsx` |
| Trabajo | Un mapa de los trabajos frente a lo publicado (los 12 más recientes) y, debajo, la misma información como lista: las copias del código, primero las que quedaron a medias, y «Retomar», que abre su hilo con un pedido ya escrito sin enviarlo. En cada hilo, Pausar, Archivar, Borrar y Restaurar con su efecto al lado (`modulos/hilos/Acciones.tsx`), y la papelera | `modulos/git/Trabajo.tsx`, `Mapa.tsx` |
| Contexto: Archivos | Agregar archivos, vincular una carpeta o pegar un enlace; tamaño antes de fijar, aviso de contraseñas y qué IA recibe cada cosa | `modulos/contexto/Archivos.tsx` |
| Contexto: Memoria | Las decisiones del proyecto: agregar, editar y quitar con confirmación | `modulos/contexto/Memoria.tsx` |
| Proyecto, Ajustes: Aislamiento | Solo de ese proyecto: modo de uso, comprobarlo en este equipo, lo que se abre de más, lo que quiso salir y el conector de AWS. El escudo junto al nombre del proyecto lleva aquí | `modulos/aislamiento/Aislamiento.tsx` |
| Proyecto, Ajustes: Permisos | Solo de ese proyecto: modo inicial, lista fija, frenos propios, comandos permitidos y Acceso completo, que pide confirmación | `modulos/permisos/Reglas.tsx` |
| Ajustes generales: Instalar las IAs | Los comandos oficiales para instalar cada IA e iniciar sesión, en Windows y Linux. Se copian; Malacate no corre ninguno. También se llega desde Motores, Agregar proyecto y Conectores y skills | `modulos/motores/GuiaCli.tsx` |
| Ajustes generales: Hilos | Cuántos trabajan a la vez en toda la app, si se sigue junto al reloj al cerrar la ventana, cuántas compilaciones caben a la vez, y si las IAs pueden pedir ayudantes | `modulos/ajustes/Ajustes.tsx` |
| Propuesta en el chat | Cada parte se cambia (nombre, objetivo, IA, modo) o se quita; «Abrir N hilos» la abre una sola vez y dice por título lo que falló. Acceso completo solo si el proyecto lo encendió | `modulos/hilos/Propuesta.tsx` |
| Ayudante en el chat | Una línea con nombre, tipo de trabajo y motivo, que lleva a verlo. La regla que eligió la IA se ve bajo su nombre | `modulos/hilos/LineaAyudante.tsx`, `Turno.tsx` |
| Equipo: Agentes | Por quien los pidió, cada ayudante con IA, modelo, motivo, estado, Detener, Cambiar de IA (detiene y continúa con otra del proyecto) y Abrir. Si están apagados, ofrece encenderlos | `modulos/delegacion/Agentes.tsx` |
| Consumo | Desde la barra, o desde el Entorno de un hilo. Alcance (todo, proyecto, hilo) y periodo (hoy, 7 días, 30 días, todo), en cuatro vistas; abajo, pausar por proyecto, qué se guarda y borrar | `modulos/consumo/` |
| Equipo: Reparto | El [balanceador](balanceador.md): qué toca en cada nivel, de dónde sale, buscar datos nuevos y la prueba con tope (`Balance.tsx`). Reglas en orden (botones o arrastrar), encender, editar, agregar y quitar con confirmación; los consejos aparte; «Probar con un ejemplo». El comando que prepara la copia de cada hilo, con una sugerencia (`Preparar.tsx`) | `modulos/reparto/Reparto.tsx` |
| Equipo: Integraciones | Una fila por conector o skill y una hebra por IA; el nudo dice que ya está lista. Debajo, lo que ya trae cada IA. A la derecha, qué abre, aprobarlo, qué ofrece y la ficha; o, de una IA, los conectores de su cuenta y sus skills y agentes por plugin (`LoQueTrae.tsx`) | `modulos/capacidades/` |
| Otra app | Elegir qué ventana se presta y, en el hilo, lo que ve la IA con «Tomar el control» y «Quitar permiso». Al preguntar, Malacate se pone adelante | `modulos/escritorio/` |
| Equipo: Aprendizaje | Preguntas, ajustes con su porqué y «Deshacer», lo que falta por saber, turnos por IA, pausa y borrado. Detalle en [aprendizaje](aprendizaje.md) | `modulos/aprendizaje/` |
| Ajustes generales: Apariencia | Fondo tejido o liso, y colores del equipo, claros u oscuros. Cambia el tema de la ventana, no los estilos | `modulos/ajustes/Ajustes.tsx` |

## Ayudantes

Un hilo con `padre` no sale en la barra ni como copia retomable en Trabajo (se ve como «Ayudante de …» con su botón para abrirlo). Sí cuenta en «Te necesita» y en el estado del proyecto. El chat principal es el que no tiene copia **ni** padre (`esPrincipal`): un ayudante en Plan puede no tener copia propia.

La tarjeta de propuesta y la línea de ayudante reciben lo que necesitan por contexto (`modulos/hilos/trato.ts`), para no volver a dibujar los turnos. El puente usa `abrir_propuesta` y `ensayar_reparto`. La pantalla espera un aviso `Hilo` por cada ayudante nuevo y un evento `PropuestaAbierta` al abrir una propuesta.

## Consumo

- La pantalla no calcula dinero: enseña `equivalente` y `ahorro_cache` del informe. Sí suma los cuatro tipos de token y saca porcentajes.
- «Equivalente por API» va siempre con «No es lo que pagaste». Sin turnos con precio dice «Sin precio»; sin turnos que informen tokens, «Sin dato».
- Los periodos empiezan a medianoche de este equipo. Cada respuesta se guarda con su filtro: una vieja no se enseña.
- El orden de las IAs es fijo. El detalle se puede ordenar por columna; lo que no se sabe queda al final.
- «Skills y MCP» (RF-88) pide `usos` solo al abrirse. Cada clase es una sección de la lista `CLASES` de `Usos.tsx`; ahí cabe la cuenta de lecturas de los archivos de IA cuando exista.
- No hay, porque el contrato no los da: número de tareas, barras por día e IA, línea de tiempo con relevos, mapa de días por horas, medianas, sesiones ni trabajo corregido. Tampoco el panel de consumo dentro del hilo.
- El contrato no separa «la IA no informa este dato» de cero: la caché escrita que una IA no da se ve como 0.

## Límites de la pantalla

- Solo puede escuchar avisos y llamar a los comandos de la lista. No tiene permisos de archivos ni diálogos. La terminal de la persona es la única forma de ejecutar algo y se apaga en Ajustes ([ADR 0029](../adr/0029-terminal-propia-y-medidores.md)).
- `registrar_proyecto` no recibe una ruta: usa la carpeta que la persona eligió en el diálogo del sistema.
- La política de contenido no admite nada de internet ni código en línea. La ventana no navega a otra página ni abre otras.

## Cómo probarlo

`npm --prefix app test` y `npm --prefix app run tipos`. Sin Tauri, `npm --prefix app run dev` abre la pantalla con datos inventados; `?escena=vacio|permiso|agregar|relevo|espera|motores|contexto|trabajo|reparto|agentes|aprendizaje|nuevo|necesita|ajustes|consumo|consumo-sin-datos` elige qué enseña.

La ventana real:

```bash
npm --prefix app ci --ignore-scripts && npm --prefix app run build
MALACATE_SIMULADO=1 cargo run -p malacate
```

Con `MALACATE_DATOS=<ruta completa>` guarda y lee sus datos ahí, en cualquier sistema; si la ruta no está completa, no abre. Las copias de los hilos siguen en `~/Malacate`.

Con `MALACATE_SIMULADO=1` las IAs son de mentira, no gastan cuota y los datos van aparte. Un mensaje con «cambia», dentro de un hilo aparte, escribe `malacate-demo.md` en su copia para probar Cambios (en tu carpeta nunca escribe); con «publica», pide permiso; con «comando», uno que se puede permitir siempre; con «largo», «cuota», «espera» o «falla» se prueban Detener, un límite de una hora, uno de 12 segundos y el error. GitHub también es inventado: se puede publicar, comentar y unir sin que nada salga del equipo; lo que se guarda en Git sí queda en la copia del hilo.

### Manejar la ventana real sin manos

Para comprobar un corte sin gastar cuota, en Linux:

1. Datos aparte: `MALACATE_DATOS=<carpeta temporal>`, y `HOME=<otra>` si vas a abrir hilos: sus copias van a `~/Malacate`. El diálogo de carpetas es del sistema; para saltarlo, agrega una fila a `proyectos` en la base simulada con la app cerrada.
2. Abre con `WEBKIT_INSPECTOR_HTTP_SERVER=127.0.0.1:9321` (solo en compilaciones de desarrollo) y conéctate a `/socket/1/1/WebPage`. Los mensajes van dentro de `Target.sendMessageToTarget`; `Runtime.evaluate` escribe y pulsa, `Page.snapshotRect` toma la foto.
3. Para el cierre a la mitad, mata el proceso durante una respuesta «larga» y vuelve a abrir.
4. Una lista numerada no trae sus números en `innerText`: cuenta los `li`.

## Pendientes y riesgos

- Comprobada solo en Linux.
- «Lo de las IAs» reconoce los comandos de Claude y Codex por cómo los nombran. Con Antigravity no se ha visto ninguno real.
- Arrastrar reglas en la ventana real no se ha probado; en Windows, Tauri puede interceptarlo (`dragDropEnabled`). Los botones de subir y bajar no dependen de eso.
- Lo que se cambia en una propuesta sin abrirla se pierde al salir de la conversación.
- Agentes busca el motivo en los últimos 500 eventos de quien pidió el ayudante.
- El instalador `.deb` está configurado, pero no se ha probado.
- Los instaladores llevan la licencia y las de terceros ([ADR 0047](../adr/0047-licencia.md)). El de Windows la muestra antes de instalar. Falta verlo en un instalador hecho con este cambio.
