# Plan de la etapa 3: Git, GitHub y vista previa

> **Para agentes:** una pieza a la vez, con prueba primero. Antes lee `AGENTS.md`, la [guía de la nube](../guias/seguir-en-la-nube.md) y este plan. Rigen las [reglas de la etapa 2](2026-12-24-etapa-2-hilos.md#reglas-para-todas-las-piezas).

**Meta:** revisar y publicar un cambio sin salir de la app, entendiendo qué cambia sin leer código.

**Se da por buena cuando:** se revisa y publica un cambio real desde Malacate.

**Diseño:** [producto](../specs/2026-12-23-malacate-design.md), [requisitos](../requisitos.md), [qué hacen otras apps](../investigacion/orquestadores.md). Pantallas 06, 07, 12 y 13.

**Estado:** alcance aprobado; el detalle es **propuesta de Claude**. [MiguelRumbo] dijo el 2026-12-24 que se siga con la etapa 3, la 4 y las que alcancen, en la rama `feat/etapas-3-en-adelante` y solo con simulación. Lo que necesita su sí queda pendiente.

## Cortes

| Corte | Al terminarlo puedes… | Requisitos |
|---|---|---|
| **3A. Cambios y mapa** (construido) | Ver qué cambió cada hilo, comentar una línea y ver todos los trabajos en un mapa. Se le sumaron los estados en la lista y el panel derecho | RF-40, 42, 66, 67, 68 |
| **3B. GitHub** (construido) | Publicar, abrir un pull request y saber si está listo para unir o qué falta | RF-41, 45 |
| **3C. Varios repositorios** | Tener la tienda y su servidor en el mismo proyecto | RF-44 |
| **3D. Vista previa con notas** (construido) | Señalar algo en la página y pedir el cambio | RF-46 |
| **3E. Consumo anterior** (construido) | Sumar lo que usaste antes de Malacate | RF-65 |

3A → 3B en ese orden. 3C, 3D y 3E son independientes entre sí después de 3A.

## Lo que más puede fallar

1. **Se publica algo que la persona no vio.** Toda publicación dice qué sale, hacia dónde y quién lo verá, y pide su sí (3B-3).
2. **Un cambio de 5,000 archivos congela la ventana.** Se listan nombres y números; el contenido se pide por archivo, hasta 1 MB (3A-1).
3. **El texto de un comentario de GitHub da órdenes a la IA.** Viaja como dato delimitado (3B-4, L-0005).
4. **Una comprobación omitida parece aprobada.** Se dice «omitida: no se ejecutó» (3B-2).
5. **La página de la vista previa toca la app.** No tiene acceso a ninguna función de Malacate (3D-1).

## Corte 3A: cambios y mapa

**Construido el 2026-12-24** ([ADR 0019](../adr/0019-revisar-lo-que-hizo-cada-hilo.md)). Los nombres finales están en [git](../modulos/git.md) y [hilos](../modulos/hilos.md); el plan decía:

`git` 0.5.0: `cambios(copia, alcance)` con `Alcance::{SinGuardar, Turno(i64), TodoElHilo}`, `contenido(copia, alcance, ruta)`, `lineas(proyecto)` para el mapa (rama, de dónde nació, último commit, si ya se unió, si choca). El punto anterior a cada turno se guarda como un commit suelto bajo `refs/malacate/`, sin tocar el índice de la persona.

| Orden | Pieza | Puntaje | Se comprueba con |
|---|---|---|---|
| 1 | Leer cambios por alcance y por archivo | A2 R2 I1 C1 V0 = 8 | binarios, renombrados, nombres raros, sin salto final, archivo enorme |
| 2 | Punto antes de cada turno | A2 R2 I1 C1 V0 = 8 | no aparece en `git status` ni en `git stash`; se limpia al vaciar la papelera |
| 3 | Pantalla «Cambios», con comentario por línea que llega al hilo | A2 R1 I0 C1 V2 = 7 | el comentario se conserva al recargar; dice «no a GitHub» |
| 4 | ¿Choca con lo publicado? | A1 R1 I1 C1 V0 = 5 | `git merge-tree`, sin tocar archivos |
| 5 | Mapa de trabajos | A1 R1 I1 C1 V2 = 7 | RF-42: cada copia con rama, hilo y estado; también como lista para teclado y lector de pantalla |

El nombre en lenguaje claro de cada archivo («Envía el correo del pedido») sale del resumen del hilo si la IA lo escribió; si no, se muestra solo la ruta. No se pide un turno extra.

## Corte 3B: GitHub

**Construido el 2026-12-24** ([ADR 0020](../adr/0020-github-con-el-programa-oficial.md), [módulo github](../modulos/github.md)), con un `gh` de mentira. Falta publicar y unir en un repositorio de prueba. El plan decía:

Módulo nuevo `github`, apagable. **ADR: se usa el programa oficial `gh`** con la sesión de la persona: Malacate no lee ni guarda su clave (RNF-02). Sin `gh` o sin sesión, la pantalla dice cómo resolverlo.

Contrato 0.1.0: `repositorio(carpeta)`, `pulls`, `pull(numero)`, `issues`, `crear_pull`, `actualizar_pull`, `comentar`, `pedir_revision` y `unir`. `veredicto(pull)` es una función sin efectos: `ListoParaUnir` o `Falta(Vec<Motivo>)`.

| Orden | Pieza | Puntaje | Se comprueba con |
|---|---|---|---|
| 1 | Leer con `gh ... --json`, con tope de tiempo y tamaño | A2 R2 I1 C1 V1 = 9 | un `gh` falso que responde muestras guardadas |
| 2 | Veredicto en palabras | A1 R1 I0 C1 V0 = 4 | tabla de casos: fallida, omitida, pendiente, choque, borrador, falta revisión, cambios pedidos |
| 3 | Publicar la rama, abrir y actualizar el pull request | A2 R3 I1 C1 V1 = 11 | nada sale sin el sí; un repo ajeno o público lo dice antes |
| 4 | Comentarios e issues; abrir un hilo desde un issue | A2 R2 I0 C1 V0 = 7 | el texto viaja como dato |
| 5 | Pantalla «GitHub» | A1 R1 I0 C1 V2 = 6 | «Lo verá todo el equipo, al instante» junto a comentar |
| 6 | Unir, siempre a mano | A1 R3 I0 C1 V1 = 9 | usa el commit que la persona vio (`--match-head-commit`); si cambió, no une |

## Corte 3C: varios repositorios

**Construido el 2026-12-24** ([ADR 0023](../adr/0023-varios-repositorios.md)): cada hilo elige uno. Un hilo con dos copias a la vez queda pendiente. El plan decía:

`proyectos` 0.3.0: `carpeta` pasa a `repositorios: Vec<Repositorio>`, con uno principal; la migración convierte cada proyecto en uno de un repositorio. Un hilo elige repositorio al abrirse. Si necesita dos, tiene una copia en cada uno y la IA trabaja desde la carpeta que las contiene.

- [x] `rf_44_dos_repositorios_en_un_proyecto`, y `rf_10` sigue valiendo para cada uno.
- [x] `rnf_12` con una base de la etapa 2.
- [ ] El freno trata como propias las dos copias y nada más. No aplica mientras cada hilo tenga una sola.

## Corte 3D: vista previa con notas

**Construido el 2026-12-24** en ventana aparte ([ADR 0021](../adr/0021-vista-previa-en-ventana-aparte.md), [módulo navegador](../modulos/navegador.md)). Sin recorte de imagen y solo páginas de `localhost`. El plan decía:

**Primero una prueba desechable, de un día como mucho**, porque decide el camino: una segunda vista web dentro de la ventana, sin permisos de Tauri, con un guion que resalta lo señalado. Hay que comprobar en WebKitGTK y en WebView2 que la página no puede llamar a la app y que las notas sobreviven a recargar. Si no se puede incrustar, va en ventana aparte. El resultado queda en un ADR.

| Orden | Pieza | Puntaje | Se comprueba con |
|---|---|---|---|
| 1 | La prueba y su ADR | A2 R2 I3 C1 V2 = 12 | página hostil que intenta llamar a la app |
| 2 | Módulo `navegador`: solo `localhost` y archivos del proyecto; lo demás se abre fuera | A2 R2 I1 C1 V1 = 9 | redirección hacia otro sitio |
| 3 | Señalar, anotar varias y enviarlas al hilo con recorte y elemento | A2 R2 I1 C1 V2 = 10 | RF-46; la página es dato |

No se importan cookies del navegador personal.

## Corte 3E: consumo anterior

Lista fija de campos numéricos por CLI; el lector descarta el resto sin guardarlo ni mostrarlo. La persona elige proyectos y ve antes qué se leerá. Lo importado se marca, no se cuenta dos veces y dice qué falta. Pruebas con registros inventados; probar con los suyos pide su sí, porque contienen conversaciones.

**Construido el 2026-12-24** ([ADR 0022](../adr/0022-consumo-anterior.md)), con registros inventados.

- [x] `rf_65_solo_lee_numeros`: con un secreto dentro del registro, no aparece en base, error ni salida.
- [x] `rf_65_no_cuenta_dos_veces_lo_que_abrio_malacate`
- [x] `rf_65_un_proyecto_no_elegido_no_se_lee`

## Lo que hace falta de MiguelRumbo

1. Decir que se empiece.
2. Un repositorio de GitHub de prueba para publicar y unir de verdad. La nube solo prueba con respuestas guardadas.
3. Un proyecto suyo con página local para la vista previa.

## Estado para retomar

- Hecho: los cinco cortes, en la rama `feat/etapas-3-en-adelante`, con IAs, GitHub y registros simulados.
- Siguiente paso exacto: probar 3B con un repositorio de GitHub de prueba y 3E con registros reales. Los dos piden el sí de MiguelRumbo.
