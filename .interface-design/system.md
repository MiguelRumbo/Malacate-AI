# Sistema visual de Malacate

- Estado: **estilo aprobado** por [MiguelRumbo], 2026-12-23. Fuente: [`diseno/malacate.fig`](../diseno/), con imágenes en `diseno/pantallas/`.

## Idea

La conversación es un **hilo continuo**. Su color dice qué IA trabaja; un **nudo** marca cada relevo. Si se abre trabajo en paralelo, el hilo se bifurca.

Es para alguien que dirige varios trabajos a la vez y no programa: debe saber en segundos qué avanza y qué le toca decidir.

## Reglas

1. **El color identifica a la IA** y siempre va con su nombre.
2. **El grana significa «te necesita».** No se usa como adorno. También marca una cuota agotada, una conexión pendiente y las líneas eliminadas.
3. **La acción principal es tinta**, no un color. Solo hay una por zona. Las opciones y casillas elegidas también son tinta.
4. **Una pantalla, un foco.** En la conversación, el hilo; si algo espera respuesta, el bloque grana.
5. La letra monoespaciada se reserva para código, ramas y comandos.
6. Sin sombras ni degradados. La profundidad sale de las superficies y de bordes finos.
7. Todo aviso dice qué pasó, qué se conservó y qué sigue.

## Colores

Los nombres son los mismos en OpenPencil y en el código.

| Nombre | Claro | Oscuro | Uso |
|---|---|---|---|
| Lienzo | `#E9ECF2` | `#11131D` | fondo de la app |
| Superficie | `#FBFCFE` | `#181B29` | hoja de trabajo |
| Alzado | `#FFFFFF` | `#212538` | botones y campos |
| Hundido | `#F0F2F7` | `#13151F` | mensaje de la persona, selección |
| Tinta | `#1A1D2E` | `#ECEEF6` | texto y acción principal |
| Tinta2 | `#464C63` | `#B6BCD1` | texto de apoyo |
| Tinta3 | `#5F657C` | `#8F96B0` | datos menores |
| Inverso | `#FFFFFF` | `#11131D` | texto sobre tinta |
| Linea | `#CFD5E1` | `#343A54` | bordes |
| LineaSuave | `#E1E5EE` | `#262B40` | separadores |
| Grana | `#AD1441` | `#C92B5B` | botón de algo que espera |
| GranaTexto | `#9E1039` | `#F48BA9` | texto de aviso |
| GranaVelo | `#FBE8EE` | `#33182A` | fondo de aviso |
| Claude | `#B47B12` | `#E0A63A` | cempasúchil |
| Codex | `#3B5BB5` | `#7F9BF0` | añil |
| Antigravity | `#3A8560` | `#62B68C` | verde |
| Mas | `#24704C` | `#7ACBA2` | líneas agregadas |
| MasVelo | `#E3F1EA` | `#17302A` | fondo de líneas agregadas |
| MenosVelo | `#FBE8EE` | `#33182A` | fondo de líneas eliminadas |

Contraste calculado en ambos modos: texto de 4.5 o más; hilos sobre la superficie de 3 o más.

## Tipografía

**Schibsted Grotesk** para todo y **Commit Mono** para código. Ambas se incluirán en la app para no depender de internet.

| Uso | Tamaño y peso |
|---|---|
| Título de pantalla | 22, negrita |
| Sección | 16, negrita |
| Conversación | 15, interlineado 23 |
| Interfaz | 14, media |
| Apoyo | 13, normal |
| Mínimo | 12 |

## Medidas

- Barra lateral 232. Columna de conversación 680. Panel lateral 320 a 336.
- Radios: botones 7, bloques y hoja 10, caja de escribir 12.
- Botón: 36 de alto, 34 en cabeceras.
- Hilo: 4 de grosor. Nudo: 14 en la conversación, 12 en miniatura, borde 3 y 2.5.

## Piezas

| Pieza | Qué es |
|---|---|
| Riel | el hilo a la izquierda de la conversación |
| Nudo | un relevo; se abre para ver qué recibió la IA que entra |
| Hebra | resumen horizontal de quién trabajó en un hilo |
| Bifurcación | el punto donde el chat abre hilos |
| Te necesita | lista de permisos y revisiones pendientes |
| Telar | tabla de integraciones: una columna por IA y un nudo donde está lista |
| Mapa | lo publicado es una línea de tinta; cada trabajo sale de ella con el color de su IA y vuelve al publicarse |
| Caja de escribir | adjuntar, modelo, esfuerzo, modo, anillo de contexto y Enviar; mientras trabaja, Detener |
| Medidor de cuota | nombre de la ventana, barra, porcentaje usado y reinicio; sin dato dice «No disponible», nunca 0 %. Plegado: solo barra y porcentaje de la que está más cerca de acabarse |
| Anillo de contexto | cuánto de la conversación cabe todavía; es distinto de la cuota |
| Motivo | por qué se eligió una IA y qué regla se aplicó |
| Desglose | qué ocupa la conversación, en tonos de tinta y con etiqueta; lo estimado se dice |
| Línea de tiempo | un renglón por IA, nudos donde cambia y huecos de espera en grana |
| Mapa de actividad | días por horas en un solo tono de tinta |
| Vistas | cambio entre partes de una pestaña, a la derecha de la cabecera |

Estados de un hilo: trabajando, te necesita, listo sin ver, en pausa, terminado y atascado. Los de cada pieza están en la lámina «26 Piezas».

## Cifras y gráficas

- El título de cada gráfica dice la respuesta, no el nombre del dato.
- Barras para comparar; líneas solo para el tiempo. Una escala por gráfica, sin donas ni ejes dobles.
- Coma de miles y punto decimal: `114,000`, `56.5 M`, `49.93 USD`.
- Vacío no es cero: «No disponible». Lo calculado dice «estimado».
- El equivalente por API siempre aclara que no es lo que se pagó.
- Contexto, cuota y consumo son cosas distintas y nunca comparten medidor. El tope que pone la persona usa la misma barra, siempre con el nombre «Tu tope».

## Movimiento

Solo se mueve lo que explica algo. Los valores son decisiones de Malacate. Los cuadros están en la lámina «27 Movimiento».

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

- Curva: `cubic-bezier(0.23, 1, 0.32, 1)`. Solo se animan posición y opacidad.
- No se animan pestañas, atajos, anchos de panel ni cifras.
- Con «reducir movimiento» se muestra directo el cuadro final.

## Falta por diseñar

- Ventana angosta y vista de celular del navegador.
- Mapa con muchos trabajos a la vez.
- Issues con detalle, edición de pipelines y las demás secciones de Ajustes.
