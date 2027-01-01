# 0072: Una app más simple, con imagen, vidrio y luz

- Estado: propuesto; el diseño lo aprobó [MiguelRumbo] el 2027-01-01
- Fecha: 2027-01-01
- Decisores: [MiguelRumbo] la dirección visual, que se simplifique «visualmente y funcionalmente», retirar «Mandar a la nube» y el fondo tejido, y construirlo todo; [Claude] cómo se juntan las pantallas y cómo se dibuja el vidrio
- Afecta a: app, nucleo, ajustes 0.17.0, hilos 0.33.0, terminal 0.3.0, git 0.11.0, github 0.6.0, avisos 0.10.0
- Reemplaza: [0035](0035-mandar-a-la-nube-de-una-ia.md) completo, y las pantallas que describen los anteriores

## Contexto y problema

La app creció por etapas y cada una sumó su pantalla: 42 pantallas y apartados, 62 opciones, 9 accesos fijos en la barra y unas 240 palabras por pantalla. Lo mismo se prendía en dos lados. En sus palabras: «como creció bastante ya había muchas opciones, texto, configuraciones, entre otras cosas y es abrumador».

## Opciones consideradas

1. **Cambiar solo la apariencia.** Deja el problema igual.
2. **Un modo sencillo y otro avanzado.** Dos apps que mantener, y nadie sabe en cuál está lo que busca.
3. **Juntar lo que responde la misma pregunta**, dejar un buen valor de fábrica donde se pueda y esconder en «Más» lo que se usa poco.

## Decisión

La 3, con 26 pantallas y 37 opciones. El detalle de cada pantalla está en [`app`](../modulos/app.md) y el de la apariencia en el [sistema visual](../../.interface-design/system.md).

### Lo que se junta

- **Inicio** responde «¿qué me espera?»: reúne «Te necesita», «En marcha» y la Agenda.
- **Cada proyecto** tiene cuatro partes (Conversación, Trabajo, Contexto y Equipo) y sus ajustes.
- **Cada hilo** tiene Conversación, Cambios, Vista previa y Terminal. Los detalles están en «Más».
- **Permisos** es una sola pantalla: hasta dónde alcanzan, cuándo preguntan, lo que siempre pregunta y las Excepciones, donde están las once listas que antes vivían separadas.
- **Ajustes** tiene General, Herramientas, Contraseñas, y Datos y versión. Cada interruptor está en un solo lugar.
- **Cada pantalla abre con una frase**: lo que hay que saber o decidir. Una sola acción principal.

### Lo que no cambia

- Nada de lo que hoy pregunta o se detiene dejó de hacerlo, ni pasó a «Avanzado».
- En Excepciones, cada renglón dice de qué clase es y qué permite. Se guardan donde siempre, cada una con su regla: lo que se juntó es la pantalla.
- Los datos y ajustes de la 0.4.0 se abren igual. Lo que tenía un valor propio lo conserva, aunque ya no sea uno de los que se ofrecen: 5 hilos a la vez siguen siendo 5.

### Lo que pasa a ser automático, y lo que se respeta

- **Seguir solo cuando vuelva la cuota** queda encendido para los proyectos nuevos, con «No esperar» en el aviso. Donde la persona lo había apagado sigue apagado, y ahí se ve el interruptor: encenderlo gastaría cuota sin que ella lo supiera.
- **El comando que prepara la copia** se ofrece al abrir el primer hilo. El que ya estaba escrito se conserva.

### Se retira «Mandar a la nube»

Subía código a otro servidor, y [MiguelRumbo] decidió quitarla. Se van el módulo `nube`, su pantalla, sus órdenes y lo que solo ella usaba en `git`, `github` y `terminal`.

- **Lo que ya se mandó sigue en la cuenta de cada IA.** Malacate no lo detiene ni lo borra. Si había algo, Inicio lo dice una vez, con el enlace de cada uno.
- Las tablas `nube_permitidas` y `nube_mandados` se conservan esta versión, para ese aviso. Se borran en la siguiente.
- La carpeta temporal `nube` de los datos se borra al abrir, porque podía traer una copia del código.

### La imagen y el vidrio

- Cinco fondos propios (Sierra, Tierra, Pradera, Ciudad y Costa), cada uno con cuatro luces que siguen la hora del equipo. También se puede fijar la hora o no usar imagen. El tejido se va: quien lo tenía pasa a Sierra; quien eligió «Liso», a sin imagen.
- **El vidrio no se calcula al dibujar.** `backdrop-filter` obliga a desenfocar en cada cuadro. Como la imagen no se mueve, viaja ya desenfocada, muy chica, y cada tarjeta enseña su pedazo con `background-attachment: fixed`.
- Con «Menos transparencia» en el sistema, las tarjetas son lisas. Si el equipo va lento, el vidrio se apaga solo, si la persona deja ese ajuste; también se puede apagar siempre.

### Segunda vuelta: cinco reglas, una pestaña y las transiciones

[MiguelRumbo] probó la primera versión el 2027-01-01 y pidió que lo de «Más» en un hilo fuera una pestaña que se pliega, cinco reglas de diseño y diez transiciones por nombre «solo las que apliquen». El detalle está en el [sistema visual](../../.interface-design/system.md).

- **El color de cada IA ya no la identifica siempre: dice que está trabajando.** Él pidió un solo acento y los demás colores solo para estados. Había hasta cinco colores a la vez en una pantalla en reposo. El nombre de la IA está siempre escrito.
- **Vuelve arrastrar las reglas de Reparto**, que este rediseño había quitado, y se suma en los pasos de un pipeline.
- **La cortina de claro a oscuro no usa `document.startViewTransition`**: cierra la ventana en WebKitGTK ([L-0041](../LECCIONES.md)).
- **El carrusel usa escala, no perspectiva**: sin tarjeta gráfica, WebKit no dibuja la tercera dimensión.

## Consecuencias

- **Las imágenes suman unos 4 MB al instalador.**
- Un antepasado de una tarjeta no puede llevar `transform` ni `filter`: el vidrio dejaría de coincidir con la imagen.
- Los mapas de la Tierra son de la NASA. Se tomaron de three-globe (MIT), porque desde la nube no se pudo llegar a la NASA. Sus [condiciones](https://www.nasa.gov/nasa-brand-center/images-and-media/) piden nombrarla como fuente y no sugerir que respalda un producto. El crédito está en Ajustes, Datos y versión. **Para usarla en publicidad hay que revisarlo otra vez.**
- Se fueron, porque casi nadie los necesitaba o porque hay otro camino: el panel lateral que se ensanchaba, la vista de un solo día en la Agenda y el nombre que cada IA le da a sus modos.
- Una pantalla o un ajuste nuevo primero busca dónde cabe. Las reglas para que no vuelva a crecer están en el [sistema visual](../../.interface-design/system.md).
