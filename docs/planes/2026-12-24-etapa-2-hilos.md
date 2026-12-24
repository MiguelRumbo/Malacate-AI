# Plan de la etapa 2: hilos

> **Para agentes:** una pieza a la vez, con prueba primero. Antes lee `AGENTS.md`, la [guía de la nube](../guias/seguir-en-la-nube.md), este plan y el documento de cada módulo que toques. Si eres subagente, no hagas commit.

**Meta:** el chat principal reparte trabajo, varios hilos avanzan a la vez sin pisarse y cada uno entrega su resumen.

**Se da por buena cuando:** tres hilos trabajan a la vez en un proyecto personal y entregan su resumen sin pisarse.

**Diseño:** [producto](../specs/2026-12-23-malacate-design.md), [requisitos](../requisitos.md), [ADR 0007](../adr/0007-reparto-y-delegacion.md), [0008](../adr/0008-aprendizaje-continuo.md), [0009](../adr/0009-consumo-local.md) y [0014](../adr/0014-contexto-y-rescate.md). Pantallas 06, 14, 15, 17 y 20 a 23 de `diseno/pantallas/`.

**Aprobación:** MiguelRumbo aprobó el alcance de la etapa (2026-12-23) y pidió dejarla lista para construirse en la nube (2026-12-24). Las decisiones de abajo son **propuestas de Claude**: se construyen así y él las puede cambiar.

## Tres cortes

| Corte | Al terminarlo puedes… | Requisitos |
|---|---|---|
| **2A. Hilos propios** | Abrir varios trabajos, cada uno en su copia, verlos en una lista, recibir su resumen, archivarlos y recuperarlos | RF-31, 32, 33, 34, 35, 36, 43 |
| **2B. Reparto y ayudantes** | Que el chat proponga los hilos, que una IA pida ayuda a otra y cambiar las reglas de quién hace qué | RF-30, 37, 38, 39 |
| **2C. Consumo y aprendizaje** | Ver cuánto usaste, en qué y cuánto costaría por API, y que la app ajuste el reparto diciendo por qué | RF-48, 49, 53, 58, 62, 63 |

Cada corte va en su rama y su pull request en borrador. Orden: 2A → 2B → 2C. El 2C puede empezar por el consumo (piezas 1 a 3) si el 2B espera una respuesta.

## Reglas para todas las piezas

