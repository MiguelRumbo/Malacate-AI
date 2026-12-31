# Arquitectura de Malacate AI

- Estado: **aprobada**, 2026-12-23. Los porqués están en [adr/](adr/).

## Resumen

Una sola app de escritorio dividida en módulos. Cada módulo publica un **contrato**, que es lo que ofrece, y esconde cómo lo hace. Ningún módulo conoce las tripas de otro. En Rust cada módulo es un paquete propio (*crate*), así que el compilador hace cumplir la frontera.

## ¿Dónde está cada cosa?

| Si quieres cambiar… | Ve a… |
|---|---|
| Qué carpeta o qué IAs usa un proyecto | [`proyectos`](modulos/proyectos.md) |
| El chat, los hilos, la cola de mensajes o los resúmenes | [`hilos`](modulos/hilos.md) |
| Hasta dónde alcanza una IA y cómo se cumple | [`aislamiento`](modulos/aislamiento.md) |
| Cómo se habla con Claude, Codex o Antigravity | [`motores`](modulos/motores.md) |
| Quién trabaja, con qué modelo y por qué; las reglas de reparto | [`reparto`](modulos/reparto.md) |
| Qué se manda a la nube de una IA y a cuál | [`nube`](modulos/nube.md) |
| Contraseñas guardadas, su cifrado o quién las usa | [`credenciales`](modulos/credenciales.md) |
| Cuánta cuota queda y cuándo vuelve | [`cuotas`](modulos/cuotas.md) |
| Cuántos tokens y cuánto tiempo se usaron, y su equivalente por API | [`consumo`](modulos/consumo.md) |
| Cómo una IA pide ayudantes | [`delegacion`](modulos/delegacion.md) |
| Qué aprende la app de tu uso y qué ajusta sola | [`aprendizaje`](modulos/aprendizaje.md) |
| Qué sabe una IA al empezar; archivos adjuntos, instrucciones y memoria | [`contexto`](modulos/contexto.md) |
| Qué puede hacer una IA sin preguntar | [`permisos`](modulos/permisos.md) |
| Ramas, worktrees, cambios y rescates | [`git`](modulos/git.md) |
| Avisar de una versión nueva e instalarla | la busca [`github`](modulos/github.md); la instala [`app`](modulos/app.md) |
| Pull requests, issues y publicar | [`github`](modulos/github.md) |
| Agentes con instrucciones propias | [`agentes`](modulos/agentes.md) (etapa 4) |
| Qué archivos para IAs trae un proyecto, qué dicen y quién los lee | [`instrucciones`](modulos/instrucciones.md) |
| Conectores (MCP) y skills | [`capacidades`](modulos/capacidades.md) (etapa 4) |
| Trabajar por pasos, con paradas | [`pipelines`](modulos/pipelines.md) (etapa 5) |
| Comparar dos IAs sin saber cuál es cuál | [`comparaciones`](modulos/comparaciones.md) (etapa 5) |
| Vista previa y señalar elementos; más adelante, que una IA la controle | [`navegador`](modulos/navegador.md) (etapas 3 y 6) |
| Trabajo que empieza solo a su hora | [`agenda`](modulos/agenda.md) |
| Una terminal para la persona | [`terminal`](modulos/terminal.md) |
| Qué extensiones hay y cómo agregar una | [`extensiones`](modulos/extensiones.md) |
| Contenedores | [`docker`](modulos/docker.md) |
| Conexiones y consultas a bases de datos | [`bases`](modulos/bases.md) |
| Nube o escritorio | `nube`, `escritorio` (etapa 6) |
| Colores, tipografía o componentes | `app/src/ui` y [`.interface-design/system.md`](../.interface-design/system.md) |
| Arranque, base de datos, configuración o eventos | `nucleo` |

## Contexto

