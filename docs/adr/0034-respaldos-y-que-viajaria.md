# 0034: Respaldos en este equipo, y qué viajaría a otro

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] que los datos persistan y se puedan sincronizar más adelante; [Claude→MiguelRumbo] las reglas de abajo
- Afecta a: nucleo 0.4.0, respaldos 0.1.0 (nuevo), hilos, app

## Contexto y problema

Todo vive en un archivo de SQLite. Si se dañaba, o una versión nueva lo cambiaba mal, no había regreso. Y para sincronizar algún día hay que saber qué es de la persona y qué es solo de esta computadora.

## Decisión

### Respaldos

1. **Uno al día, solo.** Se guardan los de los últimos siete días que se abrió la app. La ventana no se detiene mientras copia.
2. **Uno antes de que una versión nueva cambie los datos.** Si no se puede hacer, no se cambia nada y la app lo dice.
3. **Volver no pierde nada:** lo de ahora se guarda primero. Una base dañada se aparta entera.
4. **El cambio se hace al abrir,** antes de que nadie use la base. Si se corta a la mitad, empieza de nuevo la próxima vez.
5. **Si la base no abre,** Malacate ofrece volver al último respaldo. Si es de una versión más nueva no lo ofrece: falta actualizar la app.
6. **Un respaldo no guarda un secreto a medio camino.** El mensaje que aún no recibe la IA está intacto en la base; en la copia va tapado.
7. **Lo borrado sigue en los respaldos** hasta que se renuevan. La pantalla lo dice y deja borrarlos.

### Qué viajaría

Cada tabla está anotada en una prueba (`rnf_12_cada_tabla_dice_si_viajaria_a_otra_computadora`): agregar una sin decidirlo no pasa.

| Viaja | Se queda |
|---|---|
| Proyectos (sin su carpeta), hilos, mensajes, eventos, notas, imágenes | Permisos dados: aprobar algo aquí no lo aprueba en otra computadora |
| Decisiones, memoria, agentes, pipelines, citas, comparaciones | Conectores y skills: abren programas de este equipo |
| Consumo, aprendizaje y lo que se borró de ellos | Sesiones de cada CLI, cuotas leídas, rutas de adjuntos y ajustes de la pantalla |

### Lo que se deja para cuando se elija la nube

- **Identificadores únicos.** Hoy cada equipo numera 1, 2, 3. Se pueden poner después en una migración sin perder nada: mientras cada base vive en un solo equipo no hay con qué chocar.
- **Rastro de lo borrado.** Solo hace falta desde la primera sincronización.
- **Cifrar antes de enviar,** con el mismo cifrado del banco ([ADR 0032](0032-banco-de-credenciales.md)), y elegir qué proyectos nunca salen.

## Opciones consideradas

- **Agregar ya identificadores y registro de cambios:** cada escritura costaría más y nadie lo usaría; el servicio que se elija puede pedirlos de otra forma.
- **Copiar el archivo tal cual:** con la app abierta puede quedar a medias.
- **Guardar la base en una carpeta de Drive o Dropbox:** dos equipos abiertos la dañan.
- **Cifrar los respaldos:** no protege más mientras la base al lado no lo esté.

## Consecuencias

- Hasta ocho veces el tamaño de la base en disco, más los que pida la persona. Una muy grande de prueba (360,000 eventos) pesa 114 MB.
- Están en el mismo disco: no protegen si se pierde el equipo. «Guardar en otro lugar» saca una copia.
- No incluyen las imágenes ni los adjuntos, que están en carpetas aparte.
