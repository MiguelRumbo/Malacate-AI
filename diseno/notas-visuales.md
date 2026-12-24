# Notas visuales: del video a Malacate

- Fecha: 2026-12-24. Pedido por [MiguelRumbo], que aprobó las figuras de los agentes y pidió juntar el diseño en la rama. El resto del detalle es propuesta de Claude: lo mirará al probarla.
- Fuente: el video de 27.5 s que mandó, visto en cuadros fijos (uno cada medio segundo y ampliaciones). No se escuchó el audio.
- El video muestra otra app ya personalizada. De ahí salen **ideas**, no dibujos: ni su nombre, ni sus iconos, ni sus personajes. Todo lo de abajo usa el [sistema visual](../.interface-design/system.md) que ya está aprobado.
- Las láminas 29 a 36 están en `pantallas/` (clara y oscura) y en `malacate.fig`, al final de la página «Pantallas». Nadie ha abierto ese archivo en OpenPencil desde que se agregaron. Si una lámina y esta nota se contradicen, vale la lámina.

| Lámina | Qué enseña | Se construye con |
|---|---|---|
| 29 Hilos con estados | lista de hilos, accesos, fondo, aviso, «Este equipo» | ya se puede |
| 30 Panel, cambios | panel derecho abierto junto a un hilo | corte 3A |
| 31 Comparar IAs | dos resultados sin saber de quién son | corte 5B |
| 32 Agentes con figura | Equipo › Agentes | corte 4C |
| 33 Panel derecho | las otras cuatro pestañas y sus reglas | 3A y 3D |
| 34 Agenda | trabajo programado; aprobado por [MiguelRumbo] el 2026-12-24 | construida ([ADR 0030](../docs/adr/0030-agenda.md)) |
| 35 Piezas nuevas | cada pieza con sus estados | según la pieza |
| 36 Caras de los agentes | las ocho formas en sus seis caras | corte 4C |

## Qué se vio y qué se hace con ello