```mermaid
flowchart LR
  P([Persona]) --> M[Malacate AI]
  M --> C[Claude Code]
  M --> X[Codex]
  M --> A[Antigravity]
  M --> O[OpenCode]
  M --> K[GitHub Copilot]
  M --> G[Repos locales]
  M --> H[GitHub]
```

Las IAs son sus programas oficiales, instalados y con sesión iniciada por la persona.

## Partes de la app

```mermaid
flowchart TB
  UI["app/src · pantallas<br/>React y TypeScript"] -->|comandos| T["app/src-tauri · puente<br/>sin lógica de negocio"]
  T -->|eventos| UI
  T --> K["nucleo<br/>registro, eventos, configuración"]
  K --> MOD["módulos"]
  MOD --> DB[(SQLite local)]
  MOD --> CLI["CLIs de IA, git, gh"]
```

## Carpetas previstas

```text
malacate-ai/
├── crates/
│   ├── nucleo/           registro de módulos, eventos, configuración, base de datos, errores
│   ├── contratos/        un archivo por módulo: tipos, servicios y eventos
│   └── modulos/
│       ├── proyectos/
│       ├── hilos/
│       ├── aislamiento/
│       ├── motores/
│       │   └── src/adaptadores/   claude, codex, antigravity, simulado
│       ├── credenciales/
│       ├── cuotas/
│       ├── reparto/
│       ├── delegacion/
│       ├── aprendizaje/
│       ├── consumo/
│       ├── contexto/
│       ├── permisos/
│       ├── git/
│       ├── github/
│       ├── navegador/
│       ├── nube/
│       ├── extensiones/
│       ├── docker/
│       ├── bases/
│       ├── terminal/
│       ├── agenda/
│       ├── agentes/
│       ├── capacidades/
│       ├── instrucciones/
│       ├── pipelines/
│       └── comparaciones/
├── app/
│   ├── src-tauri/        arma los módulos y expone comandos
│   └── src/
│       ├── ui/           componentes sin lógica: botón, hebra, nudo…
│       ├── textos/       todos los textos de pantalla
│       └── modulos/      una carpeta por módulo, con el mismo nombre que en Rust
├── diseno/               pantallas de OpenPencil e imágenes
└── docs/
```

El mismo nombre se usa en Rust, en la pantalla, en los documentos y en los commits. Quien busque «reparto» encuentra todo con esa palabra.

## Reglas de dependencia

1. Un módulo solo depende de `nucleo` y `contratos`.
2. `contratos` no depende de ningún módulo y no contiene lógica.
3. Solo `app/src-tauri` conoce los módulos concretos: ahí se ensamblan.
4. La pantalla habla con el puente y nunca con archivos, Git o CLIs.
5. Cada módulo es dueño de sus tablas. Nadie lee las de otro.
6. Las llamadas van en un sentido, sin ciclos.

La regla 1 se vigilará con una prueba que lee los `Cargo.toml`; la 4, con una regla de lint. Ambas entran en el primer plan.

```mermaid
flowchart LR
  hilos --> proyectos
  hilos --> reparto
  hilos --> cuotas
  navegador --> credenciales
  hilos --> contexto
  hilos --> permisos
  hilos --> git
  hilos --> motores
  reparto --> cuotas
  reparto --> motores
  cuotas --> motores
  delegacion --> hilos
  aprendizaje --> hilos
  aprendizaje --> consumo
  consumo --> hilos
  aprendizaje --> cuotas
  aprendizaje --> proyectos
  github --> git
  nube --> git
  nube --> github
  nube --> terminal
  pipelines --> hilos
  agenda --> hilos
  agenda --> pipelines
  hilos --> capacidades
  hilos --> navegador
  capacidades --> permisos
  hilos --> instrucciones
  instrucciones --> permisos
  instrucciones --> agentes
  instrucciones --> motores
  instrucciones --> cuotas
  instrucciones --> consumo
  instrucciones --> proyectos
  hilos --> extensiones
  extensiones --> docker
  extensiones --> bases
  motores --> aislamiento
  capacidades --> aislamiento
  pipelines --> aislamiento
```

