# Módulo `github`

- Estado: en curso (corte 3B). Publicar, abrir y actualizar un pull request, comprobado con GitHub de verdad en Windows 11 el 2026-12-29
- Contrato: `crates/contratos/src/github.rs` · versión 0.6.0
- Código: `crates/modulos/github/` · pantalla: `app/src/modulos/github/`

## Propósito

Ver pull requests e issues, saber si se puede unir o qué falta, publicar el trabajo de un hilo, comentar, pedir revisión y unir.

## Contrato

| Función | Qué hace |
|---|---|
| `repositorio(carpeta)` | Nombre, si es público, rama principal y si la cuenta puede publicar |
| `pulls`, `pull(numero)` | Hasta 100 abiertos y los últimos 15 cerrados. El detalle trae comprobaciones, 200 comentarios, archivos y revisores |
| `issues`, `issue(numero)` | Los abiertos y su detalle |
| `salida(copia)` | Todo lo que saldría de una copia. No publica |
| `guardar(copia, titulo)` | Lo guarda en Git, en este equipo |
| `traer(carpeta, numero)` | Baja lo de un pull request para empezar un hilo ahí. `Ajeno` si viene de la copia de otra cuenta |
| `en_el_servidor(carpeta, rama)` | El commit que GitHub tiene en esa rama, si existe |
| `publicar(copia, commit, nuevo)` | Sube ese commit y, si se pide, abre su pull request. Si ya hay uno, lo actualiza |
| `catalogo()` | El catálogo de modelos de la rama `catalogo` de Malacate, si ya existe ([ADR 0069](../adr/0069-balanceador-con-datos-publicados-y-uso-propio.md)) |
| `comentar`, `pedir_revision` | Escriben en GitHub al instante |
| `unir(numero, commit)` | Une ese commit, como el repositorio lo permita, o nada |
| `ultima_version()` | El `latest.json` de la última versión de Malacate. `None`: no hay, o no lo trae. Sin acceso al repositorio, `SinPermiso` |
| `bajar_de_version(version, archivo)` | Baja ese archivo, hasta 200 MB y 10 minutos. No comprueba la firma |

`VeredictoPull` dice si se puede unir y los motivos, del más importante al menos. `Omitidas` y `SinComprobaciones` no detienen, pero se dicen. `NoArrancaron` son las que GitHub da por falladas sin haberlas corrido; solo se sabe en el detalle ([ADR 0056](../adr/0056-lo-que-github-no-empezo.md)).

`ErrorGitHub` separa lo que la persona puede arreglar: `SinPrograma`, `SinSesion`, `SinRemoto`, `SinPermiso`, `Cambio`, `RamaPrincipal`, `SinGuardar`, `Tarde`. Tras `Tarde` no se sabe si se hizo.

No emite eventos y no guarda nada. Usa el contrato de `git`.

## Cómo apagarlo

En Ajustes, Herramientas. Apagado no abre `gh` para nada y desaparece de la pantalla.

## Decisiones de diseño

En el [ADR 0020](../adr/0020-github-con-el-programa-oficial.md).

- Los títulos van en `--title=…` y los textos por la entrada: nada de lo que se escribe puede volverse una opción.
- «Abrir en GitHub» arma la dirección en Rust, y solo abre `https://github.com/`.
- Al detectar contraseñas se revisan los primeros 300 archivos y solo las formas conocidas. No sustituye mirar.
