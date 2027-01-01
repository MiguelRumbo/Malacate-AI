# Sistema visual de Malacate

- Estado: **estilo aprobado** por [MiguelRumbo], 2027-01-01 (el anterior, del 2026-12-23). Fuente: [`diseno/malacate.fig`](../diseno/), con imágenes en `diseno/pantallas/`. Decisión: ADR 0072.

## Idea

La conversación es un **hilo continuo**. Toma color mientras una IA trabaja; un **nudo** marca cada relevo. Si se abre trabajo en paralelo, el hilo se bifurca.

Es para alguien que dirige varios trabajos a la vez y no programa: debe saber en segundos qué avanza y qué le toca decidir.

## Reglas

1. **El color de una IA dice que está trabajando**, y va con su nombre. En reposo, su figura, su hilo y su medidor son neutros (`--callada`). En el código solo lo enciende la clase `obra`.
2. **El grana es el único acento: «te necesita».** No se usa como adorno. También marca una cuota agotada, una conexión pendiente y las líneas eliminadas.
3. **La acción principal es tinta**, no un color. Sobre una imagen oscura, en claro, es blanca. Las opciones y casillas elegidas también son tinta.
4. **Una pantalla, un protagonista.** Un solo botón sólido. Si algo espera un permiso, ese manda y los demás pasan a segundo plano.
5. La letra monoespaciada se reserva para código, ramas y comandos.
6. La profundidad sale del vidrio y de la luz de la imagen, nunca de adornos.
7. Todo aviso dice qué pasó, qué se conservó y qué sigue.

## Colores

Los nombres son los mismos en OpenPencil y en el código.

| Nombre | Claro | Oscuro | Uso |
|---|---|---|---|
| Lienzo | `#E9ECF2` | `#11131D` | lo que se ve mientras carga la imagen |
| Superficie | `#FBFCFE` | `#181B29` | menús y lo que flota sobre una tarjeta; tarjetas sin transparencia |
| Tinta | `#1A1D2E` | `#ECEEF6` | texto y acción principal |
| Tinta2 | `#464C63` | `#B6BCD1` | texto de apoyo |
| Inverso | `#FFFFFF` | `#11131D` | texto sobre tinta |
| Grana | `#AD1441` | `#C92B5B` | botón de algo que espera |
| GranaTexto | `#9E1039` | `#FFA3B4` | texto de aviso |
| Claude | `#855500` | `#E0A63A` | cempasúchil |
| Codex | `#3353AC` | `#7F9BF0` | añil |
| Antigravity | `#23694A` | `#62B68C` | verde |
| Opencode | `#7C4299` | `#C58BE0` | morado |
| Copilot | `#0F6476` | `#5CC0D6` | agua |
| Mas | `#24704C` | `#7ACBA2` | líneas agregadas |
| MasVelo | `#E3F1EA` | `#17302A` | fondo de líneas agregadas |
| MenosVelo | `#FBE8EE` | `#33182A` | fondo de líneas eliminadas |
| Seleccion | `#D5DAE6` | `#343A54` | lo elegido en la terminal |

Sobre el vidrio hay además tonos con transparencia (`--elegido`, `--campo`, `--linea`, `--borde`); dejan ver lo de atrás y están solo en `tokens.css`.

Contraste calculado en ambos modos: texto de 4.5 o más; el color de cada IA también llega a 4.5, porque a veces es texto.

## La imagen y el vidrio

- Detrás de todo hay una imagen a pantalla completa: Sierra, Tierra, Pradera, Ciudad o Costa. Cada una tiene cuatro luces, según la hora del equipo o la que la persona fije.
- Encima flotan tarjetas de vidrio de tres densidades: fina (barra lateral), media (lo demás) y densa (listas y texto largo). El vidrio nunca se apila: lo que va dentro de una tarjeta es un tono liso.
- El desenfoque viene hecho en la imagen, no se calcula al dibujar. Por eso ningún antepasado de una tarjeta puede moverse con `transform`.
- La luz tiñe el borde y la esquina de la tarjeta desde donde viene en la imagen.
- El texto suelto sobre la imagen es tinta o blanco, según qué tan clara sea; nunca lleva texto largo.
- Con «Menos transparencia» en el sistema, o si el equipo va lento, las tarjetas son lisas.

## Tipografía

**Schibsted Grotesk** para todo y **Commit Mono** para código. Ambas van en la app para no depender de internet. Cuatro tamaños, ni uno más:

| Uso | Tamaño y peso |
|---|---|
| El dato que manda en la pantalla, uno solo | 48/56, negrita |
| Título de una tarjeta | 24/32, negrita |
| Todo lo demás | 16/24, media |
| Apoyo | 13/16, media |

El código va en 13/24.

## Medidas

- Cuadrícula de 8: separaciones de 8, 16 y 24. Entre tarjetas, 16. Dentro de una tarjeta, 24.
- Barra lateral 240, a 16 del borde. Columna de conversación 800.
- Radios: botones y campos 8, bloques dentro de una tarjeta 16, tarjetas 24.
- **Esquinas anidadas:** radio de adentro = radio de afuera − espacio entre las dos. A 8 de la orilla de una tarjeta de 24, lo de adentro lleva 16. Si el espacio es igual o mayor que el radio, no se siguen y cada quien usa el suyo.
- Quedan fuera de la cuadrícula los bordes de 1 y el hilo.
- Botones, campos y pestañas: 40 de alto.
- Hilo: 4 de grosor.

## Íconos

Solo `lucide-react`, a 16 o 24, con trazo de 1.5 en los dos tamaños. Sin emojis ni otra familia.