Las líneas punteadas son etapas posteriores.

## Módulos

| Módulo | Ofrece | Usa | Apagable | Etapa |
|---|---|---|---|---|
| `nucleo` | registro, eventos, configuración, base de datos | nada | no | 1 |
| `aislamiento` | lo que el sistema no deja hacer a una IA, un conector o un comando | nada | con el modo Abierto, por proyecto | 6 |
| `motores` | sesiones con cada IA | `aislamiento` | cada motor por separado | 0 |
| `proyectos` | proyectos y sus reglas | nada | no | 1 |
| `permisos` | decidir si una acción procede | nada | no | 0–1 |
| `contexto` | paquete de contexto y memoria | nada | no | 1 |
| `git` | worktrees, cambios y rescate | nada | no | 1 |
| `credenciales` | contraseñas que la IA no ve | nada | sí, no existe hasta crearlo | 6 |
| `cuotas` | cuánto queda | `motores` | no | 1 |
| `reparto` | quién trabaja y por qué | `cuotas`, `motores` | no; el relevo automático sí | 1–2 |
| `hilos` | conversación, turnos, hilos y ayudantes | los anteriores | no | 1–2 |
| `delegacion` | `delegar`, `estado` y `resultado` para las IAs | `hilos` | sí | 2 |
| `consumo` | tokens, tiempos y equivalente por API | `hilos` | sí | 1–2 |
| `aprendizaje` | ajustes del reparto según el uso, con motivo | `hilos`, `consumo`, `cuotas`, `proyectos` | sí | 2 |
| `github` | pull requests e issues | `git` | sí | 3 |
| `agentes` | oficios con instrucciones, para cualquier IA | nada | uno por uno | 4 |
| `capacidades` | conectores y skills para cualquier IA | `permisos`, `aislamiento` | sí | 4 |
| `instrucciones` | los archivos de IA del proyecto, interpretados y contados | `proyectos`, `permisos`, `agentes`, `cuotas`, `consumo`, `motores` | sí, diciendo que no | 6 |
| `pipelines` | pasos en orden, con paradas | `hilos` | sí | 5 |
| `comparaciones` | dos IAs, el mismo trabajo, elegir a ciegas | `hilos`, `permisos`, `proyectos`, `aprendizaje` | sí | 5 |
| `navegador` | vista previa con señalado; control por una IA | por definir | sí | 3 y 6 |
| `agenda` | trabajo programado, por día y hora | `hilos`, `pipelines` | sí | 5 |
| `terminal` | una terminal para la persona en cada hilo | nada | sí | 3 |
| `nube` | mandar un encargo a la nube de una IA | `git`, `github`, `terminal` | sí, viene apagado | 6 |
| `extensiones` | prender y apagar módulos, y prestarlos a las IAs | nada; cada una se le entrega al armar la app | vienen apagadas | 6 |
| `docker` | contenedores e imágenes | nada | sí, viene apagado | 6 |
| `bases` | conexiones y consultas | nada | sí, viene apagado | 6 |
| `escritorio` | una IA usa la ventana que la persona le prestó | nada | sí, viene apagado | 6 |

## Contratos

Un contrato es un archivo en `crates/contratos` con tipos de entrada y salida, un `trait` por servicio, eventos y versión. Los tipos de la pantalla se generan desde ahí para que ambos lados no se desajusten.

- **Llamada:** cuando se necesita la respuesta ahora. `hilos` pregunta a `permisos` si puede seguir.
- **Evento:** cuando algo ya pasó y quien avisa no necesita saber quién escucha. `hilo.nudo` actualiza la pantalla.
- **Cambiar un contrato** exige un ADR corto, subir su versión, actualizar a quienes lo usan y el documento del módulo, todo en el mismo cambio.

## Recorrido de un mensaje

