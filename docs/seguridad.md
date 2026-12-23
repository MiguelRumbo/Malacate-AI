# Seguridad de Malacate AI

- Estado: **propuesto**, 2026-12-23. Se revisa al cerrar cada etapa.

## Datos que maneja

| Dato | Nivel | Dónde vive | Retención |
|---|---|---|---|
| Código de los proyectos | confidencial | carpetas de la persona | la decide la persona |
| Conversaciones y resultados de acciones | confidencial; pueden traer secretos | SQLite local | hasta que se borre el hilo |
| Memoria y decisiones | confidencial | SQLite local | hasta que se borren |
| Reglas y registro de permisos | interno | SQLite local | mientras exista el proyecto |
| Sesiones de las IAs y GitHub | restringido | en cada programa oficial | **la app no los lee ni los guarda** |

## Fronteras de confianza

Entra algo que no controlamos en: la salida de las CLIs, los archivos del repo, la configuración de Git del repo, los servidores MCP, los textos de GitHub y, más adelante, las páginas web.

Sale información hacia: la empresa de cada IA permitida en el proyecto. **Un relevo envía el contexto a otra empresa.**

## Amenazas y controles

| Flujo | Amenaza | Control | Requisito |
|---|---|---|---|
| Relevo | El contexto llega a una IA no permitida | Una sola función elige y relee las reglas en cada relevo | RF-11 |
| Registrar proyecto | La misma carpeta registrada dos veces evita las reglas | Ruta real única en la base de datos | RF-10 |
| Paquete de contexto | Un archivo o una IA mete instrucciones falsas | Todo lo externo va delimitado como dato | RF-17 |
| Acciones de la IA | Borra, publica o sale de la carpeta | Permiso cerrado por defecto; publicar y borrar siempre preguntan | RF-20 |
| Leer un repo ajeno | Su configuración de Git ejecuta un programa | Desactivar ganchos y monitores al leer | RF-23 |
| Escribir en el proyecto | Un enlace simbólico lleva la escritura a otro lugar | Resolver la ruta real y rechazar lo que salga | RF-31 |
| Abrir un repo ajeno | Sus ganchos o MCP corren sin aviso | Pedir confianza la primera vez | RF-20 |
| Conversación guardada | Un secreto queda escrito en el historial | Detectar y tapar antes de guardar y de relevar | RNF-02 |
| Procesos | Una IA sigue trabajando tras detenerla o cerrar | Cerrar el árbol de procesos y revisar al abrir | RF-14, RF-24 |
| Texto de la IA en pantalla | Contenido que ejecuta código en la ventana | Mostrar como texto, sin HTML crudo; política de contenido estricta | RNF-03 |

## Riesgos abiertos

Nadie los ha aceptado todavía; los decide MiguelRumbo.

- La base local no va cifrada. Quien entre a la sesión del equipo puede leerla.
- La detección de secretos nunca es completa.
- Alguna CLI podría actuar sin consultar a la app, según su propia configuración. Se comprueba en la etapa 0.

## Cumplimiento

- Marco exigido: ninguno por ahora.
- Uso con código del trabajo: **fuera de alcance** hasta aclarar si puede llegar a un modelo externo.
- Antes de distribuirla: revisar los términos de Anthropic, OpenAI y Google.