- Las del [corte 1A](2026-12-23-etapa-1-continuidad.md#reglas-para-todas-las-tareas): contrato primero, guardar antes de actuar, ausente no es cero, sin red ni cuota en las pruebas, textos en `es.ts`.
- Cambiar un contrato exige su ADR, versión nueva y `MALACATE_TIPOS=1 cargo test -p contratos`, en el mismo commit.
- Toda tabla nueva o cambiada lleva migración y la prueba que abre la base anterior (RNF-12).
- Sin dependencias nuevas. Si una pieza parece necesitarla, se detiene y se anota.

## Lo que más puede fallar

1. **Se borra trabajo sin guardar.** Borrar mueve la carpeta entera a una papelera; nada se elimina hasta que la persona la vacía (2A-2).
2. **Un ayudante no ve lo que el padre no ha guardado en Git.** `delegar` lo dice en su respuesta, con el número de archivos (2B-3).
3. **El padre espera a un ayudante que espera lugar.** Los ayudantes tienen su propio tope; no compiten con los hilos (2A-4 y 2B-3).
4. **La app se cierra con cinco hilos en marcha.** Todos quedan interrumpidos y ninguno se reenvía; la espera de lugar se conserva (2A-4).
5. **Una regla nombra un modelo que ya no existe.** Se usa el de fábrica de esa IA y se ve que la regla no se pudo cumplir completa (2B-1).

---

# Corte 2A: hilos propios

Rama `feat/etapa-2a-hilos`. Primero el **ADR 0015: hilos en paralelo y papelera**, con estas decisiones:

1. **Dónde viven las copias:** `~/Malacate/<proyecto>/<hilo>`, rama `hilo/<título-corto>`. Si el nombre existe, se agrega `-2`. Los nombres solo llevan `a-z`, `0-9` y `-`, hasta 40 caracteres.
2. **De qué punto nacen:** del último commit de la rama en que está el proyecto. Lo que no esté guardado en Git no viaja, y la pantalla lo avisa antes de abrir.
3. **Crear una copia no ejecuta nada del repositorio:** sin ganchos ni filtros (L-0003). Si el repo usa Git LFS, sus archivos grandes quedan como referencias y se avisa.
4. **Archivar** esconde el hilo y no toca la carpeta. **Borrar** la mueve con `git worktree move` a `~/Malacate/.papelera/<id>`: viajan también los archivos que Git ignora, como `.env`. La rama nunca se borra. **Restaurar** la regresa. **Vaciar** es lo único definitivo: pide confirmación con el nombre y el número de archivos.
5. **Si no se puede mover** (otro disco, submódulos), no se borra y se dice por qué.
6. **El resumen es la última respuesta del hilo**, con sus archivos y su rama. No se le pide otro a la IA: gastaría cuota.
7. **Un proyecto sin Git** solo tiene su chat principal. La pantalla lo explica y no ofrece abrir hilos.

| Orden | Pieza | Módulos | Puntaje | Se comprueba con |
|---|---|---|---|---|
| 1 | Contratos `git` 0.4.0 e `hilos` 0.6.0 | contratos | A3 R1 I1 C1 V0 = 7 | tipos al día |
| 2 | Crear, mover a la papelera, restaurar y vaciar | git | A1 R3 I1 C1 V0 = 9 | RF-31, 36, 43 |
| 3 | Abrir, nombrar, archivar y entregar hilos | hilos, contexto | A2 R2 I0 C1 V0 = 7 | RF-33, 34 |
| 4 | Varios a la vez, con tope | hilos, nucleo | A2 R2 I1 C1 V0 = 8 | RF-32 |
| 5 | Pantalla: lista de hilos, abrir uno y su resumen | app | A2 R1 I0 C1 V2 = 7 | RF-31 a 34 |
| 6 | Pantalla: «Te necesita» | app | A1 R1 I0 C1 V2 = 6 | RF-35 |
| 7 | Prueba en la ventana, documentos y bitácora | todos | A1 R0 I0 C1 V2 = 4 | recorrido completo |

### 2A-1. Contratos

`git` 0.4.0 agrega:

```rust
fn crear(&self, carpeta: &Path, lugar: &Path, nombre: &str) -> Result<Creada, ErrorGit>; // elige carpeta y rama libres
fn mover(&self, carpeta: &Path, copia: &Path, destino: &Path) -> Result<(), ErrorGit>; // papelera y restaurar
fn eliminar(&self, carpeta: &Path, copia: &Path, papelera: &Path) -> Result<(), ErrorGit>; // solo dentro de la papelera
fn cambiados(&self, copia: &Path, desde: &str) -> Result<Vec<String>, ErrorGit>;
pub struct Creada { pub carpeta: PathBuf, pub rama: String, pub desde: String, pub sin_guardar: u32, pub con_lfs: bool }
```

`hilos` 0.6.0: `Hilo` gana `titulo: Option<String>` y `situacion: Situacion` (`Abierto`, `Terminado`, `Archivado`, `EnPapelera`, `Vaciado`). El objetivo es el primer mensaje, y `padre` llega con los ayudantes (2B-3). `Estado` gana `EsperaLugar` (2A-4). `Contenido` gana `Entrega { hilo, titulo, ia, resumen, archivos, total, rama }`. Métodos: `abrir(proyecto, Nuevo { titulo, envio })`, `terminar(hilo)`, `archivar(hilo)`, `borrar(hilo)`, `restaurar(hilo)`, `vaciar(hilo)`. `Aviso::Hilo(Hilo)` avisa que cambió la lista.

- [x] ADR 0015 y contrato de `git`.
- [x] Contrato de `hilos`, tipos de la pantalla y su documento.

### 2A-2. Copias y papelera en `git`

- [x] `rf_31_cada_hilo_tiene_su_carpeta_y_su_rama`
- [x] `rf_31_crear_y_mover_no_ejecutan_nada_del_repositorio`: ganchos `post-checkout`, `reference-transaction` y filtros trampa; la prueba comprueba primero que sin protección sí corren.
- [x] `rf_31_no_escribe_por_un_enlace`: `~/Malacate` o la carpeta del proyecto como enlace se rechaza (L-0004).
- [x] `rf_43_lo_borrado_vuelve_con_los_mismos_archivos`: modificados, nuevos, preparados e ignorados, comparados byte por byte.
- [x] `rf_36_solo_se_elimina_lo_que_esta_en_la_papelera`, también con `..`.
- [x] `rf_36_si_no_se_puede_mover_no_se_pierde_nada`: con un submódulo dentro.

### 2A-3. Abrir y entregar en `hilos`

El hilo recibe objetivo, decisiones, archivos fijados y estado de Git; **no** la charla del principal. Al terminar, `Entrega` se guarda en el principal, y la siguiente IA del principal la recibe como dato delimitado (L-0005), aunque ya tuviera su sesión abierta.

- [x] `rf_33_recibe_objetivo_decisiones_y_memoria_no_la_charla`
- [x] `rf_34_la_entrega_llega_al_principal_con_sus_archivos`, y otra vez tras cerrar y abrir la app sin duplicarse.
- [x] `rf_34_la_ia_del_principal_se_entera_una_sola_vez`
- [x] `rf_36_borrar_con_un_turno_en_marcha_devuelve_ocupado`
- [x] RF-11 en un hilo nuevo, dentro de `rf_31_lo_que_no_se_puede_abrir_no_deja_copia`
- [x] `rnf_12` con una base anterior: los hilos de copias retomadas siguen y salen como abiertos.

### 2A-4. Varios a la vez

`Ajustes` gana `hilos_a_la_vez` (de 1 a 8, inicial 3), para toda la app. Lo que excede queda en `EsperaLugar`, en disco, y sale en orden de llegada. Un hilo que espera permiso conserva su lugar; uno que espera cuota lo suelta.

- [x] `rf_32_lo_que_excede_espera_y_sale_en_orden`
- [x] `rf_32_esperar_cuota_suelta_el_lugar`
- [x] `rf_32_bajar_el_tope_no_detiene_a_nadie`
- [x] `rf_24_al_reabrir_la_espera_de_lugar_sigue`
- [x] `rf_32_dos_hilos_que_terminan_juntos_no_pasan_el_tope`

### 2A-5 y 2A-6. Pantallas

- [x] La barra muestra los hilos bajo su proyecto: título, IA y estado en palabras. «Abrir hilo» pide título, objetivo, IA y modo, y avisa cuántos archivos sin guardar no viajan.
- [x] En «Trabajo»: Pausar, Archivar, Borrar y Restaurar, con el efecto escrito al lado, como en la pantalla 06. Vaciar la papelera confirma con nombre y número de archivos.
- [x] «Te necesita» junta permisos e hilos que se detuvieron sin que la persona lo pidiera, de todos los proyectos, con su total en la barra. Lo arma la pantalla con lo que ya ofrecen `permisos` e `hilos`: no hace falta otro contrato. Las entregas sin ver llegan con los ayudantes (2B): hoy solo entrega la persona, así que ya las vio.
- [x] Pruebas de pantalla `rf_31` a `rf_36` y `rf_35`, con teclado y con «reducir movimiento».

---

# Corte 2B: reparto y ayudantes

Rama `feat/etapa-2b-ayudantes`, desde la 2A. Decisiones en el [ADR 0016](../adr/0016-servidor-de-ayudantes.md). Los contratos se escribieron primero y en un solo cambio, para que las piezas se construyan a la vez.

| Ronda | Agente (Sonnet) | Piezas | Archivos que son suyos |
|---|---|---|---|
| 1 | Reparto | 1 | `crates/modulos/reparto`, `crates/modulos/proyectos` |
| 1 | Servidor | 2 y la parte de 4 que atiende a la IA | `crates/modulos/delegacion`, `crates/modulos/motores` |
| 1 | Hilos | 3 y la parte de 4 que guarda y abre | `crates/modulos/hilos` |
| 1 | Pantallas | 5 | `app/src` |
| 2 | Auditoría de seguridad | 6 | solo lee |

Integra, prueba y hace los commits la sesión principal, que también une todo en `app/src-tauri`.

| Orden | Pieza | Módulos | Puntaje | Se comprueba con |
|---|---|---|---|---|
| 1 | Reglas de reparto, con tipo de tarea, modelo y motivo | reparto, proyectos, hilos | A3 R1 I1 C1 V0 = 7 | RF-38 |
| 2 | Servidor local, llave por turno y límites | delegacion, app, motores | A3 R3 I1 C1 V1 = 12 | RF-37 |
| 3 | Ayudantes como hilos hijos | hilos, delegacion | A2 R2 I1 C1 V0 = 8 | RF-37, 39 |
| 4 | Proponer hilos desde el chat | delegacion, hilos | A2 R1 I1 C1 V0 = 6 | RF-30 |
| 5 | Pantallas: propuesta, Agentes y Reparto | app | A2 R1 I0 C1 V2 = 7 | RF-30, 37 a 39 |
| 6 | Auditoría de seguridad del servidor, documentos | todos | A2 R3 I0 C1 V1 = 10 | amenazas de `seguridad.md` |

### 2B-1. Reglas de reparto

`reparto` 0.2.0, sin efectos como hoy. `Tarea`: planear, implementar, reorganizar, depurar, revisar, diseño, terminal, investigar, documentar, pruebas, sencilla u otra.

```rust
pub struct Regla { pub id: i64, pub texto: String, pub encendida: bool, pub tareas: Vec<Tarea>,
                   pub usa: Vec<Preferencia>, pub otra_empresa: bool, pub origen: Origen } // Fabrica, Persona, Aprendida
pub struct Preferencia { pub ia: Ia, pub modelo: Option<String>, pub esfuerzo: Option<String> }
```

`Caso` gana `tarea`, `construyo` (empresa del modelo) y `reglas`. `Trabaja` gana `modelo`, `esfuerzo` y `regla` con su texto. `modelo` es una familia (`opus`, `astra`): se busca en la lista que informa la CLI. Las doce [reglas de fábrica](../modulos/reparto.md#reglas-de-fábrica) se siembran por proyecto. Las que no eligen IA (1, 3, 7, 9 y 12) son texto que recibe la IA principal o límites de `delegacion`; se dice cuál es cuál.

- [x] `rf_38_cambiar_una_regla_cambia_la_siguiente_eleccion`, con el motivo a la vista.
- [x] `rf_38_gana_la_mas_especifica_y_si_empatan_la_de_arriba`
- [x] `rf_38_revisa_otra_empresa`: el Claude de Antigravity cuenta como Anthropic; si no hay otra empresa con cuota, pregunta.
- [x] `rf_11_ninguna_regla_usa_una_ia_apagada`
- [x] `en_un_empate_va_la_que_tenga_mas_cuota`, y sin dato de cuota, el orden del proyecto.
- [x] `un_modelo_que_ya_no_existe_no_detiene_el_turno`
- [x] Lo que la persona elige a mano gana siempre.

### 2B-2. Servidor

- [x] `rf_37_sin_llave_o_vencida_no_hace_nada`, con la llave de otro hilo y después de terminar el turno.
- [x] `rf_37_solo_escucha_en_este_equipo`
- [x] `rf_37_la_llave_no_sale_en_errores_ni_argumentos`
- [x] `rf_37_un_mensaje_enorme_o_a_medias_no_tumba_la_app`: tope de 1 MB y 10 s.
- [x] `rnf_06_apagado_no_arranca_nada`: sin herramientas, los hilos siguen igual.
- [x] En el encierro de Antigravity se ve el programa y se llega al puerto; se prueba con `bwrap` de verdad.

### 2B-3. Ayudantes

`delegar(tarea, objetivo)` guarda el hilo hijo y contesta al instante con número, IA, motivo y cuántos archivos del padre no viajan. `estado` y `resultado` como en [`delegacion`](../modulos/delegacion.md).

- [x] `rf_37_un_ayudante_no_puede_delegar`: no recibe la herramienta, y si la llama se niega.
- [x] `rf_37_no_tiene_mas_libertad_que_el_padre`, también si el padre baja de modo a la mitad.
- [x] `rf_37_el_cuarto_se_rechaza_con_su_motivo`; no gasta lugar de los hilos.
- [x] `rf_37_dos_nunca_escriben_en_la_misma_copia`
- [x] `rf_39_detenerlo_no_deja_procesos` y `rf_39_cambiar_su_ia_deja_un_nudo`
- [x] `detener_al_padre_detiene_a_sus_ayudantes`
- [x] El permiso que pide un ayudante aparece en «Te necesita» con el nombre del padre.

### 2B-4 y 2B-5. Propuesta y pantallas

- [x] `rf_30_proponer_no_abre_nada`; la persona cambia título, objetivo, IA y modo, quita partes y abre las que quiera.
- [x] `rf_30_una_propuesta_se_abre_una_sola_vez`, aunque se haga doble clic o se cierre la app.
- [x] Equipo › Reparto (pantalla 14): editar, ordenar con ratón y teclado, apagar y «Probar con un ejemplo», que solo llama a `reparto`.
- [x] Equipo › Agentes (pantalla 15): cada ayudante con IA, modelo, motivo, Detener y Cambiar de IA.

---

# Corte 2C: consumo y aprendizaje

Rama `feat/etapa-2c-consumo-y-aprendizaje`, desde la 2B. El consumo va primero: `aprendizaje` lo usa.

| Orden | Pieza | Módulos | Puntaje | Se comprueba con |
|---|---|---|---|---|
| 1 | Tipo de tarea por turno, precios con fecha y resúmenes | consumo, hilos | A2 R2 I0 C1 V0 = 7 | RF-58, 62 |
| 2 | Pausar, borrar y exportar | consumo | A1 R2 I0 C0 V0 = 5 | RF-62, 63 |
| 3 | Pantalla de consumo: resumen, tiempo, detalle y sin datos | app | A1 R1 I0 C1 V2 = 6 | RF-58, 62, 63 |
| 4 | Observar y ajustar | aprendizaje, proyectos | A3 R2 I2 C1 V1 = 11 | RF-48, 49, 53 |
| 5 | Pantalla «Lo que aprendí» | app | A1 R1 I0 C1 V2 = 6 | RF-49, 53 |
| 6 | Prueba con datos inventados de 60 días, documentos | todos | A1 R0 I0 C1 V2 = 4 | recorrido completo |

### 2C-1 a 2C-3. Consumo

- Tipo de tarea: el que dijo `delegar`; si no, por los archivos tocados (`docs/` es documentar); si no, «No disponible». Nunca lo adivina un modelo. Por archivos solo en modo Preguntar, que es donde se sabe todo lo que cambió.
- Los precios viven en `crates/modulos/consumo/precios.json`, sembrado con la [tabla consultada](../investigacion/telemetria.md#51-precios-oficiales-consultados-el-2026-12-23-usd-por-millón-tarifa-estándar), con fecha y fuente. Las filas no se editan: se agregan. La app no los descarga sola.
- Con solo el total del turno se usa el tramo bajo y se marca «estimado». Las cuentas van en millonésimas de dólar enteras, sin decimales flotantes.

- [x] `rf_58_usa_el_precio_de_la_fecha_del_turno` y `rf_58_dice_que_quedo_sin_precio`
- [x] `rf_58_el_efecto_de_la_cache_puede_ser_negativo`
- [x] `rf_62_las_partes_suman_el_total` en cada agrupación, con un turno que cruza la medianoche y un cambio de horario.
- [x] `rf_59_dos_ias_a_la_vez_cuentan_una_vez_en_el_reloj`
- [x] `rf_62_exportar_no_lleva_nombres_ni_rutas`; en el CSV, un texto que empieza con `=`, `+`, `-` o `@` no se vuelve fórmula.
- [x] `rf_63_en_pausa_no_se_guarda_nada`, ni al reabrir la app, y `rf_63_al_borrar_no_queda_ninguna_fila`
- [x] Pantallas 20 a 23. «No es lo que pagaste» siempre visible junto al dinero.

### 2C-4 y 2C-5. Aprendizaje

Empieza con seis ajustes de la [versión mínima](../investigacion/aprendizaje-continuo.md#versión-mínima-sin-llamar-a-ningún-modelo). Un ajuste es una `Regla` con origen `Aprendida`: `reparto` sigue siendo la única puerta.

- [x] `rf_48_antigravity_pasa_a_documentar_y_dice_por_que`, y `rf_48_apagada_en_el_proyecto_no_recibe_nada`
- [x] `rf_48_la_regla_de_la_persona_gana`
- [x] `rf_49_sin_respuesta_no_cambia_nada`
- [x] `rf_53_deshacer_devuelve_la_conducta_anterior` y `rf_53_al_borrar_no_queda_ningun_conteo`
- [x] `un_texto_del_repo_no_crea_ajustes`, `una_version_nueva_empieza_en_cero` y `tres_fallos_apagan_el_ajuste`
- [x] `nunca_toca_permisos_ias_apagadas_ni_dinero`

---

## Lo que hace falta de MiguelRumbo

1. Usar cada corte en un proyecto personal antes de dar por buena la etapa.
2. Un sí aparte para las pruebas con IAs reales. Previsto: 2A, 6 mensajes; 2B, 12; 2C, ninguno.
3. Decir si `~/Malacate` le parece bien como lugar de las copias.
4. Que otra IA revise las reglas de fábrica donde gana Claude: la investigación la hizo un modelo de Anthropic.

## Estado para retomar

- Hechos los tres cortes, cada uno en su rama y su pull request en borrador, apilados: `feat/etapa-2a-hilos` ([PR 8](https://github.com/MiguelRumbo/Malacate-AI/pull/8)) → `feat/etapa-2b-ayudantes` ([PR 9](https://github.com/MiguelRumbo/Malacate-AI/pull/9)) → `feat/etapa-2c-consumo-y-aprendizaje` ([PR 10](https://github.com/MiguelRumbo/Malacate-AI/pull/10)). Probados con IAs simuladas y Git real; con IAs reales, no.
- Las auditorías de seguridad del 2B y del 2C están hechas y sus hallazgos, corregidos.
- Siguiente paso exacto: la etapa 2 está construida y no le queda código pendiente conocido. Falta el recorrido en la ventana real y las pruebas con IAs reales, que necesitan la computadora de MiguelRumbo. En la nube se puede hacer que las pruebas de `hilos` no dependan de tiempos (ver los pendientes de la bitácora del 2C).
- Las etapas 3 a 5 esperan un sí de MiguelRumbo.
- No unir ningún pull request sin el sí de MiguelRumbo.
