# Calificación de lo que hay

- Fecha: 2026-12-24, sobre la rama `feat/etapas-3-en-adelante`. Primera vuelta en `46f9b06`; esta es la tercera, con lo que se hizo después
- La puso Claude leyendo el código, las pruebas y la [bitácora](BITACORA.md). Falta la opinión de quien la usa.

**Cómo se califica:** del 0 al 10, según lo que ya se vio funcionar.

| Tope | Cuándo |
|---|---|
| 5 | Solo con imitaciones: IAs simuladas o respuestas guardadas |
| 7 | Con lo real, pero en un solo sistema o pocas veces |
| 9 | Uso diario, en Linux y Windows |

## Lo que existe

| Función | Nota | Por qué | Qué la sube |
|---|---|---|---|
| Relevo entre IAs | 7 | Claude → Codex → Antigravity continuaron una tarea real | Ver un límite que se agota de verdad |
| Motor de las tres IAs | 7 | 11 mensajes reales; detener, negar y retomar funcionan | «Acceso completo» y archivos adjuntos con las reales; Antigravity solo trabaja en Linux |
| Permisos | 7 | Negar frenó pruebas y publicaciones reales | Una IA que no pida permiso sigue siendo un riesgo: medir cuáles acciones no avisa cada una |
| Cambios y copias de Git | 7 | Se prueba con Git de verdad, también con repositorios hostiles | Un proyecto grande suyo y Windows |
| Terminal | 7 | Una de verdad por hilo, vista en la ventana | Windows y macOS |
| Datos guardados | 7 | Se guarda antes de actuar, sobrevive a un cierre a la fuerza y se vuelve a un respaldo, también con la base dañada | Windows, y una semana de uso real; no va cifrada |
| Vista previa con notas | 6 | Señalar, juntar notas o pedir el cambio en el momento, y la página se recarga al terminar la IA. En Linux la nota lleva cómo se ve | Que una IA real la aproveche; la imagen en Windows y macOS |
| Navegador que la IA controla | 5 | Abre, lee, pulsa y escribe en su ventana vacía; en internet pregunta cada paso y se puede tomar el control. Resistió una página hostil | Un sitio de internet de verdad, IAs reales y sitios que rechazan ventanas incrustadas |
| Banco de contraseñas | 5 | La IA pide entrar y Malacate escribe la clave; se buscó en la conversación, la base y los registros y no está. Con páginas y claves de mentira | Un sitio de verdad, y que otra persona revise el cifrado |
| Usar otras apps | 5 | En Blender de verdad hizo y guardó una casa con ratón y teclado, y un faro por su conector. Quien daba los pasos era Claude al construirlo o una IA simulada, en Linux con X11. En Windows, solo una ventana de prueba | Las tres IAs desde Malacate, su Windows y leer los botones |
| Lo que ofrecen las CLI | 5 | Preguntas con botones, texto en vivo, imágenes, formato fijo, seguir por otro camino y sus revisores, con IAs simuladas | Que las reales contesten como dice su documentación |
| Agenda | 5 | Dos trabajos empezaron solos a su hora | IAs reales y computadora dormida; no funciona con la app cerrada |
| Hilos en paralelo | 5 | Es lo más probado (145 pruebas), pero con IAs simuladas | Varios hilos reales a la vez |
| Reparto y ayudantes | 5 | Se ve quién y por qué; cada uno queda limitado | Que las IAs reales sepan pedirlos y no de más |
| Memoria | 5 | Se propone, se acepta, se busca y se borra | Ver si una IA real propone cosas útiles; arrastrar archivos |
| Consumo y cuotas | 5 | Lee y suma bien lo simulado | Sus registros reales; los precios se actualizan a mano |
| Comparar a ciegas | 5 | Elige sin saber quién fue | Dos IAs reales en la misma tarea |
| Pipelines | 5 | Se detienen por el visto bueno y no publican solos | Revisiones reales que terminen con un veredicto claro |
| Agentes | 5 | Mismo agente para las tres IAs | Que las reales pidan al adecuado |
| GitHub | 5 | Completo con respuestas guardadas; un pull request se pasa a un hilo con lo que ya trae | Un repositorio de prueba |
| Conectores y skills | 5 | De punta a punta con conectores de mentira, de este equipo y de internet | Uno real; los de internet que piden entrar con una cuenta no se pueden usar todavía |
| Aprendizaje | 5 | Solo cuenta hechos y todo se deshace; sus umbrales se [midieron con personas inventadas](investigacion/2026-12-24-umbrales-del-aprendizaje.md) y se corrigieron dos lecciones falsas | Unas semanas de uso real |
| Mandar a la nube de una IA | 4 | Enseña qué sale, pide permiso y solo va lo publicado; probado con un programa de mentira | Mandar uno real con cada cuenta |
| Facilidad de uso | 5 | Se intentó tronar en 19 vistas con clics y datos al azar, y se corrigió lo que salió ([pruebas](investigacion/2026-12-24-pruebas-para-tronarla.md)) | Que la use una persona varios días; un lector de pantalla |
| Rapidez | 6 | Con 93 hilos casi todo contesta en 40 ms; el mapa, en 1.4 s ([medidas](investigacion/2026-12-24-rendimiento.md)) | Medirla en su PC con sus proyectos |
| Windows y macOS | 2 | El código encaja en Windows; nadie la ha abierto | Abrirla ahí |

Promedio: 5.4, con 26 funciones. La primera vuelta dio 5.4 con 20 y la segunda, 5.4 con 23: lo nuevo entra abajo, porque tampoco se ha visto con lo real. Casi todo se queda en 5 por la misma razón: falta usarlo con IAs reales.

## Lo que no existe

| Función | Qué hay hoy |
|---|---|
| Teléfono | Va al final; falta decidir si se abre la red de casa |
| Sincronizar con una nube | Decidido qué viajaría y qué no ([ADR 0034](adr/0034-respaldos-y-que-viajaria.md)); falta elegir la nube |

## Qué tan lista está la base para una nube

**Ya está:** un solo archivo, cada módulo con sus tablas y migraciones, la conversación como lista de hechos que solo crece ([ADR 0004](adr/0004-registro-de-eventos.md)), respaldos, y cada tabla con su decisión de si viaja.

**Falta, y se hace al elegir la nube:** identificadores únicos entre equipos, rastro de lo borrado, cifrar antes de enviar y elegir qué proyectos nunca salen. Dejarlo para entonces no pierde datos.

## Lo que sigue, en orden

1. **Con la persona:** validar en su PC, y después pull request, IAs reales y GitHub real. Es lo que más sube la calificación: casi todo lo que está en 5 espera eso.
2. **Una mirada ajena** al cifrado del banco, antes de guardar claves de verdad.
3. **Al final:** teléfono.
