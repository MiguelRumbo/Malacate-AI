# Probar la rama `feat/etapas-3-en-adelante`

Para verla en tu computadora con **IAs, GitHub y consumo inventados**. No gasta mensajes, no toca GitHub y guarda sus datos aparte de los tuyos.

## Abrirla

Cierra primero la ventana de Malacate si la tienes abierta. En la carpeta del proyecto:

**Windows, en PowerShell.** Nadie la ha abierto ahí todavía: aquí solo se comprobó que el código encaja.

```powershell
git fetch; git switch feat/etapas-3-en-adelante; git pull
npm --prefix app ci --ignore-scripts
npm --prefix app run build
$env:MALACATE_DATOS = "$HOME\malacate-prueba"; $env:MALACATE_SIMULADO = "1"
cargo run -p malacate
```

**Linux y macOS:**

```bash
git fetch && git switch feat/etapas-3-en-adelante && git pull
npm --prefix app ci --ignore-scripts && npm --prefix app run build
MALACATE_DATOS="$HOME/malacate-prueba" MALACATE_SIMULADO=1 cargo run -p malacate
```

La ventana debe llamarse «Malacate (simulado)». Las copias de los hilos quedan en la carpeta `Malacate` de tu usuario, como siempre.

**No quites `MALACATE_DATOS`.** `XDG_DATA_HOME`, que esta guía usaba antes, solo sirve en Linux: en Windows y macOS no se toma en cuenta. La rama guarda los datos de una forma más nueva: si la abres con tus datos de siempre, la versión de `main` ya no podrá leerlos. Así quedan en `malacate-prueba`, una carpeta aparte que puedes borrar después.

Si Git dice que tienes cambios sin guardar, no sigas: guárdalos antes o pídele a tu sesión que lo haga.

Úsala con un proyecto de prueba que tenga Git. Las IAs simuladas solo escriben un archivo, `malacate-demo.md`, y solo en la copia de un hilo.

## Qué escribir para ver cada cosa

| Escribe algo que lleve… | Pasa… |
|---|---|
| `cambia` | cambia un archivo, si es en un hilo |
| `publica` o `comando` | pide permiso |
| `largo` | responde despacio, para probar Detener |
| `cuota` | se queda sin cuota y sigue otra IA |
| `espera` | se queda sin cuota por 12 segundos |
| `falla` | se detiene con un error |
| `ayuda` | pide dos ayudantes |
| `divide` | propone abrir dos hilos |
| `recuerda` | propone algo para la memoria |
| `conector` | usa un conector, si ya diste uno a esa IA |
| `pregunta` o `pregunta algo corto` | te pregunta con botones y sigue con lo que contestes |
| `skill` | usa una skill, un plugin y un conector inventados, para verlos en Consumo |
| `navega localhost:3000 escribe 2 hola pulsa 3` | abre esa página en su ventana y hace eso con los elementos 2 y 3 |
| `ventana pulsa 200 150` | te pide una ventana y pulsa ahí ([guía](usar-otras-apps.md)). El ratón es de verdad |
| `corrige` | en un pipeline, la revisión pide cambios |

## Recorrido de diez minutos

