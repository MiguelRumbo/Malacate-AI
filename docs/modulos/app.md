# `app`: la ventana

- Estado: en construcción, corte 2B (pantallas hechas y probadas con dobles; falta unirlas al motor)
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
| IAs simuladas | `app/src-tauri/src/demo.rs` |
| Hablar con el motor desde la pantalla | `app/src/puente.ts`, el único que importa Tauri |
| Piezas, pantallas y textos | `app/src/ui/`, `app/src/modulos/`, `app/src/textos/es.ts` |

## Cómo funciona

1. Toma el candado de la carpeta de datos antes de abrir la base: una segunda app vencería los permisos de la primera.
2. Abre los módulos. Si algo falla, lo dice en un diálogo y se cierra sin cambiar nada.
3. Pasa cada `Aviso` a la pantalla por un único evento, `aviso`.
4. Al cerrar con una IA trabajando, pregunta. Si la persona acepta, detiene los turnos y espera a que terminen sus procesos.

## Pantallas

| Pantalla o pieza | Qué enseña | Archivos |
|---|---|---|
| Barra lateral | Por IA, hasta dos ventanas de un solo grupo de cuota: el que la detiene, el general o el más usado. Sin dato: «No disponible»; con el reinicio ya pasado: «falta leerlo» | `modulos/motores/ListaMotores.tsx`, `Medidor.tsx`, `cuotas.ts` |
| Motores | Todas las ventanas, antigüedad del dato, «Actualizar», y el panel «Relevo» del proyecto | `modulos/motores/Motores.tsx`, `Relevo.tsx` |
| Conversación | Nudo de relevo con el paquete (se pide al abrirlo), espera de cuota, «Seguir con otra IA», anillo de contexto; al pulsarlo, qué ocupa y «Liberar espacio» | `modulos/hilos/`, `ui/Anillo.tsx` |
| Entorno | Panel junto a la conversación, que se cierra con un botón y empieza cerrado en ventanas de menos de 1280 px: carpeta, rama, contexto, conectores y los archivos que hizo cada IA | `modulos/hilos/Entorno.tsx` |
| Caja | Modelos de todas las IAs del proyecto. «Que elija Malacate» envía `ia: null`. Un relevo automático olvida la elección, no el modo. El modo nunca sube a uno con más libertad, y Sin freno solo aparece si el proyecto lo encendió | `modulos/motores/motores.ts`, `Controles.tsx` |
| Hilos en la barra | Bajo el proyecto elegido, los abiertos con su IA y su estado, y «Abrir hilo» | `modulos/proyectos/BarraProyectos.tsx` |
| Abrir hilo | Nombre, qué debe lograr, IA y modo (si la persona siempre elige lo mismo, ya viene puesto y lo dice). Avisa cuántos archivos sin guardar no viajan; sin Git, explica por qué no se puede | `modulos/hilos/AbrirHilo.tsx` |
| Te necesita | De todos los proyectos: los permisos, que se responden ahí mismo, y los hilos que se detuvieron sin que la persona lo pidiera. En la barra, cuántos son; con cero, no aparece | `modulos/hilos/Necesita.tsx` |
| Trabajo | Las copias del código, primero las que quedaron a medias, y «Retomar», que abre su hilo con un pedido ya escrito sin enviarlo. En cada hilo, Pausar, Archivar, Borrar y Restaurar con su efecto al lado (`modulos/hilos/Acciones.tsx`), y la papelera | `modulos/git/Trabajo.tsx` |
| Contexto: Archivos | Agregar archivos, vincular una carpeta o pegar un enlace; tamaño antes de fijar, aviso de contraseñas y qué IA recibe cada cosa | `modulos/contexto/Archivos.tsx` |
| Contexto: Memoria | Las decisiones del proyecto: agregar, editar y quitar con confirmación | `modulos/contexto/Memoria.tsx` |
| Ajustes: Permisos | Del proyecto elegido: modo inicial, lista fija, frenos propios, comandos permitidos y Sin freno, que pide confirmación | `modulos/permisos/Reglas.tsx` |
| Ajustes: Hilos | Cuántos trabajan a la vez en toda la app, y si las IAs pueden pedir ayudantes | `modulos/ajustes/Ajustes.tsx` |
| Propuesta en el chat | Cada parte se cambia (nombre, objetivo, IA, modo) o se quita; «Abrir N hilos» la abre una sola vez y dice por título lo que falló. Sin freno solo si el proyecto lo encendió | `modulos/hilos/Propuesta.tsx` |
| Ayudante en el chat | Una línea con nombre, tipo de trabajo y motivo, que lleva a verlo. La regla que eligió la IA se ve bajo su nombre | `modulos/hilos/LineaAyudante.tsx`, `Turno.tsx` |
| Equipo: Agentes | Por quien los pidió, cada ayudante con IA, modelo, motivo, estado, Detener, Cambiar de IA (detiene y continúa con otra del proyecto) y Abrir. Si están apagados, ofrece encenderlos | `modulos/delegacion/Agentes.tsx` |
| Consumo | Desde la barra, o desde el Entorno de un hilo. Alcance (todo, proyecto, hilo) y periodo (hoy, 7 días, 30 días, todo), en tres vistas; abajo, pausar por proyecto, qué se guarda y borrar | `modulos/consumo/` |
| Equipo: Reparto | Reglas en orden (botones o arrastrar), encender, editar, agregar y quitar con confirmación; los consejos aparte; «Probar con un ejemplo» | `modulos/reparto/Reparto.tsx` |
| Equipo: Aprendizaje | Preguntas, ajustes con su porqué y «Deshacer», lo que falta por saber, turnos por IA, pausa y borrado. Detalle en [aprendizaje](aprendizaje.md) | `modulos/aprendizaje/` |
| Ajustes: Apariencia | Colores del equipo, claros u oscuros. Cambia el tema de la ventana, no los estilos | `modulos/ajustes/Ajustes.tsx` |