| En el video | En Malacate | Pieza |
|---|---|---|
| Cuadrícula de agentes con personajes de colores, contador y punto «trabajando» | **Agentes con forma geométrica y cara**. El color es el de la IA que trabaja ahora, no uno propio del agente | [1](#1-agentes-con-cara) |
| Inbox, Active work y Calendar arriba de la barra | **Te necesita, En marcha y Agenda** | [2](#2-barra-lateral-con-estados) |
| Fichas de hilo con estado, tiempo y rama | Renglón de hilo con las seis marcas de la lámina 26 | [2](#2-barra-lateral-con-estados) |
| Tarjeta flotante a la derecha: editor, automatizaciones, límite, contexto, CPU, memoria y disco | Pestaña **Detalles** del panel, con «Este equipo» | [3](#3-panel-derecho-con-pestañas) y [4](#4-este-equipo) |
| Fondo de puntos en blanco y negro detrás del chat | **Fondo tejido**, en un tono de borde | [5](#5-fondo-tejido) |
| «Worked for 13m 53s ›» entre respuestas | Turno plegado: «Trabajó 13 min» | [6](#6-piezas-chicas) |
| Mensaje de otro hilo como ficha a la derecha | Ficha «Desde Pago con tarjeta» | [6](#6-piezas-chicas) |
| Columna de rayitas para saltar por la conversación | **Riel en miniatura** con los colores de cada IA | [6](#6-piezas-chicas) |
| Aviso «Thread completed · Open thread» | Aviso de hilo listo | [6](#6-piezas-chicas) |
| Ajustes en ventana grande con grupos y el fondo borroso | Ajustes por grupos, sin desenfoque | [6](#6-piezas-chicas) |
| Mapa de máquinas conectadas | Va con el teléfono, **al final del desarrollo** | [8](#9-para-después) |

## Lo que no se trae, y por qué

- **Un color por agente:** la regla 1 dice que el color identifica a la IA. Con ambos significados no se sabría quién trabaja.
- **Brillos, sombras y desenfoque:** la regla 6 no los permite.
- **Ámbar para «queda poco»:** en Malacate ese color es Claude. Una cuota agotada sigue siendo grana.

## 1. Agentes con cara

Cambio pedido por [MiguelRumbo] el 2026-12-24: «figuras geometricas con ojos y boca estilo caricatura». Reemplazan a los animales tejidos. Son planas, de geometría simple y sin accesorios, para que no se confundan con los personajes de otras apps. Láminas 32 y 36.

| `Figura` nueva | Antes | Agente | Forma |
|---|---|---|---|
| `estrella` | `venado` | Dirige | estrella |
| `cuadrado` | `arana` | Construye | bloque |
| `circulo` | `tecolote` | Revisa | círculo, los ojos más grandes |
| `gota` | `mariposa` | Diseña | gota de tinta |
| `hoja` | `conejo` | Documenta | hoja con la esquina cortada |
| `rombo` | `murcielago` | Investiga | rombo |
| `hexagono` | `jaguar` | Cuida | hexágono |
| `triangulo` | `rana` | Prueba | triángulo |

**Tres cosas a la vez:** la forma dice el oficio; el color, la IA que trabaja; la cara, cómo va.

| Cara | Cuándo (`Marca`) | Cómo es |
|---|---|---|
| `quieto` | quieto, apagado | mira de frente, con la boca propia de cada forma; en Tinta3 |
| `trabajando` | trabajando | mira hacia abajo, a su trabajo |
| `teNecesita` | teNecesita | ojos grandes hacia arriba, cejas y boca abierta |
| `sinVer` | sinVer, terminado | ojos cerrados de gusto y sonrisa |
| `pausa` | pausa | dormido, al 50 % |
| `detenido` | detenido | cejas caídas y boca triste |

- Colores: forma con el color de la IA; ojos `#FFFFFF`; pupila `#1A1D2E`, igual en claro y en oscuro; boca y cejas en Superficie.
- Lienzo de 52 × 52, cualquier tamaño desde 20. Con menos de 20, solo la forma y dos ojos (`chica`).
- La cara nunca va sola: siguen la marca y el texto del estado. Es adorno para el lector de pantalla (`aria-hidden`).
- Cambia de cara en 160 ms, solo con opacidad, y se queda quieta. Con «reducir movimiento», de golpe.

**Ficha:** 138 de alto y ancho parejo (184 con la hoja completa, mínimo 130), radio 10, cuatro por fila con separación de 14. Figura de 52 centrada, a 18 del borde. Debajo, nombre 14 media y segunda línea 12. Fondos y bordes como ya están; contador arriba a la derecha si tiene más de un trabajo.

**Para ponerlo en la app**

1. `app/src/ui/figuras.ts` cambia de forma: antes cada figura tenía `cuerpo` y `labor`; ahora tiene `forma`, `chica` y `caras`, con una lista de piezas por estado.
2. `app/src/ui/FiguraAgente.tsx` reemplaza a `FiguraTejida.tsx` y recibe además `marca`. Pasa la revisión de tipos por separado; no se probó dentro de la app.
3. Cambian los nombres de `contratos::agentes::Figura`, los de fábrica y los textos de `es.ts`. **Lo ya guardado con los nombres viejos debe seguir abriendo**: migrarlo con la tabla de arriba.
4. Quitar la opacidad de `.agente-pausa` al 45 % o dejarla en 50 %.

## 2. Barra lateral con estados

Sigue en 232. De arriba a abajo: marca, tres accesos, proyectos con sus hilos, motores y pie.

**Accesos** (renglón de 32, icono 16, texto 14, número a la derecha 12):

| Acceso | Muestra | Número |
|---|---|---|
| Te necesita | permisos y preguntas de todos los proyectos (RF-35) | en grana, solo si es mayor que 0 |
| En marcha | hilos trabajando o en pausa de todos los proyectos | Tinta3 |
| Agenda | ver [7](#7-agenda) | ninguno |

**Renglón de hilo** (alto 46, relleno 5 y 8, radio 7):

- Línea 1: nombre 13.5 media, cortado con «…», y a la derecha el tiempo 12 Tinta3 («9 min», «ayer»).
- Línea 2: marca de 12 px, y estado 12. En «Te necesita», GranaTexto y negrita.
- A la izquierda, tramo vertical de 3 × 32 con el color de la IA. Con relevo: dos tramos y el color de la última abajo.

| Marca | Estado en pantalla | De dónde sale (`contratos::hilos`) |
|---|---|---|
| punta que late | Trabajando | `Trabajando` |
| punto grana | Te necesita: *qué* | `EsperaPermiso` |
| punto de tinta | Listo, sin ver | `Listo` + terminó después de la última vez que se abrió. **Falta guardar «visto»** |
| dos barras | En pausa, vuelve 18:40 · Espera lugar | `EsperaCuota`, `EsperaLugar` |
| palomita | Terminado | `Situacion::Terminado` |
| triángulo | Se detuvo: *por qué* | `Interrumpido` |

**Orden:** te necesita, listo sin ver, trabajando, en pausa, detenido, y lo demás por fecha. El orden solo cambia al soltar el cursor de la lista, para que nada se mueva bajo la mano. Los terminados se pliegan en «Terminados 12 ›». El color nunca va solo: siempre hay marca y texto.

## 3. Panel derecho con pestañas

- Ancho 432 (mínimo 328, máximo 50 % de la hoja). Se arrastra el borde; doble clic vuelve a 432. Se recuerda por proyecto. Con menos de 1100 px de ventana, el panel tapa la conversación en vez de apretarla.
- Barra de pestañas de 44: **Detalles, Cambios, Archivos, Terminal, Navegador**. Texto 13; la activa en Tinta y negrita con raya de 2 px, las otras en Tinta3. Cambios lleva su número. A la derecha, ampliar y cerrar.
- Atajos `Alt+1` a `Alt+5`; flechas dentro de la barra (`role="tablist"`). Cambiar de pestaña no se anima.
- **Consumo** ya estaba en este panel: pasa a «Más» cuando no cabe, no desaparece.
- Una pestaña que todavía no existe no se dibuja apagada: no aparece.

| Pestaña | Contenido | Vacía dice |
|---|---|---|
| Detalles | objetivo, copia, quién sigue si se agota, automatizaciones, este equipo | nunca está vacía |
| Cambios | lista de archivos con +/−, y el archivo abierto debajo con número de línea; alcance «Último turno / Todo el hilo» | «Este hilo todavía no cambia archivos.» |
| Archivos | árbol de la copia, solo lectura, buscar arriba | «La carpeta está vacía.» |
| Terminal | salida de lo que corrió la IA, por comando plegable, Commit Mono 12.5 | «Aquí aparece lo que ejecuten las IAs.» |
| Navegador | dirección local, recargar, página, «Señalar» | «Escribe la dirección de tu proyecto, por ejemplo localhost:3000.» |

## 4. Este equipo

Grupo al final de Detalles: tres **arcos** de 270°, 56 px, trazo 4, fondo Linea, valor en Tinta, punta redonda, cifra al centro 13 negrita y nombre debajo 12. CPU, Memoria y Disco; bajo los dos últimos, «14 de 32 GB».

- Van en tinta y con esta forma para no confundirse con cuota (barra de color) ni contexto (anillo cerrado).
- Desde 90 %, la cifra dice «Casi lleno» debajo. Sin dato: «No disponible».
- Se lee cada 5 s y solo con el panel a la vista.
- En Linux se puede leer de `/proc` sin dependencias nuevas; Windows necesita otra vía. Si hace falta un crate, es ADR y su sí.

## 5. Fondo tejido

`fondo-tejido.svg`: puntos cuadrados en cuadrícula de 10 que forman rombos, como petatillo. No es degradado: cambia el tamaño del punto.

- Abajo de la hoja, detrás de la conversación, 320 de alto, ancho completo (`preserveAspectRatio="xMidYMax slice"`), color LineaSuave. **Nunca detrás de texto sin superficie**: la conversación lleva Superficie detrás de cada bloque y la caja de escribir ya es Alzado.
- Quieto. No sigue al cursor ni late.
- Ajustes › Apariencia › Fondo: **Tejido** o **Liso**. De fábrica, Tejido.
- `prefers-contrast: more` lo quita.

```css
.hoja::before { content: ""; position: absolute; inset: auto 0 0; height: 320px; background: var(--linea-suave);
  mask: url("./fondo-tejido.svg") center bottom / cover no-repeat; pointer-events: none; }
```

## 6. Piezas chicas

- **Turno plegado:** renglón de 28, «Trabajó 13 min · 4 archivos · 2 comandos ›», 13 en Tinta3, raya LineaSuave debajo. Abierto muestra las acciones que ya existen (`AccionLinea`). El último turno empieza abierto.
- **Ficha de otro hilo:** a la derecha de la columna, alto 32, radio 7, Hundido: figura o punto, «Desde **Pago con tarjeta**», primera línea del mensaje cortada, flecha para abrir. No lleva color de fondo.
- **Riel en miniatura:** a la izquierda del riel, 12 de ancho; una rayita de 8 × 2 por turno con separación de 4, color de su IA; la que está a la vista, 12 de ancho. Clic lleva al turno. Solo con más de 8 turnos; con más de 60, cada raya agrupa varios.
- **Aviso de hilo listo:** 348 de ancho, sobre la caja de escribir y alineado a su derecha, Alzado con borde Linea, radio 10. «Listo: Fotos de producto» y «Abrir». Dura 6 s, se queda si el cursor está encima, `role="status"`. Entra en 180 ms. Lo que necesita a la persona **no** se va solo.
- **Ajustes por grupos:** General (Apariencia, Avisos, Atajos), IAs (Motores, Reparto, Permisos, Ayudantes), Proyecto (Contexto, GitHub, Copias y papelera), Datos (Consumo, Aprendizaje, Acerca de).

## 7. Agenda

El video tiene tareas que corren solas a cierta hora y un calendario de la semana. La [lámina 34](pantallas/34-agenda.png) era una idea; MiguelRumbo la aprobó el 2026-12-24 y ya está construida (RF-76). Al construirla, la primera columna es hoy y no el lunes. Una automatización gasta cuota sin él delante, así que valen los límites de abajo.

Cómo es: días en columnas, cada tarea con figura, hora, pipeline que corre y lo que puede gastar; interruptor por tarea, y nunca publica ni acepta permisos sola.

## 8. Comparar IAs

Es el corte 5B (RF-61). Lámina 31.

- Dos columnas iguales, **A** y **B**, separación 16. Mientras se compara no hay color de IA, nombre, modelo ni tiempo exacto: todo en Tinta. Eso incluye rieles, avisos, nombres de rama y **el renglón del hilo en la barra lateral**, que va en Tinta3 y sin IA.
- Cada columna: letra 22 en un cuadro de 36, resumen, archivos cambiados, comprobaciones, «Ver cambios» y «Elegir A». Los dos botones son iguales: ninguno es el principal.
- Al elegir: aparece el color y el nombre, el riel sigue desde la elegida, y la otra va a la papelera, recuperable.
- Antes de empezar: «Cuesta dos trabajos: uno de cada IA.»
- Las terceras opciones: «Ninguna me sirve» y «Seguir con las dos».

## 9. Para después

- Teléfono y mapa de equipos conectados: al final del desarrollo, por decisión de MiguelRumbo.
- Dictado por voz: aparece en el video, nadie lo ha pedido.

## Orden sugerido para construir

1. Renglón de hilo con estados y accesos (solo falta «visto»).
2. Panel con Detalles y Cambios; las demás pestañas conforme exista su módulo.
3. Fondo tejido, turno plegado, aviso y riel en miniatura: solo pantalla.
4. Figuras en Equipo › Agentes, con el corte 4C.
5. Comparar, con el corte 5B.
6. Este equipo.

## Si MiguelRumbo lo aprueba, agregar a `system.md`

| Pieza | Qué es |
|---|---|
| Figura | forma geométrica con cara que identifica un agente; su color es el de la IA que trabaja y su cara, el estado |
| Accesos | Te necesita y En marcha, para todos los proyectos |
| Arco de equipo | CPU, memoria y disco: 270°, en tinta; ni cuota ni contexto |
| Fondo tejido | puntos que cambian de tamaño, en LineaSuave; se apaga en Ajustes |
| Turno plegado | cuánto trabajó una IA y qué tocó, en un renglón |
| Ficha de otro hilo | mensaje que llega de otro hilo |
| Riel en miniatura | una raya por turno para saltar en conversaciones largas |