```mermaid
sequenceDiagram
  actor P as Persona
  participant H as hilos
  participant R as reparto
  participant Q as cuotas
  participant C as contexto
  participant M as motores
  participant E as permisos
  P->>H: mensaje
  H->>H: guarda y pone en cola
  H->>R: ¿quién sigue?
  R->>Q: ¿cuánto queda?
  Q-->>R: cuotas
  R-->>H: Claude, modelo, esfuerzo y motivo
  H->>C: arma el paquete
  H->>M: inicia el turno
  M-->>H: texto y acciones
  M-->>H: pide permiso
  H->>E: ¿procede?
  E-->>H: sí, no o preguntar
  M-->>H: límite alcanzado
  H->>Q: anota el límite
  H->>R: ¿quién sigue?
  R-->>H: Codex y motivo
  Note over H: queda un nudo y el turno continúa
```

Si la IA pide un ayudante, lo hace por `delegacion`, que pide a `hilos` abrir un hilo hijo; `hilos` pregunta a `reparto` quién lo hace.

## Patrones de diseño

Solo entran los que resuelven un problema que ya existe en el diseño.

| Patrón | Dónde | Qué problema resuelve |
|---|---|---|
| Puertos y adaptadores | `motores`, `git`, `github` | Una CLI cambia y solo se toca su adaptador |
| Estrategia | `motores` | Tres IAs, el mismo contrato |
| Capa anticorrupción | `motores/adaptadores` | El formato de cada CLI no se filtra al resto |
| Registro de eventos (solo agregar) | `hilos` | Cualquier IA puede reconstruir qué pasó |
| Máquina de estados | hilo y turno en `hilos` | Evita estados imposibles, como «terminado» y «esperando permiso» |
| Cola guardada en disco | `hilos` | Un mensaje enviado no se pierde al cerrar la app |
| Publicar y suscribir | `nucleo` | La pantalla se entera sin que los módulos la conozcan |
| Registro de módulos y objeto nulo | `nucleo` | Un módulo apagado no rompe a los demás |
| Fachada | entrada de cada módulo | Un solo punto por módulo |
| Repositorio | módulos con tablas | El SQL queda en un solo archivo por módulo |
| Función sin efectos | `reparto` | Cada elección se prueba con una tabla de casos, sin gastar cuota |
| Puente MCP local | `delegacion` | Las tres IAs piden ayudantes de la misma forma |

**Se descartan por ahora:** microservicios, un servidor aparte, reconstruir todo el estado solo con eventos, contenedores de inyección, plugins binarios propios y *singletons*. Agregan mantenimiento sin resolver un problema actual.

## Estados de un hilo

```mermaid
stateDiagram-v2
  [*] --> listo
  listo --> trabajando: mensaje
  trabajando --> listo: fin de turno, a la vista
  trabajando --> listo_sin_ver: fin de turno, sin abrir
  listo_sin_ver --> listo: la persona lo abre
  trabajando --> pausado: pausar
  espera_cuota --> pausado: pausar
  pausado --> trabajando: continuar
  espera_cuota --> interrumpido: cancelar
  listo --> archivado: archivar
  terminado --> archivado: archivar
  trabajando --> espera_permiso: acción delicada
  espera_permiso --> trabajando: respuesta
  trabajando --> trabajando: relevo
  trabajando --> espera_cuota: ninguna IA disponible
  espera_cuota --> trabajando: reinicio
  trabajando --> interrumpido: cierre, error o detener
  interrumpido --> trabajando: continuar
  listo --> terminado: entregar resumen
  terminado --> [*]
```

## Decisiones

