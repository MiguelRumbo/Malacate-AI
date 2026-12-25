# Prueba real con Trip-Rank

Primera prueba de la rama `feat/etapas-3-en-adelante` con las tres IAs de verdad, en Linux. Claude manejó la ventana como lo haría una persona, con una copia de Trip-Rank y los datos de Malacate en una carpeta aparte.

**Encargo:** revisar el código y las pantallas, investigar apps parecidas y rediseñar la app en OpenPencil, con varias IAs a la vez.

**Permisos:** MiguelRumbo dejó que Claude los contestara por él. Los leyó y rechazó lo que borraba archivos, descargaba o buscaba en toda la carpeta personal. Una vez revisó y aceptó en el mismo paso unos dibujos de Antigravity, en lugar de hacerlo por separado. No se usó «Permitir siempre».

## Lo que no funciona o confunde

**Corregido el mismo día:** de la 1 a la 5, la 10 y el botón encimado de la 27; de la 6, un hilo ya lee la copia de los otros ([ADR 0036](../adr/0036-permitir-un-programa-y-juntar-un-hilo.md)). La 2 no depende de Malacate: ahora enseña la razón y la [guía](../guias/conectores.md) dice qué hacer. Lo demás sigue pendiente.

### Importante

| # | Qué pasa | Qué debería pasar |
|---|---|---|
| 1 | Dentro de un hilo, pulsar el proyecto o «Conversación» no regresa al chat principal; solo la flecha. En la prueba un encargo se fue al hilo equivocado | Regresar al chat del proyecto, y que la caja diga a quién se escribe |
| 2 | OpenPencil sale «lista» en las tres IAs, pero crear un archivo falla con «forbidden path»: su app solo guarda donde la persona le dio permiso. En la conversación solo se lee «Falló» | Enseñar la razón y explicar el paso en la [guía de conectores](../guias/conectores.md) |
| 3 | Se permitió a Codex instalar las librerías y falló: su encierro no tiene internet. Las copias de los hilos nacen sin librerías, así que no se puede probar nada | Avisarlo antes de permitir, y ofrecer instalarlas al abrir el hilo |
| 4 | «Terminar y entregar» manda el resumen, pero el archivo se queda en la copia y no lo avisa, ni siquiera cuando está sin guardar en Git. Hubo que pedirle a la IA del chat que juntara las ramas | Un «Juntar con el proyecto» local, y avisar de lo que no se ha guardado |
| 5 | En Auto, casi todo comando pide permiso aunque solo lea, con el motivo «No se pudo comprobar qué hace este comando». Antigravity pidió más de 50 seguidos para una sola tarea | Reconocer lo que solo lee, y poder permitir un programa durante un hilo |

### Media

| # | Qué pasa |
|---|---|
| 6 | La IA principal pide permiso para leer los informes que hicieron sus propios hilos |
| 7 | «No permitir» no deja decir por qué ni qué hacer en su lugar |
| 8 | Antigravity no puede guardar en Git, ni en su hilo ni en el chat principal, y le pide a la persona usar la terminal |
| 9 | «Configurar aquí» copia el conector y calla que el original usa una variable. Tampoco hay dónde escribir un valor que no es secreto, como una carpeta |
| 10 | «Te necesita» dice que un pipeline espera el visto bueno, pero su botón abre el hilo, y ahí no hay cómo darlo ni se ve en qué paso va. Está en «Pipelines» |
| 11 | Una imagen del proyecto que la IA enseña en su respuesta sale como «Imagen sin cargar». Bloquear las de internet está bien; las del proyecto deberían verse |
| 12 | OpenPencil busca sus letras en internet. En el encierro de Codex no puede, así que el mismo diseño sale con otra letra según la IA |
| 13 | Claude pide permiso para leer la salida larga de su propio comando |
| 14 | Con una sola IA en el proyecto, «Quién sigue si se agota» dice que ninguna otra tiene cuota, aunque sí la tienen: no están en el proyecto |

### Menor