## Cada pantalla

1. Arriba, dónde estás en pequeño, **un dato que responde a lo que viniste a ver** y, si hace falta, una línea.
2. Una acción principal. Lo demás va en «Más»: un menú en las pantallas y, en un hilo, una pestaña a la derecha que se pliega y recuerda cómo quedó.
3. Lo que se cambia poco se abre al pedirlo; lo que protege se queda a la vista.

## Para que no vuelva a crecer

- Lo de todos los días no pasa por Ajustes.
- Un ajuste nuevo primero busca un buen valor de fábrica. Si aun así hace falta, va a «Avanzado». Lo que protege, nunca.
- Una explicación cabe en un renglón. Si necesita dos, el nombre está mal.
- La misma palabra para lo mismo: «juntar», no «unir» ni «integrar»; «Tus IAs», no «motores»; «Herramientas», no «extensiones».

## Piezas

| Pieza | Qué es |
|---|---|
| Riel | el hilo a la izquierda de la conversación |
| Nudo | un relevo; se abre para ver qué recibió la IA que entra |
| Hebra | resumen horizontal de quién trabajó en un hilo |
| Bifurcación | el punto donde el chat abre hilos |
| Te necesita | lista de permisos y revisiones pendientes |
| Telar | tabla de integraciones: una columna por IA y un nudo donde está lista |
| Mapa | lo publicado es una línea de tinta; cada trabajo sale de ella, con el color de su IA si trabaja ahora, y vuelve al publicarse |
| Caja de escribir | adjuntar, quién lo hace, cuánto puede hacer solo, lo que ocupa y Enviar; mientras trabaja, Detener |
| Medidor de cuota | nombre de la ventana, barra, porcentaje usado y reinicio; sin dato dice «No disponible», nunca 0 %. Plegado: solo barra y porcentaje de la que está más cerca de acabarse |
| Lo que ocupa | cuánto de la conversación cabe todavía, junto a la caja; es distinto de la cuota |
| Motivo | por qué se eligió una IA y qué regla se aplicó |
| Desglose | qué ocupa la conversación, en tonos de tinta y con etiqueta; lo estimado se dice |
| Línea de tiempo | un renglón por IA, nudos donde cambia y huecos de espera en grana |
| Mapa de actividad | días por horas en un solo tono de tinta |
| Franja | un aviso o un permiso entre la conversación y la caja de escribir |
| Más | lo que no es la acción principal, detrás de tres puntos |
| Pestaña del hilo | lo mismo, a la derecha y del ancho de la barra; se abre y se pliega con un botón |
| Abanico | las caras de quienes trabajan ahora en el proyecto; se abren al acercarse y cada una lleva a su hilo |

Estados de un hilo: trabajando, te necesita, listo sin ver, en pausa, terminado y atascado.

## Cifras y gráficas

- El título de cada gráfica dice la respuesta, no el nombre del dato.
- Barras para comparar; líneas solo para el tiempo. Una escala por gráfica, sin donas ni ejes dobles.
- Coma de miles y punto decimal: `114,000`, `56.5 M`, `49.93 USD`.
- Vacío no es cero: «No disponible». Lo calculado dice «estimado».
- El equivalente por API siempre aclara que no es lo que se pagó.
- Contexto, cuota y consumo son cosas distintas y nunca comparten medidor. El tope que pone la persona usa la misma barra, siempre con el nombre «Tu tope».

## Movimiento

Solo se mueve lo que explica algo. Los valores son decisiones de Malacate.

| Qué | Tiempo |
|---|---|
| Botones y controles | 120 a 160 ms |
| Menús | 150 a 200 ms |
| Tramo nuevo del hilo | 160 ms |
| Relevo: se detiene un color, se forma el nudo, sigue el otro | 420 ms |
| Bifurcación | 360 ms |
| Entrada a «Te necesita» | 180 ms, una vez |
| Hilo terminado que vuelve | 380 ms |
| Latido de la punta que trabaja, lo único que se repite | 1600 ms |

Las transiciones con nombre, cada una donde explica algo:

| Nombre | Dónde | Tiempo |
|---|---|---|
| darkmode wipe | al pasar de Claro a Oscuro en Ajustes | 320 ms |
| number odometer | cifras del título, de la barra, de Cambios y de Tus IAs | 320 ms |
| text decode | el título de un hilo cuando cambia de estado | 320 ms |
| drag lift | reglas de Reparto y pasos de un pipeline. «Subir» y «Bajar» siguen para el teclado | 170 ms |
| avatar fan-out | el abanico del chat del proyecto | 320 ms |
| toast stack | avisos de varios hilos listos, hasta 3 a la vista | 170 ms |
| swipe actions | deslizar un aviso para quitarlo. En las listas no: es un gesto de celular | sigue al ratón |
| checkmark draw | entregar, copiar y cada paso hecho | 320 ms |
| carousel depth | elegir la imagen en Ajustes. Las seis siempre a la vista | 320 ms |
| delete collapse | quitar un hilo, una tarjeta de Inicio, una regla o un paso | 170 ms |

- Curva: `cubic-bezier(0.23, 1, 0.32, 1)`. Se animan posición, escala, recorte y opacidad; el alto, solo al cerrar un hueco.
- No se animan las pestañas, los atajos ni lo que la persona escribe. Seguir la hora o los colores del equipo cambia sin cortina.
- Con «reducir movimiento» se muestra directo el cuadro final.

## Falta por diseñar

- La app del celular. Su concepto está aprobado, pero se diseña después.