- [0001: método y módulos por contratos](adr/0001-adoptar-stack.md)
- [0002: Rust, Tauri y React](adr/0002-rust-tauri-react.md)
- [0003: un crate por módulo y contratos aparte](adr/0003-crates-y-contratos.md)
- [0004: registro de eventos en SQLite](adr/0004-registro-de-eventos.md)
- [0005: usar las CLIs oficiales como motores](adr/0005-clis-oficiales.md)
- [0006: permisos automáticos con freno propio](adr/0006-permisos-automaticos.md)
- [0007: reparto por reglas y agentes de varias IAs](adr/0007-reparto-y-delegacion.md)
- [0008: aprendizaje continuo con conteos y límites](adr/0008-aprendizaje-continuo.md)
- [0009: medir consumo y tiempo en este equipo](adr/0009-consumo-local.md)
- [0010: sesiones en dos sentidos y freno decidido por la app](adr/0010-sesiones-y-freno-en-la-app.md)
- [0011: dependencias de la primera ventana](adr/0011-dependencias-de-la-ventana.md)
- [0012: encerrar a Antigravity en su copia](adr/0012-encierro-de-antigravity.md)
- [0013: relevo entre IAs](adr/0013-relevo-entre-ias.md)
- [0014: contexto, reglas y rescate de copias](adr/0014-contexto-y-rescate.md)
- [0046: OpenCode, con modelos de este equipo, y GitHub Copilot](adr/0046-opencode-y-copilot.md)
- [0050: Copilot en Windows, sin encerrar y solo en Abierto](adr/0050-copilot-en-windows.md)
- [0051: El chat principal lee los cambios de un hilo con una herramienta](adr/0051-el-chat-principal-lee-los-cambios-de-un-hilo.md)
- [0052: Avisos del sistema con la biblioteca de cada uno](adr/0052-avisos-del-sistema.md)
- [0053: Deshacer un turno regresa los archivos, no la conversación](adr/0053-deshacer-un-turno.md)
- [0054: Un comando deja lista la copia de cada hilo nuevo](adr/0054-preparar-la-copia-de-cada-hilo.md)
- [0055: Un hilo puede quedar encargado de su pull request](adr/0055-vigilar-un-pull-request.md)
- [0056: Una comprobación que GitHub no empezó no es un fallo](adr/0056-lo-que-github-no-empezo.md)
- [0057: La tarjeta de video se mide sin librerías nuevas](adr/0057-medir-la-tarjeta-de-video.md)
- [0058: Cerrar la ventana no detiene a las IAs](adr/0058-seguir-con-la-ventana-cerrada.md)
- [0059: La IA que entra puede leer la conversación completa](adr/0059-leer-la-conversacion-completa.md)
- [0060: Un hilo puede empezar cuando acabe otro, desde lo que dejó](adr/0060-hilos-encadenados.md)
- [0061: Compilar y probar van por turnos en toda la app](adr/0061-turnos-para-lo-pesado.md)
- [0062: Lo que la persona escribe llega a la IA que trabaja, sin cortarla](adr/0062-la-conversacion-no-se-para.md)
- [0063: La IA del hilo cuenta sus cambios paso a paso, con fotos de antes y después](adr/0063-recorrido-de-los-cambios.md)
- [0064: Las conversaciones de fuera entran como hilos, cada una solo a su proyecto](adr/0064-traer-conversaciones-de-fuera.md)
- [0065: Lo que ya trae cada IA se enseña, y le llega aunque trabaje encerrada](adr/0065-lo-que-ya-trae-cada-ia.md)
- [0066: Los conectores de la cuenta de cada IA se eligen por proyecto](adr/0066-conectores-de-la-cuenta.md)
- [0067: Qué regla vale cuando Malacate y los archivos se contradicen](adr/0067-quien-manda.md)
- [0068: El tipo de trabajo elige la IA, sin un modelo que decida](adr/0068-el-tipo-de-trabajo-elige-la-ia.md)
- [0069: Un balanceador elige IA, modelo y esfuerzo con datos publicados y con el uso propio](adr/0069-balanceador-con-datos-publicados-y-uso-propio.md)
- [0042: lo que una IA no debe tocar lo cierra el sistema](adr/0042-aislamiento-por-el-sistema.md)