| # | Qué pasa |
|---|---|
| 15 | El diálogo de carpeta sale en inglés, «Select Folder» |
| 16 | En «Buscar», las skills salen repetidas, una por cada IA |
| 17 | Las descripciones de conectores y skills salen en inglés y muy largas |
| 18 | En la conversación se ven nombres técnicos, como `ToolSearch: select:mcp__malacate__…` |
| 19 | Al proponer hilos se elige la IA de cada parte, pero no su modelo ni su esfuerzo |
| 20 | En las tablas de la conversación, la primera columna se aprieta y parte palabras |
| 21 | El mensaje escrito a media tarea espera a que acabe el turno, y no lo dice |
| 22 | En el mapa de Trabajo, una línea cruza el nombre de un hilo |
| 23 | Salir de «Programar» a medio llenar pierde lo escrito sin avisar |
| 24 | Al negar un comando que guarda en Git y además borra, el paso «Construir» se da por hecho con el trabajo sin guardar |
| 25 | En la comparación a ciegas, cambiar la primera IA cambia sola la segunda |
| 26 | «Archivos que hicieron las IAs», dentro de un hilo, enseña los de todo el proyecto |
| 27 | «Seguir por otro camino» se encima en la última línea de la respuesta, y el hilo que abre se llama «Chat del proyecto (2)» |
| 28 | La terminal de un hilo no avisa que la IA sigue ejecutando algo en la misma carpeta |

También lo pidió MiguelRumbo al ver la app, y ya está: la carpeta es siempre la del proyecto y cada hilo enseña su rama; las líneas largas se ajustan a la ventana; en Cambios, cada archivo se abre debajo de su nombre sin mover la lista; y «Conectores y skills» está en la barra.

La prueba de pantalla `rf_46_pedir_ahora_manda_la_nota…` fallaba porque esperaba 1 s algo que la app consulta cada 2 s. Corregida.

## Lo que sí funcionó con IAs reales

- Agregar el proyecto, encender IAs y ver su cuota real.
- Encontrar conectores y skills que ya tenía Claude, sin copiar el que lleva una clave.
- Proponer tres hilos, abrirlos juntos y repartirlos solos entre Codex y Antigravity. El cuarto esperó su lugar y arrancó solo.
- «Te necesita» con los permisos de todos los hilos.
- Un agente con oficio («Cuida»), detener, continuar y retirar un mensaje en espera.
- Que Claude dibuje en OpenPencil: con su programa de terminal, no con el conector.
- Terminal, Cambios, mapa de Trabajo, Memoria y Consumo con datos reales.
- Leer un repositorio privado de GitHub, sin publicar nada.
- Agenda: el trabajo empezó solo a su hora.
- Quitar permisos permanentes desde Ajustes.
- Cuatro hilos de diseño repartidos entre las tres IAs, sin pisarse. Las tres respetaron una regla que Claude propuso guardar en Memoria: no borrar lo dibujado.
- Un pipeline de punta a punta, hasta antes de publicar: Antigravity planeó, Claude construyó y Codex revisó. El arreglo pasa 342 pruebas, tipos y estilo.
- Ayudantes: Antigravity pidió uno, la app eligió a Codex «porque revisa un modelo de otra empresa» y juntó los dos resultados.
- Comparar dos IAs a ciegas y elegir.
- Pasar el chat principal de Claude a Antigravity a media tarea: siguió sin repetirle nada y dejó las pantallas de las tres IAs como una sola app.
- «Seguir por otro camino»: abre un hilo con su copia y toda la historia, sin gastar mensajes.
- La lista de respaldos.

## Qué quedó hecho de Trip-Rank

En la copia, rama local `docs/rediseno`, sin publicar: tres informes (código, pantallas y apps parecidas), cinco archivos de OpenPencil y 15 imágenes finales. El arreglo de «Error al elegir destino» está en su hilo, sin guardar en Git y detenido antes de publicar.

## Sin probar

Cambio de IA por falta de cuota, pegar imágenes, volver a un respaldo, publicar en GitHub, nube, contraseñas, navegador y Windows.

## Cómo repetirla

Abrir la app con `MALACATE_DATOS` en una carpeta nueva y agregar una copia del proyecto. Con los datos de siempre no: esta rama los actualiza y `main` ya no podría leerlos.
