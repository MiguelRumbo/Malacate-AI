<div align="center">

<img src="app/src-tauri/icons/icon.png" alt="Logotipo de Malacate" width="104">

# Malacate AI

**Varias IAs, un solo hilo.**

Una app de escritorio para trabajar con Claude Code, Codex, Antigravity, OpenCode y GitHub Copilot en el mismo proyecto.<br>
Hablas con una y ella reparte el trabajo en hilos. Si alguna se queda sin cuota, otra sigue donde iba.

[![Checks](https://github.com/MiguelRumbo/Malacate-AI/actions/workflows/checks.yml/badge.svg?branch=main)](https://github.com/MiguelRumbo/Malacate-AI/actions/workflows/checks.yml) [![Versión](https://img.shields.io/github/v/release/MiguelRumbo/Malacate-AI?label=versi%C3%B3n&color=B5174B)](https://github.com/MiguelRumbo/Malacate-AI/releases/latest) ![Windows 11 y Ubuntu](https://img.shields.io/badge/Windows%2011%20%C2%B7%20Ubuntu-464C63) ![Rust](https://img.shields.io/badge/Rust-B47B12?logo=rust&logoColor=white) ![Tauri 2](https://img.shields.io/badge/Tauri%202-3B5BB5?logo=tauri&logoColor=white) ![React](https://img.shields.io/badge/React-3A8560?logo=react&logoColor=white)

[**Descargar**](https://github.com/MiguelRumbo/Malacate-AI/releases/latest) · [Funciones](#funciones) · [Empezar](#empezar) · [Documentación](docs/README.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagenes/relevo-oscuro.webp">
  <img src="docs/imagenes/relevo-claro.webp" alt="Una conversación en Malacate: Claude llegó a su límite y Codex siguió en el mismo hilo" width="900">
</picture>

<sub>Todas las capturas son de la app, con datos de ejemplo.</sub>

</div>

## Por qué existe

Hoy el trabajo vive dentro de cada IA. Cuando una se queda sin cuota, la conversación se detiene y toca explicarle todo a la siguiente: el proyecto, las decisiones y lo que quedó a medias.

Malacate lo invierte: **el proyecto es dueño de la conversación, la memoria y el código. Las IAs son motores que se pueden cambiar.**

Está pensada para quien dirige proyectos de software con IA: decide, revisa resultados y aprueba, sin tener que escribir código.

> [!NOTE]
> Malacate está en desarrollo. Mira [qué funciona en cada sistema](#estado) antes de usarla en algo importante.

## Funciones

> [!TIP]
> **Lo nuevo en la 0.4.0:** las IAs siguen con la ventana cerrada, les escribes mientras trabajan, traes tus conversaciones de otras IAs, usas los conectores y skills que cada una ya trae, y Malacate elige la IA, el modelo y el esfuerzo de cada trabajo. **En la 0.3.0:** el chat principal que dirige, OpenCode, GitHub Copilot, Antigravity en Windows, deshacer, buscar, avisos y pull requests vigilados. [Todas las novedades](https://github.com/MiguelRumbo/Malacate-AI/releases).

### Relevo entre IAs

Cuando una IA llega a su límite, otra recibe la conversación, las decisiones y el estado de los archivos, y sigue en el mismo hilo. Un nudo muestra quién dejó, quién siguió y qué recibió. Es lo que se ve en la imagen de arriba.

### El chat principal dirige

Dices qué quieres y la IA del chat principal hace el plan, abre los hilos que hagan falta, los sigue y te cuenta. Puedes entrar a cualquiera. Tú decides si los abre sola o te pide permiso, y tú juntas los cambios.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagenes/dirige-oscuro.webp">
  <img src="docs/imagenes/dirige-claro.webp" alt="El chat principal propone repartir un pedido en dos hilos, cada uno con su objetivo" width="900">
</picture>

</div>

<table>
<tr>
<td width="50%" valign="top">

### Hilos en paralelo

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagenes/trabajo-oscuro.webp">
  <img src="docs/imagenes/trabajo-claro.webp" alt="Mapa de los trabajos frente a lo publicado">
</picture>

Cada hilo tiene su objetivo, su IA y su propia copia del código, que puede nacer con las librerías ya instaladas. El mapa muestra todos los trabajos y permite retomar los que quedaron a medias.

</td>
<td width="50%" valign="top">

### Consumo a la vista

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagenes/consumo-oscuro.webp">
  <img src="docs/imagenes/consumo-claro.webp" alt="Pantalla de consumo, con tokens por hilo y su equivalente por API">
</picture>

Cuánta cuota queda, cuándo vuelve y en qué se fueron los tokens: por IA, hilo, día, skill o conector.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Permisos en dos capas

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagenes/permiso-oscuro.webp">
  <img src="docs/imagenes/permiso-claro.webp" alt="Malacate pregunta antes de publicar una rama">
</picture>

Cada IA trabaja con su propio criterio. Encima, Malacate espera tu decisión en lo delicado: publicar, borrar o leer claves, incluso en Acceso completo.

</td>
<td width="50%" valign="top">

### Aislamiento del sistema

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagenes/aislamiento-oscuro.webp">
  <img src="docs/imagenes/aislamiento-claro.webp" alt="Los permisos de un proyecto: hasta dónde alcanzan las IAs y cuándo preguntan">
</picture>

El sistema operativo limita qué carpetas y qué sitios alcanza cada IA. Hay cuatro modos por proyecto y un botón para comprobarlo en tu equipo.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Deshacer un turno

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagenes/deshacer-oscuro.webp">
  <img src="docs/imagenes/deshacer-claro.webp" alt="Malacate enseña qué archivos regresarían antes de deshacer el último turno">
</picture>

Si no te gustó lo que hizo una IA, regresa los archivos a como estaban. Antes ves cuáles, y puedes arrepentirte.

</td>
<td width="50%" valign="top">

### Pull requests vigilados

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagenes/vigilar-oscuro.webp">
  <img src="docs/imagenes/vigilar-claro.webp" alt="Un pull request que la IA vigila y corrige si falla una prueba">
</picture>

Si falla una comprobación, choca o piden cambios, Malacate le escribe al hilo para que lo corrija, hasta 3 veces. No lo junta ni lo publica.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Buscar en todo

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagenes/buscar-oscuro.webp">
  <img src="docs/imagenes/buscar-claro.webp" alt="El buscador, con hilos y frases de las conversaciones">
</picture>

Con <kbd>Ctrl</kbd> <kbd>K</kbd> encuentras proyectos, hilos y lo que se dijo en ellos, lo haya escrito una IA o tú.

</td>
<td width="50%" valign="top">

### Tus IAs, y modelos de tu equipo

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagenes/motores-oscuro.webp">
  <img src="docs/imagenes/motores-claro.webp" alt="Cuánto lleva cada IA y cuándo vuelve">
</picture>

Ordenas quién sigue a quién. Con OpenCode también usas modelos que corren en tu computadora con Ollama o LM Studio, y otros modelos abiertos. [Cómo empezar](docs/guias/opencode-y-copilot.md).

</td>
</tr>
</table>

### Más formas de repartir el trabajo

- **Reparto:** reglas para decidir qué IA hace cada tipo de trabajo.
- **Ayudantes y agentes:** una IA pide ayuda a otra, o a un agente con instrucciones propias.
- **Pipelines:** trabajo por pasos que se detiene para tu visto bueno.
- **Comparaciones a ciegas:** dos IAs hacen lo mismo y eliges sin saber cuál fue.

### También incluye

- **Para revisar:** cambios línea por línea, terminal y vista previa con notas.
- **Para las IAs:** memoria del proyecto, conectores (MCP), skills, un navegador propio y [la ventana de otra app que les prestes](docs/guias/usar-otras-apps.md), como Blender.
- **Para tu día:** avisos del sistema cuando un hilo termina o te necesita, agenda, y medidores de CPU, GPU, memoria y disco.
- **Aparte:** banco de contraseñas, herramientas para Docker y bases de datos, y una imagen de fondo que sigue la hora del día.

## Empezar

### 1. Lo que necesitas

- **Windows 11** (24H2 o posterior, con las actualizaciones de agosto de 2026) o **Ubuntu**.
- [Git](https://git-scm.com/downloads).
- Al menos una IA instalada y con sesión iniciada: [Claude Code](https://code.claude.com/docs), [Codex](https://developers.openai.com/codex), Antigravity (en Windows, 1.6.4 o posterior), [OpenCode o GitHub Copilot](docs/guias/opencode-y-copilot.md). Malacate usa tu propia cuenta.
- Opcional: [GitHub CLI](https://cli.github.com/) con sesión iniciada, para los pull requests y para recibir actualizaciones.

### 2. Instalar

Descarga el instalador de la [última versión](https://github.com/MiguelRumbo/Malacate-AI/releases/latest):

| Sistema | Archivo | Cómo |
|---|---|---|
| Windows | `Malacate_…_x64-setup.exe` | Ábrelo. No pide permisos de administrador |
| Ubuntu | `Malacate_…_amd64.deb` | Ábrelo con el instalador de aplicaciones |

> [!IMPORTANT]
> Windows avisará que no conoce al autor, porque el instalador no tiene un certificado de Windows. Pulsa «Más información» y «Ejecutar de todas formas». Puedes comparar el archivo con `SHA256SUMS.txt`, que está en la misma página.

En Ubuntu 24.04 el aislamiento pide [un permiso más](docs/guias/aislamiento.md#ubuntu-2404-un-permiso-más).

### 3. Tu primer proyecto

1. Pulsa **+** junto a «Proyectos» y elige una carpeta con Git.
2. En **Equipo, Quién hace qué**, revisa qué IAs puede usar y quién sigue si una se agota.
3. Escribe qué quieres lograr. Lo que necesite tu decisión aparece en **Inicio**.

## Estado

Al 31 de diciembre de 2026, con la versión 0.4.0:

| | Windows 11 | Ubuntu |
|---|---|---|
| Claude Code y Codex | ✅ | ✅ |
| Antigravity | ✅ solo en proyectos en Abierto | ✅ |
| OpenCode | ✅ con un modelo local | 🧪 |
| GitHub Copilot | ✅ solo en proyectos en Abierto | 🧪 |
| Hilos, Git y permisos | ✅ | ✅ |
| Chat principal que dirige hilos | ✅ | 🧪 |
| Buscar, deshacer un turno y avisos del sistema | ✅ | 🧪 |
| Vigilar un pull request | ✅ | 🧪 |
| Aislamiento | ✅ | ✅ |
| Docker | ✅ | ✅ |
| PostgreSQL y SQLite | ✅ | ✅ |
| MySQL, MariaDB y DynamoDB | 🧪 | ✅ |
| Medidor de GPU | ✅ con NVIDIA, no con otras | 🧪 con NVIDIA y AMD |
| Seguir con la ventana cerrada, hilos encadenados y elección automática | 🧪 con IAs simuladas | 🧪 con IAs simuladas |
| Traer conversaciones, y conectores de tu cuenta | 🧪 con datos de mentira | 🧪 con datos de mentira |
| Terminal para ti | ⚠️ Puede quedar en negro | ✅ |
| Actualizar desde la app | ✅ | 🧪 |

✅ Funciona en nuestras pruebas · 🧪 Construido, sin probar ahí · ⚠️ Con fallas conocidas · ❌ No disponible

- **En Ubuntu,** las IAs reales se probaron con una versión anterior. La 0.4.0 ha pasado ahí las pruebas automáticas y se ha abierto con datos de ejemplo. OpenCode y Copilot se probaron con sus programas y un modelo de mentira, todavía sin una cuenta ni un modelo reales.
- **Sobre todo con IAs simuladas:** los pipelines, los agentes, las comparaciones, el navegador de las IAs y el uso de otras apps.

En la [documentación](docs/README.md#módulos) está el estado de cada módulo. No hay versión para macOS.

## Privacidad y seguridad

- **Tus datos se quedan en tu equipo**, en una base local. Malacate no tiene servidores.
- **A cada IA le llega lo que le pides y el contexto del proyecto.** En un relevo, ese contexto pasa a otra empresa. Tú eliges qué IAs puede usar cada proyecto.
- **Malacate no lee ni guarda la sesión de tus IAs ni la de GitHub.** Usa sus programas oficiales.
- **Las actualizaciones van firmadas** y no se instalan hasta que lo pides.

El detalle, con las amenazas y los riesgos que se aceptan, está en [Seguridad](docs/seguridad.md).

## Desarrollo

Necesitas [Rust](https://rustup.rs/) 1.100.1 y [Node.js](https://nodejs.org/) 24. En Ubuntu, también `libwebkit2gtk-4.1-dev`, `bubblewrap` y `xdg-dbus-proxy`; para armar el instalador, `libayatana-appindicator3-dev`.

Abre la app con IAs simuladas y datos aparte. Así no gastas cuota ni tocas tus datos.

**Windows, en PowerShell**

```powershell
npm.cmd --prefix app ci --ignore-scripts
npm.cmd --prefix app run build
$env:MALACATE_DATOS = "$HOME\malacate-prueba"; $env:MALACATE_SIMULADO = "1"
cargo run -p malacate
```

**Ubuntu**

```bash
npm --prefix app ci --ignore-scripts && npm --prefix app run build
MALACATE_DATOS="$HOME/malacate-prueba" MALACATE_SIMULADO=1 cargo run -p malacate
```

**Antes de abrir un pull request**

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm --prefix app test && npm --prefix app run tipos
```

### Cómo está hecha

```mermaid
flowchart LR
  UI["Pantalla<br/>React y TypeScript"] <--> T["Puente<br/>Tauri 2"]
  T --> K["Núcleo y módulos<br/>Rust"]
  K --> DB[("SQLite local")]
  K --> IA["Claude Code · Codex · Antigravity<br/>OpenCode · GitHub Copilot"]
  K --> G["Git y GitHub"]
```

Cada módulo es un paquete de Rust que publica un contrato y esconde cómo lo cumple.

| Carpeta | Qué hay |
|---|---|
| [`app/`](app/) | La ventana y las pantallas |
| [`crates/contratos/`](crates/contratos/) | Lo que cada módulo ofrece a los demás |
| [`crates/modulos/`](crates/modulos/) | Un paquete por módulo |
| [`crates/nucleo/`](crates/nucleo/) | Arranque, base de datos y eventos |
| [`docs/`](docs/) | Diseño, decisiones, guías e historia |

## Documentación

| Quiero… | Está en… |
|---|---|
| Entender el producto | [Diseño](docs/specs/2026-12-23-malacate-design.md) y [requisitos](docs/requisitos.md) |
| Saber dónde está cada cosa | [Arquitectura](docs/arquitectura.md) |
| Limitar lo que alcanzan las IAs | [Guía del aislamiento](docs/guias/aislamiento.md) |
| Usar modelos de tu equipo o Copilot | [Guía de OpenCode y Copilot](docs/guias/opencode-y-copilot.md) |
| Prestarle otra app a una IA | [Guía para usar otras apps](docs/guias/usar-otras-apps.md) |
| Agregar un conector | [Guía de conectores](docs/guias/conectores.md) |
| Publicar una versión | [Guía para publicar](docs/guias/publicar-una-version.md) |
| Ver qué cambió | [Versiones](https://github.com/MiguelRumbo/Malacate-AI/releases) y [bitácora](docs/BITACORA.md) |
| Colaborar | [CONTRIBUTING.md](CONTRIBUTING.md) y, para trabajar el código, [AGENTS.md](AGENTS.md) |

## El nombre

*Malacate* viene del náhuatl *malacatl*, el huso con el que se hila.

## Licencia

Copyright © 2026 Miguel Rumbo. Malacate es **gratis y de código disponible**, con la [Sustainable Use License 1.0](LICENSE).

| Puedes | No puedes |
|---|---|
| Usarla gratis, en lo personal y en tu propio trabajo o empresa | Venderla, ni vender una versión modificada |
| Leer el código y cambiarlo | Cobrar a otros por usarla, por ejemplo como servicio |
| Compartirla gratis y sin fines comerciales, con o sin cambios, con esta misma licencia | Quitar los avisos de autoría |

La tabla es un resumen: lo que vale es el texto de la licencia. Para un uso comercial que no permite, abre un [issue](https://github.com/MiguelRumbo/Malacate-AI/issues) y pide otra licencia.

No es «open source» en el sentido de la [Open Source Initiative](https://opensource.org/osd), que no admite limitar el uso comercial. Las piezas de otros autores conservan su propia licencia: están en [LICENCIAS-DE-TERCEROS.txt](LICENCIAS-DE-TERCEROS.txt). El nombre y el logotipo de Malacate no se ceden: si publicas una versión modificada, ponle otro nombre.

Claude, Codex, Antigravity, OpenCode y GitHub Copilot son marcas de sus dueños. Malacate es un proyecto independiente y no está afiliado a ellos.
