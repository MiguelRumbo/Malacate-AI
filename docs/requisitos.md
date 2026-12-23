# Requisitos

- Estado: **propuesto**, 2026-12-23
- `RF`: lo que la app hace. `RNF`: cómo debe comportarse.
- Cada requisito tiene un módulo dueño. Su prueba se nombra con el mismo código, por ejemplo `rf_12_…`.

## Etapa 0: prueba real

| Código | Requisito | Módulo | Se cumple cuando… |
|---|---|---|---|
| RF-01 | Enviar un mensaje real a cada CLI y leer su respuesta conforme llega | motores | Las tres responden y se guarda una muestra sin datos privados para las pruebas |
| RF-02 | Reconocer el fin de turno, el error y el límite de cada CLI | motores | Un texto que solo *menciona* un límite no se confunde con uno real |

## Etapa 1: continuidad

| Código | Requisito | Módulo | Se cumple cuando… |
|---|---|---|---|
| RF-10 | Registrar un proyecto a partir de una carpeta | proyectos | Dos proyectos no pueden usar la misma carpeta, ni por un enlace simbólico |
| RF-11 | Elegir qué IAs puede usar cada proyecto | proyectos | Una IA no permitida nunca recibe nada, ni en un relevo |
| RF-12 | Conversar en el chat principal | hilos | La respuesta se ve conforme llega y queda guardada |
| RF-13 | Conservar todo mensaje enviado | hilos | Si la IA está ocupada o sin cuota, queda en cola y nunca se pierde |
| RF-14 | Detener una respuesta | hilos | Se conserva lo hecho y no quedan procesos vivos |
| RF-15 | Pasar el hilo a otra IA al llegar al límite | relevo | La siguiente continúa sin que la persona escriba nada |
| RF-16 | Pasar el hilo a otra IA a petición | relevo | Funciona igual que el automático |
| RF-17 | Mostrar qué recibió la IA que entra | contexto | Desde el nudo se abre el paquete exacto que se envió |
| RF-18 | Esperar si ninguna IA permitida tiene cuota | relevo | Se ve la hora del reinicio y el hilo sigue solo |
| RF-19 | Mostrar cuota por cuenta y por ventana de tiempo | relevo | Distingue dato informado, estimado y desconocido |
| RF-20 | Pedir permiso antes de una acción delicada | permisos | La acción no ocurre hasta que se aprueba |
| RF-21 | Guardar reglas de permiso por proyecto | permisos | Aplican igual a cualquier IA; se ven y se quitan |
| RF-22 | Guardar decisiones que toda IA debe conocer | contexto | Aparecen en cada paquete y se pueden editar |
| RF-23 | Encontrar y retomar worktrees a medias | git | Los lista con su estado y abre un hilo sobre el elegido |
| RF-24 | Recuperarse de un cierre inesperado | hilos | Al abrir, todo turno interrumpido queda marcado y se puede continuar |

## Etapa 2: hilos

| Código | Requisito | Módulo | Se cumple cuando… |
|---|---|---|---|
| RF-30 | Proponer hilos desde el chat principal | hilos | La persona ve y ajusta objetivo e IA antes de abrirlos |
| RF-31 | Dar a cada hilo su worktree y su rama | git | Dos hilos nunca escriben en la misma carpeta |
| RF-32 | Trabajar en varios hilos a la vez | hilos | Hay un tope configurable; lo que excede espera su turno |
| RF-33 | Compartir el contexto principal con cada hilo | contexto | El hilo recibe objetivo, decisiones y memoria, no toda la charla |
| RF-34 | Entregar un resumen al terminar | hilos | Aparece en el chat principal con enlace a sus cambios |
| RF-35 | Reunir lo que necesita a la persona | permisos | Una sola lista junta permisos y preguntas de todos los hilos |
| RF-36 | Cerrar un hilo sin perder trabajo | git | No se borra un worktree con cambios sin guardar |

## Etapas 3 a 6: en grandes rasgos

Se detallan antes de empezar cada etapa.

| Código | Requisito | Módulo | Etapa |
|---|---|---|---|
| RF-40 | Ver cambios, ramas, commits y worktrees | git | 3 |
| RF-41 | Ver, crear y actualizar pull requests, revisiones e issues | github | 3 |
| RF-50 | Administrar MCP, skills y plugins de todas las IAs en una vista | capacidades | 4 |
| RF-51 | Definir agentes reutilizables que funcionen con varias IAs | capacidades | 4 |
| RF-52 | Buscar, corregir y borrar la memoria compartida | contexto | 4 |
| RF-60 | Definir y correr pipelines con pasos y aprobaciones | pipelines | 5 |
| RF-61 | Comparar dos IAs en la misma tarea sin ver cuál es cuál | pipelines | 5 |
| RF-70 | Dejar que una IA use un navegador dentro de la app | navegador | 6 |
| RF-71 | Abrir y traer sesiones de nube de cada IA | nube | 6 |
| RF-72 | Controlar ventanas del escritorio | escritorio | 6 |

## Cómo debe comportarse

| Código | Requisito | Se comprueba con… |
|---|---|---|
| RNF-01 | **Local primero:** conversación, memoria y configuración viven en la computadora | Prueba sin red: todo se puede consultar |
| RNF-02 | **Sin credenciales:** la app no lee, guarda ni transmite claves de las IAs | Revisión de seguridad por etapa |
| RNF-03 | **Permiso cerrado por defecto:** ante la duda o un error, no se ejecuta | Pruebas negativas en `permisos` |
| RNF-04 | **Nada se pierde:** se guarda antes de actuar | Pruebas que cierran el proceso a mitad del turno |
| RNF-05 | **Módulos aislados:** ninguno depende de las tripas de otro | Revisión automática de dependencias |
| RNF-06 | **Módulos apagables:** los opcionales se apagan sin romper la app | La app arranca con cada uno apagado |
| RNF-07 | **Pruebas sin gastar cuota:** todo se prueba con motores simulados | Las pruebas pasan sin CLIs instaladas |
| RNF-08 | **Linux y Windows:** primero Ubuntu, después Windows 11 | Compilación y pruebas en ambos |
| RNF-09 | **Conversación larga fluida:** 10,000 eventos sin trabarse | Prueba de rendimiento; el umbral se fija en la etapa 1 |
| RNF-10 | **Accesible:** se usa con teclado, contraste AA y sin depender solo del color | Revisión de cada pantalla |
| RNF-11 | **Español primero:** los textos quedan en un solo lugar para traducirlos | Sin textos sueltos en los componentes |
| RNF-12 | **Datos que evolucionan:** cada cambio de base de datos lleva migración | Prueba que abre una base de la versión anterior |