1. **Hilos:** «Abrir hilo» con el objetivo «cambia el botón». Mira en la lista cómo va y abre **Cambios** a la derecha.
2. **Comparar:** «Abrir hilo», marca «Lo hacen dos IAs…» y escribe «cambia el color». Elige entre A y B.
3. **Agentes:** Equipo, Agentes. Toca «Revisa» y «Pedirle algo».
4. **Pipelines:** «Cambio con revisión», Iniciar, objetivo «cambia el botón y corrige». Aprueba el plan y después el cambio.
5. **Memoria:** en la conversación escribe «recuerda» y ve a Contexto. Ahí puedes aceptar la propuesta o pulsar «Ensayar antes».
6. **Integraciones:** Equipo, Integraciones. Enciende «Pedidos de prueba», toca los nudos de Claude y Codex, y en la conversación escribe «usa el conector». «Buscar» enseña conectores inventados.
7. **GitHub, Navegador y Consumo:** los datos son inventados. En Navegador, si tienes una página corriendo en `localhost`, señala algo en ella: la nota lleva su imagen, y la puedes quitar.
8. **Navegador de la IA:** en un hilo escribe «navega localhost:3000» con el puerto de una página tuya, y pulsa «Tomar el control». Con «navega https://example.com» te pregunta antes de abrir. La página es de verdad; solo la IA es simulada.
9. **Imágenes y preguntas:** en un hilo, pega una captura en la caja o usa su botón, y mándala. Después escribe «pregunta algo» y contesta con los botones.
10. **Otro camino:** pasa el cursor sobre un turno terminado y pulsa «Seguir por otro camino». Se abre otro hilo con la conversación y los archivos hasta ahí.
11. **Revisión:** en un hilo con cambios, panel derecho, Cambios, «Pedir una revisión».
12. **Terminal:** en un hilo, panel derecho, Terminal, «Abrir terminal aquí». **Esta sí es de verdad**, también con las IAs simuladas: lo que escribas se ejecuta en la carpeta del hilo.
13. **Agenda:** Programar, elige «Una sola vez», hoy, dos minutos después de la hora que sea. Deja la app abierta y mira cómo empieza. Si escribes «publica la rama» en modo Auto, espera en «Te necesita».
14. **Contraseñas:** Ajustes generales, Contraseñas. Crea el banco y agrega una **de mentira** para una página tuya de este equipo que pida entrar, como `localhost:3000`. Escribe «navega localhost:3000/entrar entra», con tu dirección: eliges con cuál, Malacate la escribe y a la IA le llega tapada.
15. **Pull request a un hilo:** GitHub, abre uno y pulsa «Pasarlo a un hilo». Deja marcado que empiece con lo que ya trae.
16. **Nube:** enciéndela en Ajustes generales, GitHub y vista previa. En un hilo pulsa «Nube», permítelo y manda un encargo. Es un programa de mentira: solo repite lo que recibió. **Con las IAs reales sí sube tu rama a esa empresa.**
17. **Consumo por skill y MCP:** en la conversación escribe «usa una skill», con Claude y luego con Antigravity. Ve a Consumo, «Skills y MCP», y toca el nombre de una: dice en qué proyecto y quién la usó. Con Antigravity los tokens dicen «No disponible», porque esa IA no los informa.

## Qué mirar

- ¿Se entiende cada texto sin que nadie te lo explique?
- ¿Algo te estorba o te falta en la lista de hilos o en el panel derecho?
- Prueba también **agregar otro repositorio** en Trabajo: el diálogo para elegir carpeta no se pudo probar en la nube.

## El archivo de diseño

`diseno/malacate.fig` ya trae ocho láminas más, de la 29 a la 36, al final de la página «Pantallas». Se escribieron sin OpenPencil y **nadie lo ha abierto ahí todavía**. Ábrelo y mira la 29 y la 36. Si falla o algo se ve mal, el de antes está a salvo:

```bash
git show origin/main:diseno/malacate.fig > malacate-anterior.fig
```

## Tu consumo de antes

Con las IAs simuladas, estos datos son inventados. Para ver los tuyos, abre la rama **sin** `MALACATE_SIMULADO`:

```powershell
# Windows
Remove-Item Env:MALACATE_SIMULADO -ErrorAction Ignore
$env:MALACATE_DATOS = "$HOME\malacate-real"
cargo run -p malacate
```

```bash
# Linux y macOS
MALACATE_DATOS="$HOME/malacate-real" cargo run -p malacate
```

1. Agrega un proyecto en el que ya hayas usado Claude o Codex.
2. Ve a Consumo y busca lo anterior a Malacate. Primero enseña qué hay; sumarlo es otro botón.

No gasta mensajes mientras no le escribas a ninguna IA. Toma solo números, fechas y el modelo; tus conversaciones no se guardan ni se muestran. Si dice que algo «no se entendió», avísame: el formato de Codex solo se probó con registros inventados.

## Volver a como estabas

```bash
git switch main
```