## Ayudantes

Un hilo con `padre` no sale en la barra ni como copia retomable en Trabajo (se ve como «Ayudante de …» con su botón para abrirlo). Sí cuenta en «Te necesita» y en el estado del proyecto. El chat principal es el que no tiene copia **ni** padre (`esPrincipal`): un ayudante en Plan puede no tener copia propia.

La tarjeta de propuesta y la línea de ayudante reciben lo que necesitan por contexto (`modulos/hilos/trato.ts`), para no volver a dibujar los turnos. El puente usa `abrir_propuesta` y `ensayar_reparto`. La pantalla espera un aviso `Hilo` por cada ayudante nuevo y un evento `PropuestaAbierta` al abrir una propuesta.

## Consumo

- La pantalla no calcula dinero: enseña `equivalente` y `ahorro_cache` del informe. Sí suma los cuatro tipos de token y saca porcentajes.
- «Equivalente por API» va siempre con «No es lo que pagaste». Sin turnos con precio dice «Sin precio»; sin turnos que informen tokens, «Sin dato».
- Los periodos empiezan a medianoche de este equipo. Cada respuesta se guarda con su filtro: una vieja no se enseña.
- El orden de las IAs es fijo. El detalle se puede ordenar por columna; lo que no se sabe queda al final.
- No hay, porque el contrato no los da: número de tareas, barras por día e IA, línea de tiempo con relevos, mapa de días por horas, medianas, sesiones ni trabajo corregido. Tampoco el panel de consumo dentro del hilo ni la importación (RF-65).
- El contrato no separa «la IA no informa este dato» de cero: la caché escrita que una IA no da se ve como 0.

## Límites de la pantalla

- Solo puede escuchar avisos y llamar a los comandos de la lista. No tiene permisos de archivos, terminal ni diálogos.
- `registrar_proyecto` no recibe una ruta: usa la carpeta que la persona eligió en el diálogo del sistema.
- La política de contenido no admite nada de internet ni código en línea. La ventana no navega a otra página ni abre otras.

## Cómo probarlo

`npm --prefix app test` y `npm --prefix app run tipos`. Sin Tauri, `npm --prefix app run dev` abre la pantalla con datos inventados; `?escena=vacio|permiso|agregar|relevo|espera|motores|contexto|trabajo|reparto|agentes|aprendizaje|nuevo|necesita|ajustes|consumo|consumo-sin-datos` elige qué enseña.

La ventana real:

```bash
npm --prefix app ci --ignore-scripts && npm --prefix app run build
MALACATE_SIMULADO=1 cargo run -p malacate
```

Con `MALACATE_SIMULADO=1` las IAs son de mentira, no gastan cuota y los datos van aparte. Un mensaje con «publica» pide permiso; con «comando», uno que se puede permitir siempre; con «largo», «cuota», «espera» o «falla» se prueban Detener, un límite de una hora, uno de 12 segundos y el error.

### Manejar la ventana real sin manos

Para comprobar un corte sin gastar cuota, en Linux:

1. Datos aparte: `XDG_DATA_HOME=<carpeta temporal>`, y `HOME=<otra>` si vas a abrir hilos: sus copias van a `~/Malacate`. El diálogo de carpetas es del sistema; para saltarlo, agrega una fila a `proyectos` en la base simulada con la app cerrada.
2. Abre con `WEBKIT_INSPECTOR_HTTP_SERVER=127.0.0.1:9321` (solo en compilaciones de desarrollo) y conéctate a `/socket/1/1/WebPage`. Los mensajes van dentro de `Target.sendMessageToTarget`; `Runtime.evaluate` escribe y pulsa, `Page.snapshotRect` toma la foto.
3. Para el cierre a la mitad, mata el proceso durante una respuesta «larga» y vuelve a abrir.
4. Una lista numerada no trae sus números en `innerText`: cuenta los `li`.

## Pendientes y riesgos

- Comprobada solo en Linux.
- Arrastrar reglas en la ventana real no se ha probado; en Windows, Tauri puede interceptarlo (`dragDropEnabled`). Los botones de subir y bajar no dependen de eso.
- Lo que se cambia en una propuesta sin abrirla se pierde al salir de la conversación.
- Agentes busca el motivo en los últimos 500 eventos de quien pidió el ayudante.
- El instalador `.deb` está configurado, pero no se ha probado.
