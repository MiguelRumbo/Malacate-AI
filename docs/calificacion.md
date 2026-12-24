# Calificación de lo que hay

- Fecha: 2026-12-24, sobre la rama `feat/etapas-3-en-adelante` (`46f9b06`)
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
| Motor de las tres IAs | 7 | 11 mensajes reales; detener, negar y retomar funcionan | «Sin freno» y archivos adjuntos con las reales; Antigravity solo trabaja en Linux |
| Permisos | 7 | Negar frenó pruebas y publicaciones reales | Una IA que no pida permiso sigue siendo un riesgo: medir cuáles acciones no avisa cada una |
| Cambios y copias de Git | 7 | Se prueba con Git de verdad, también con repositorios hostiles | Un proyecto grande suyo y Windows |
| Terminal | 7 | Una de verdad por hilo, vista en la ventana | Windows y macOS |
| Datos guardados | 7 | Todo queda en una base local, se guarda antes de actuar y sobrevive a un cierre a la fuerza | Copia de respaldo que se haga y se restaure desde la app; no va cifrada |
| Vista previa con notas | 6 | Señalar elementos, juntar notas y enviarlas funciona en Linux | Imagen del elemento y ver el cambio al momento |
| Agenda | 5 | Dos trabajos empezaron solos a su hora | IAs reales y computadora dormida; no funciona con la app cerrada |
| Hilos en paralelo | 5 | Es lo más probado (145 pruebas), pero con IAs simuladas | Varios hilos reales a la vez |
| Reparto y ayudantes | 5 | Se ve quién y por qué; cada uno queda limitado | Que las IAs reales sepan pedirlos y no de más |
| Memoria | 5 | Se propone, se acepta, se busca y se borra | Ver si una IA real propone cosas útiles; arrastrar archivos |
| Consumo y cuotas | 5 | Lee y suma bien lo simulado | Sus registros reales; los precios se actualizan a mano |
| Comparar a ciegas | 5 | Elige sin saber quién fue | Dos IAs reales en la misma tarea |
| Pipelines | 5 | Se detienen por el visto bueno y no publican solos | Revisiones reales que terminen con un veredicto claro |
| Agentes | 5 | Mismo agente para las tres IAs | Que las reales pidan al adecuado |
| GitHub | 5 | Completo con respuestas guardadas | Un repositorio de prueba |
| Conectores y skills | 5 | De punta a punta con un conector de mentira | Uno real. Solo abre programas de este equipo, no conectores por internet |
| Aprendizaje | 4 | Solo cuenta hechos, y todo se deshace | Sus umbrales no están medidos con uso real |
| Facilidad de uso | 4 | Se revisó pantalla por pantalla, nunca buscando romperla | Prueba completa de usabilidad; `App.tsx` y la pantalla de GitHub ya son grandes |
| Windows y macOS | 2 | El código encaja en Windows; nadie la ha abierto | Abrirla ahí |

Promedio: 5.4. Casi todo se queda en 5 por la misma razón: falta usarlo con IAs reales.

## Lo que no existe

| Función | Qué hay hoy |
|---|---|
| Una IA que controle el navegador | Nada. La vista previa solo la usa la persona y solo abre páginas de este equipo |
| Banco de credenciales | Nada. Los conectores guardan el nombre de la variable, nunca la clave |
| Sesiones de nube, escritorio y teléfono | Solo el [alcance](planes/2026-12-24-etapa-6-alcance.md) |
| Sincronizar con una nube | Nada, y la base no está lista (abajo) |

## Qué tan lista está la base para una nube

**A favor:** un solo archivo SQLite, cada módulo con sus tablas y migraciones, y la conversación como lista de hechos que solo crece ([ADR 0004](adr/0004-registro-de-eventos.md)).

**Falta:**
- **Identificadores únicos.** Casi todo se numera 1, 2, 3 en cada equipo: dos computadoras chocarían.
- **Saber qué cambió y qué se borró.** Lo borrado desaparece sin dejar rastro, así que otro equipo lo devolvería.
- **Separar lo que es de un equipo.** Rutas, sesiones de las CLIs y permisos no deben viajar.
- **Cifrar antes de enviar,** y dejar elegir qué proyectos nunca salen.

## Lo que sigue, en orden

1. **Navegador que la IA controla** (6A). En la ventana de páginas que Malacate ya tiene, con perfil vacío: la IA abre, lee, pulsa y escribe, y «Tomar el control» la detiene. No pide librerías ni instalar un navegador. Límite conocido: algunos sitios, como el acceso de Google, no aceptan navegadores incrustados; manejar el Chrome instalado queda como segundo paso, porque en la nube no hay uno con qué probarlo.
2. **Notas sobre los elementos:** con imagen del elemento, y ver el cambio en cuanto la IA lo guarda.
3. **Banco de credenciales:** primero los riesgos y su ADR. La IA pide «entra a este sitio», la persona aprueba y Malacate escribe la clave; la IA nunca la ve.
4. **Tronar la app:** usabilidad y seguridad en la ventana real, y arreglar lo que salga.
5. **Rendimiento,** medido antes y después.
6. **Base lista para sincronizar,** sin conectar ninguna nube.
7. **Con la persona:** validar en su PC, y después pull request, IAs reales y GitHub real. Es lo que más sube la calificación.
8. **Al final:** nube, escritorio y teléfono.

**Librerías que pediría el banco:** `argon2`, para convertir la contraseña maestra en una llave, y `chacha20poly1305`, para cifrar. Escribir cifrado propio no es opción. Pide el sí de MiguelRumbo.
