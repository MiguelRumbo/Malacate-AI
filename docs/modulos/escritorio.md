# Módulo `escritorio`

- Estado: construido (corte 6C), viene apagado. Comprobado en Linux con X11 y Blender, con una IA simulada; en Windows, en la máquina de GitHub y con una ventana de prueba
- Contrato: `crates/contratos/src/escritorio.rs` · versión 0.1.0
- Código: `crates/modulos/escritorio/` · pantalla: `app/src/modulos/escritorio/`

## Propósito

Una IA ve y usa, con ratón y teclado, la ventana de otra app que la persona le prestó.

## Contrato

| Función | Qué hace | Errores |
|---|---|---|
| `ventanas()` | Las que se pueden prestar. `con_sesiones` si es un navegador | `Wayland`, `NoSePuede`, `Fallo` |
| `prestar(hilo, ventana)` | La que eligió la persona, mientras la IA la espera | `YaNoEspera`, `NoEsta` |
| `quitar(hilo)` | Se la quita, también a media acción | |
| `empezar(hilo, ia)` | Las herramientas de ese turno. Si cambió la IA, se quita la ventana | |
| `preparar(hilo, clave, datos)` | Qué se haría: `Accion::Manejar`. Con eso decide `permisos` | texto para la IA |
| `usar(…, permitida)` | Lo hace y devuelve cómo quedó, con su imagen | texto para la IA |
| `terminar(hilo)` | Acabó el turno: la ventana sigue prestada y la IA ya no la toca | |
| `de_ia(hilo)` · `recorte(hilo)` | Lo que enseña la barra, con la última captura (PNG) | |
| `tomar(hilo, si)` | Tomar o devolver el control | |

Herramientas: `escritorio_pedir`, `_ver`, `_pulsar`, `_arrastrar`, `_mover`, `_teclas` y `_escribir`.

## Por dentro

| Archivo | Qué hace |
|---|---|
| `ia.rs` | Todas las reglas: qué se presta, capturas, comparaciones, esperas y quién tiene el control. No sabe de sistemas |
| `manejador.rs` | Lo que cada sistema debe saber hacer: listar, mirar, traer al frente y mover |
| `linux.rs` | X11, con `x11rb` |
| `windows.rs` | Windows, con `xcap` y `enigo`; trae la ventana al frente con PowerShell |
| `foto.rs` | Recortar, pintar de gris, comparar, reducir y guardar |
| `teclas.rs` | Los nombres de las teclas, en español e inglés |

Un paso, en orden:

1. La captura existe, es la última y tiene menos de 2 minutos.
2. La ventana se trae al frente. Si no llega, no se hace nada.
3. Se compara la zona de 48 × 48 alrededor del punto; con el teclado, la ventana entera.
4. Se hace el paso, mirando cada 12 ms si la persona movió el ratón.
5. Se espera a que la ventana se quede quieta, hasta 1.5 s, y se captura.

Límites: 5,000 letras y 30 teclas por paso, imágenes de hasta 1,568 puntos de lado.

## Cómo apagarlo

En Ajustes, Herramientas, «Otras apps». Apagado, ninguna IA recibe las herramientas.

## Decisiones de diseño

En el [ADR 0039](../adr/0039-una-ia-usa-la-ventana-de-otra-app.md). Cómo se usa: [guía](../guias/usar-otras-apps.md).

## Cómo probarlo

- `cargo test -p escritorio`: las reglas, con un manejador de mentira.
- `tests/x11.rs`: ratón y teclado de verdad en una pantalla sin monitor. Necesita `Xvfb`; sin él avisa y no prueba nada, salvo en GitHub, donde falla.
- `tests/windows.rs`: lo mismo en Windows, contra una ventana chica que cuenta lo que recibe. Mueve el ratón de quien la corra.

## Pendientes y riesgos

- Wayland no se puede.
- No se leen botones ni campos: si algo es delicado lo dice la IA, o sus palabras y teclas.
- Sin comprobar: IAs reales, varias pantallas, imagen ampliada, GNOME y KDE, y apps que se abren como administrador en Windows (el sistema no deja tocarlas).
- Sin NVIDIA ni aceleración, Blender tarda en redibujar: la captura puede llegar antes. La herramienta le dice a la IA que mire otra vez.
