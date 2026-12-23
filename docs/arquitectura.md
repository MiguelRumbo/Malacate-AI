# Arquitectura de Malacate AI

- Estado: **propuesta**, 2026-12-23. Los porqués están en [adr/](adr/).

## Resumen

Una sola app de escritorio dividida en módulos. Cada módulo publica un **contrato**, que es lo que ofrece, y esconde cómo lo hace. Ningún módulo conoce las tripas de otro. En Rust cada módulo es un paquete propio (*crate*), así que el compilador hace cumplir la frontera.

## ¿Dónde está cada cosa?

| Si quieres cambiar… | Ve a… |
|---|---|
| Qué carpeta o qué IAs usa un proyecto | [`proyectos`](modulos/proyectos.md) |
| El chat, los hilos, la cola de mensajes o los resúmenes | [`hilos`](modulos/hilos.md) |
| Cómo se habla con Claude, Codex o Antigravity | [`motores`](modulos/motores.md) |
| Cuándo y a qué IA se pasa el trabajo; las cuotas | [`relevo`](modulos/relevo.md) |
| Qué sabe una IA al empezar; la memoria compartida | [`contexto`](modulos/contexto.md) |
| Qué puede hacer una IA sin preguntar | [`permisos`](modulos/permisos.md) |
| Ramas, worktrees, cambios y rescates | [`git`](modulos/git.md) |
| Pull requests e issues | `github` (etapa 3) |
| MCP, skills, plugins y agentes | `capacidades` (etapa 4) |
| Flujos repetibles y comparaciones | `pipelines` (etapa 5) |
| Navegador, nube o escritorio | `navegador`, `nube`, `escritorio` (etapa 6) |
| Colores, tipografía o componentes | `app/src/ui` y [`.interface-design/system.md`](../.interface-design/system.md) |
| Arranque, base de datos, configuración o eventos | `nucleo` |

## Contexto

```mermaid
flowchart LR
  P([Persona]) --> M[Malacate AI]
  M --> C[Claude Code]
  M --> X[Codex]
  M --> A[Antigravity]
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
│       ├── motores/
│       │   └── src/adaptadores/   claude, codex, antigravity, simulado
│       ├── relevo/
│       ├── contexto/
│       ├── permisos/
│       └── git/
├── app/
│   ├── src-tauri/        arma los módulos y expone comandos
│   └── src/
│       ├── ui/           componentes sin lógica: botón, hebra, nudo…
│       ├── textos/       todos los textos de pantalla
│       └── modulos/      una carpeta por módulo, con el mismo nombre que en Rust
├── diseno/               pantallas de OpenPencil e imágenes
└── docs/
```

El mismo nombre se usa en Rust, en la pantalla, en los documentos y en los commits. Quien busque «relevo» encuentra todo con esa palabra.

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
  hilos --> relevo
  hilos --> contexto
  hilos --> permisos
  hilos --> git
  hilos --> motores
  relevo --> motores
  github -.-> git
  pipelines -.-> hilos
  capacidades -.-> motores
```

Las líneas punteadas son etapas posteriores.

## Módulos

| Módulo | Ofrece | Usa | Apagable | Etapa |
|---|---|---|---|---|
| `nucleo` | registro, eventos, configuración, base de datos | nada | no | 0 |
| `motores` | sesiones con cada IA | nada | cada motor por separado | 0 |
| `proyectos` | proyectos y sus reglas | nada | no | 1 |
| `permisos` | decidir si una acción procede | nada | no | 1 |
| `contexto` | paquete de contexto y memoria | nada | no | 1 |
| `git` | worktrees, cambios y rescate | nada | no | 1 |
| `relevo` | elección de IA y cuotas | `motores` | no; el relevo automático sí | 1 |
| `hilos` | conversación, turnos e hilos | los anteriores | no | 1–2 |
| `github` | pull requests e issues | `git` | sí | 3 |
| `capacidades` | MCP, skills, plugins y agentes | `motores` | sí | 4 |
| `pipelines` | flujos y comparaciones | `hilos` | sí | 5 |
| `navegador`, `nube`, `escritorio` | por definir | por definir | sí | 6 |

## Contratos

Un contrato es un archivo en `crates/contratos` con tipos de entrada y salida, un `trait` por servicio, eventos y versión. Los tipos de la pantalla se generan desde ahí para que ambos lados no se desajusten.

- **Llamada:** cuando se necesita la respuesta ahora. `hilos` pregunta a `permisos` si puede seguir.
- **Evento:** cuando algo ya pasó y quien avisa no necesita saber quién escucha. `relevo.ocurrido` actualiza la pantalla.
- **Cambiar un contrato** exige un ADR corto, subir su versión, actualizar a quienes lo usan y el documento del módulo, todo en el mismo cambio.

## Recorrido de un mensaje

```mermaid
sequenceDiagram
  actor P as Persona
  participant H as hilos
  participant R as relevo
  participant C as contexto
  participant M as motores
  participant E as permisos
  P->>H: mensaje
  H->>H: guarda y pone en cola
  H->>R: ¿qué IA sigue?
  R-->>H: Claude
  H->>C: arma el paquete
  H->>M: inicia el turno
  M-->>H: texto y acciones
  M-->>H: pide permiso
  H->>E: ¿procede?
  E-->>H: sí, no o preguntar
  M-->>H: límite alcanzado
  H->>R: ¿quién sigue?
  R-->>H: Codex
  Note over H: queda un nudo y el turno continúa
```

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

**Se descartan por ahora:** microservicios, un servidor aparte, reconstruir todo el estado solo con eventos, contenedores de inyección, plugins binarios propios y *singletons*. Agregan mantenimiento sin resolver un problema actual.

## Estados de un hilo

```mermaid
stateDiagram-v2
  [*] --> listo
  listo --> trabajando: mensaje
  trabajando --> listo: fin de turno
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
