# Plan de la etapa 1: continuidad

> **Para agentes:** una tarea por agente, con prueba primero. No hagas commit. Lee antes `AGENTS.md`, este plan y el documento del módulo.

**Meta:** una ventana donde conversas con tus IAs y el trabajo sobrevive a quedarse sin cuota y a cerrar la app.

**Diseño:** [diseño de Malacate](../specs/2026-12-23-malacate-design.md), [requisitos](../requisitos.md), [arquitectura](../arquitectura.md), [ADR 0011](../adr/0011-dependencias-de-la-ventana.md), [ADR 0012](../adr/0012-encierro-de-antigravity.md)

**Aprobación:** [MiguelRumbo], 2026-12-23, con los ADR 0011 y 0012 y sus descargas. Los mensajes a IAs reales necesitan otro sí.

## Tres cortes

La etapa tiene 27 requisitos funcionales y diez módulos. Se parte en tres entregas que se pueden usar; cada una va en su rama y se prueba en un proyecto personal antes de seguir.

| Corte | Al terminarlo puedes… | Requisitos |
|---|---|---|
| **1A. Primera ventana** | Abrir Malacate, agregar un proyecto, conversar con una IA, aprobar lo delicado, detenerla, y cerrar la app sin perder nada | RF-10, 12, 13, 14, 20, 24, 25, 47 |
| **1B. Relevo** | Ver tu cuota, y que al agotarse una IA siga otra con todo el contexto, o que el trabajo espere y continúe solo | RF-11, 15, 16, 17, 18, 19, 22, 26, 27, 28, 57, 59 |
| **1C. Contexto y rescate** | Adjuntar archivos, ver qué ocupa la conversación, rescatar worktrees a medias, guardar reglas y cambiar ajustes | RF-21, 23, 29, 54, 55, 56, 64 y RNF-09 |

La etapa se da por buena al cerrar 1C: un hilo sobrevive a un límite real y a cerrar la app a la mitad.

El 1A va con detalle. El 1B y el 1C tienen aquí su alcance y su orden; su plan detallado se escribe al llegar, con lo aprendido.

---

# Corte 1A: primera ventana

**Arquitectura:** `nucleo` abre la base y reparte avisos. `hilos` guarda el mensaje, abre el turno en `motores`, consulta a `permisos` y guarda cada evento. `app/src-tauri` arma los módulos y expone comandos; la pantalla solo habla con él.

## Lo que todavía no hace

- **Cambiar de IA en una conversación.** Cada proyecto empieza con una IA y se queda con ella hasta el 1B: sin el paquete de contexto, la segunda empezaría sin saber nada.
- Medir cuota en pantalla, abrir hilos paralelos, Sin freno y Ajustes. No se muestran botones que no hagan nada.
- Tapar secretos en la conversación guardada: llega en el 1B, antes de que algo pase de una empresa a otra. Hasta entonces, no pegar contraseñas en el chat.

## Reglas para todas las tareas

- Un módulo solo depende de `nucleo` y `contratos`. Solo `app/src-tauri` y `ensayo` conocen módulos concretos.
- Se guarda en disco antes de actuar. El evento y el cambio de estado van en la misma transacción.
- Un dato ausente es `None` y en pantalla «No disponible», nunca 0.
- Pruebas sin red ni cuota, con el motor simulado y bases temporales.
- Todo texto de pantalla vive en `app/src/textos/es.ts`. Colores y medidas, solo desde los tokens de `.interface-design/system.md`.
- Comentarios mínimos y nombres en español. Sin dependencias fuera del ADR 0011.
- `cargo test --workspace` y `npm test` en verde, sin avisos.

## Lo que más puede fallar

1. **La app se cierra con un mensaje a medias.** No se reenvía solo, porque podría repetir acciones: queda interrumpido y la persona decide (A6).
2. **Se aprueba un permiso que ya venció.** No se ejecuta nada y la pantalla lo dice (A4 y A6).
3. **La carpeta es parte de otro proyecto, la carpeta personal o el disco entero.** Se rechaza con el motivo (A3).
4. **Se abre la app dos veces.** La segunda avisa y se cierra; no toca la base (A2 y A7).
5. **La respuesta trae HTML, enlaces o miles de líneas.** Se ve como texto, no ejecuta nada y la ventana responde (A8 y A9).

## Tareas

| Tarea | Puntaje | Quién | Ronda |
|---|---|---|---|
| A1 Contratos y fronteras | A3 R1 I0 C0 V0 = 5 | orquestador, Opus | 1 |
| A2 Núcleo | A1 R2 I0 C1 V0 = 6 | implementador, Sonnet | 2 |
| A8 Piezas visuales | A1 R1 I0 C1 V3 = 7 | implementador, Sonnet | 2 |
| A3 Proyectos | A1 R1 I0 C1 V0 = 4 | implementador, Sonnet | 3 |
| A4 Solicitudes de permiso | A1 R3 I0 C1 V0 = 8 | implementador, Opus: es seguridad | 3 |
| A5 Encierro de Antigravity | A1 R3 I1 C1 V1 = 10 | orquestador, Opus: es seguridad | 3 |
| A6 Hilos | A2 R2 I1 C1 V0 = 8 | implementador, Sonnet | 4 |
| A7 Puente y ventana | A2 R2 I1 C1 V1 = 9 | orquestador, Opus | 5 |
| A9 Pantallas | A2 R1 I1 C1 V2 = 8 | implementador, Sonnet | 5 |
| A10 Revisión y seguridad | A2 R3 I1 C1 V0 = 10 | revisor y auditor, Opus | 6 |
| A11 Prueba de uso | A1 R1 I1 C0 V2 = 6 | MiguelRumbo, con el orquestador | 7 |

Solo A7 necesita la librería del sistema. A8 y A9 se ven antes en un navegador, con un puente simulado.

### A1. Contratos y fronteras

Archivos: `crates/contratos/src/{avisos,hilos,motores,permisos,proyectos}.rs`, `crates/contratos/src/tipos.rs` (prueba), `crates/contratos/tests/fronteras.rs`.

```rust
// proyectos 0.1.0
struct Reglas { ias: Vec<Ia>, modo: Modo }          // ias en orden de preferencia
struct Proyecto { id: i64, nombre: String, carpeta: PathBuf, reglas: Reglas }
enum ErrorProyectos { CarpetaEnUso { proyecto: String }, CarpetaInvalida(String), NombreVacio, NoExiste, ReglaInvalida(String), Base(String) }
trait Proyectos: Send + Sync {
    fn registrar(&self, carpeta: &Path, nombre: &str, ia: Ia) -> Result<Proyecto, ErrorProyectos>;
    fn listar(&self) -> Result<Vec<Proyecto>, ErrorProyectos>;
    fn obtener(&self, id: i64) -> Result<Proyecto, ErrorProyectos>;
    fn cambiar_reglas(&self, id: i64, reglas: Reglas) -> Result<Proyecto, ErrorProyectos>;
}

// permisos 0.3.0
struct Solicitud { id: i64, hilo: i64, accion: Accion, motivo: String, creada: i64 }
enum Respuesta { Permitida, Negada, Vencida }
enum ErrorPermisos { YaResuelta, Vencida, NoExiste, Base(String) }
trait Permisos: Send + Sync {
    fn evaluar(&self, modo: Modo, accion: &Accion, carpeta: &Path) -> Veredicto;
    fn pedir(&self, hilo: i64, accion: &Accion, motivo: &str) -> Result<Solicitud, ErrorPermisos>;
    fn respuesta(&self, id: i64) -> Result<Option<Respuesta>, ErrorPermisos>;
    fn resolver(&self, id: i64, permitir: bool) -> Result<(), ErrorPermisos>;
    fn pendientes(&self) -> Result<Vec<Solicitud>, ErrorPermisos>;
    fn vencer(&self, hilo: Option<i64>) -> Result<(), ErrorPermisos>;   // None: todas
}

// motores 0.3.0: se agrega a Motor
fn modos(&self) -> Vec<Modo>;                        // vacío: no se puede ofrecer

// hilos 0.1.0
enum Motivo { AppCerrada, Detenido, SinCuota { reinicio: Option<i64> }, SinSesion, Error(String) }
enum Estado { Listo, Trabajando, EsperaPermiso, Interrumpido(Motivo) }
struct Hilo { id: i64, proyecto: i64, estado: Estado }
struct Envio { texto: String, modelo: Option<String>, esfuerzo: Option<String>, modo: Modo }
struct EnCola { id: i64, envio: Envio }
enum Contenido {
    Mensaje(String), Inicio { ia: Ia, modelo: Option<String>, esfuerzo: Option<String>, modo: Modo },
    Texto(String), AccionInicia { id: String, que: String }, AccionTermina { id: String, bien: bool, salida: String },
    Permiso(Solicitud), PermisoResuelto { solicitud: i64, respuesta: Respuesta },
    Consumo(Consumo), Contexto { usados: u64, ventana: Option<u64> }, Interrumpido(Motivo), Fin,
}
struct Evento { numero: i64, turno: i64, cuando: i64, contenido: Contenido }   // cuando: ms Unix
enum ErrorHilos { NoExiste, TextoVacio, SinTurno, NadaQueContinuar, YaEnviado, ModoNoDisponible, IaNoPermitida, Base(String) }
trait Hilos: Send + Sync {
    fn principal(&self, proyecto: i64) -> Result<Hilo, ErrorHilos>;            // lo crea si falta
    fn enviar(&self, hilo: i64, envio: Envio) -> Result<EnCola, ErrorHilos>;
    fn cola(&self, hilo: i64) -> Result<Vec<EnCola>, ErrorHilos>;
    fn retirar(&self, mensaje: i64) -> Result<(), ErrorHilos>;
    fn detener(&self, hilo: i64) -> Result<(), ErrorHilos>;
    fn continuar(&self, hilo: i64) -> Result<(), ErrorHilos>;
    fn historia(&self, hilo: i64, antes_de: Option<i64>, cuantos: u32) -> Result<Vec<Evento>, ErrorHilos>;
    fn cerrar(&self);                                                          // detiene todo al salir
}

// avisos 0.1.0
enum Aviso { Proyecto(Proyecto), HiloEstado { hilo: i64, estado: Estado }, HiloEvento { hilo: i64, evento: Evento }, HiloCola { hilo: i64 }, Permiso(Solicitud), PermisoResuelto { id: i64, respuesta: Respuesta } }
```

- [x] Prueba `rnf_05_ningun_modulo_depende_de_otro`: lee cada `Cargo.toml` de `crates/modulos` y falla si depende de otro módulo.
- [x] Prueba `tipos_de_pantalla_al_dia`: genera `app/src/contratos.ts` con `ts-rs` y falla si el archivo guardado es distinto. Va dentro de `src/`, con `cfg_attr(test, derive(TS))`, y los `i64` salen como `number`.
- [x] Escribir los contratos, `modos` en los cuatro adaptadores (Claude y Codex: Plan, Preguntar, Auto; Antigravity: vacío hasta A5; simulado: los tres) y actualizar los documentos de módulo.

### A2. Núcleo

Archivos: `crates/nucleo/src/{lib,base,avisos,candado}.rs`.

```rust
impl Base   { fn abrir(archivo: &Path) -> Result<Base, ErrorBase>; fn migrar(&self, modulo: &str, pasos: &[&str]) -> Result<(), ErrorBase>; fn con<T>(&self, f: impl FnOnce(&mut Connection) -> rusqlite::Result<T>) -> Result<T, ErrorBase>; }
impl Avisos { fn publicar(&self, aviso: Aviso); fn escuchar(&self) -> Receiver<Aviso>; }
fn candado(carpeta: &Path) -> Result<Candado, YaAbierta>;   // se suelta al cerrar el proceso
fn ahora() -> i64;                                           // ms Unix
```

- [x] `rnf_12_abre_una_base_anterior`: con el paso 1 aplicado y una fila, aplica el 2 y la fila sigue.
- [x] `no_abre_una_base_mas_nueva`: con más pasos de los conocidos devuelve error y no cambia el archivo.
- [x] `un_paso_que_falla_no_deja_nada_a_medias`.
- [x] `la_base_es_solo_de_la_persona`: carpeta `0700` y archivo `0600` en Linux.
- [x] `la_segunda_app_no_entra`: el segundo `candado` devuelve `YaAbierta`.
- [x] `un_oyente_cerrado_no_estorba`: los demás siguen recibiendo avisos.
- [x] Usar WAL, `foreign_keys` y `synchronous=FULL`. El candado usa `File::try_lock`.
- [x] Crear `docs/modulos/nucleo.md`.

### A3. Proyectos

Archivos: `crates/modulos/proyectos/src/{lib,repositorio}.rs`.

- [x] `rf_10_la_misma_carpeta_no_entra_dos_veces`, también por enlace simbólico (L-0001). La ruta real es `UNIQUE` en la base.
- [x] `rf_10_ni_una_carpeta_dentro_de_otra`, en ambos sentidos: permitiría saltarse la lista de IAs.
- [x] `rechaza_la_carpeta_personal_y_el_disco`, y un archivo o una ruta que no existe: `CarpetaInvalida`.
- [x] `empieza_con_una_ia_y_en_auto`; si esa IA no ofrece Auto, la pantalla propone el primero de `modos`.
- [x] `cambiar_reglas` rechaza una lista vacía, una IA repetida y Sin freno.

### A4. Solicitudes de permiso

Archivos: `crates/modulos/permisos/src/{lib,solicitudes,repositorio}.rs`. `evaluar` no cambia.

- [x] `rf_20_resolver_dos_veces_no_cambia_la_primera`: devuelve `YaResuelta`.
- [x] `rf_20_aprobar_una_vencida_no_permite_nada`: devuelve `Vencida` y `respuesta` sigue en `Vencida`.
- [x] `al_abrir_todo_lo_pendiente_vence`, con `vencer(None)`.
- [x] `rnf_03_un_error_de_la_base_no_es_un_si`: `respuesta` devuelve error y nunca `Permitida`.
- [x] Publicar `Aviso::Permiso` y `Aviso::PermisoResuelto` después de guardar.

### A5. Encierro de Antigravity

Archivos: `crates/modulos/motores/src/encierro.rs`, `adaptadores/antigravity.rs`.

```rust
fn envolver(programa: &Path, argumentos: &[String], carpeta: &Path, escribe: bool) -> Result<(PathBuf, Vec<String>), String>;
```

Todo el disco en solo lectura; carpeta personal, `/tmp`, `/run/user`, `/media` y `/mnt` vacíos. Se montan encima: la copia (escritura solo en Auto), `.git` completa en solo lectura (con `.git/commondir` se podía redirigir su configuración), credenciales del proyecto tapadas, su carpeta de sesiones y las carpetas de herramientas del `PATH` en solo lectura y sin credenciales. En un worktree también se monta la carpeta de Git del repositorio principal, con la misma protección. El bus pasa por `xdg-dbus-proxy --filter --talk=org.freedesktop.secrets`.

- [x] Pruebas con un programa común en vez de `agy`: `escribe_en_su_copia_y_ve_la_historia_de_git`, `no_escribe_fuera`, `no_cambia_ni_mueve_git`, `no_ve_llaves_ni_otras_ias`, `en_plan_no_escribe`, `al_cerrar_no_queda_ningun_proceso`, incluido el proxy.
- [x] Protegidos también los archivos que dan permisos o lanzan programas (`.claude`, `.codex`, `.vscode`, `.github/workflows`…): los que existan, en solo lectura. Crear uno nuevo no se impide; tras cada turno se avisa si apareció.
- [x] `sin_bwrap_no_se_ofrece`: `modos` vacío. Con él: Plan y Auto.
- [x] Comprobación manual sin cuota: `agy models` responde dentro del encierro.
- [x] Actualizar `docs/modulos/motores.md` y `docs/seguridad.md`.

### A6. Hilos

Archivos: `crates/modulos/hilos/src/{lib,repositorio,turno}.rs`. Un hilo del sistema por turno; `turno.rs` repite `Sesion::siguiente(100 ms)`, revisa si hay que detener y, si espera permiso, `Permisos::respuesta`. Se construye con `abrir(base, avisos, Arc<dyn Proyectos>, Arc<dyn Permisos>, Vec<Arc<dyn Motor>>)`.

- [x] `rf_12_guarda_la_respuesta_conforme_llega`: el texto se guarda cada 500 ms y al cambiar de evento; se avisa a la pantalla solo lo ya guardado.
- [x] `rf_13_el_mensaje_llega_al_disco_antes_que_a_la_ia`: con un motor que falla al iniciar, el mensaje sigue ahí.
- [x] `rf_13_dos_mensajes_salen_en_orden` (L-0002); `retirar` funciona mientras no haya salido y después devuelve `YaEnviado`.
- [x] `rf_14_detener_conserva_lo_hecho`: deja `Interrumpido(Detenido)`, sin procesos vivos, y la cola no avanza sola.
- [x] `rf_20_sin_respuesta_no_hay_accion`: el motor simulado no escribe el archivo hasta el sí; con no, vencida o error, no lo escribe.
- [x] `rf_24_al_abrir_marca_lo_interrumpido`: con un turno en curso en la base, `abrir` deja `Interrumpido(AppCerrada)` y no reenvía nada.
- [x] `rf_24_continuar_retoma_la_sesion`: usa la última `EventoMotor::Sesion` de esa IA y el texto fijo «Continúa donde quedaste. Revisa primero qué quedó hecho.». Si la IA nunca abrió sesión, manda el mensaje original.
- [x] `rf_25_usa_lo_elegido`: el `Pedido` lleva modelo, esfuerzo y modo del envío; un modo fuera de `modos` devuelve `ModoNoDisponible`.
- [x] `rf_11_una_ia_no_permitida_no_recibe_nada`: se leen las reglas al abrir cada turno.
- [x] Un límite deja `Interrumpido(SinCuota)` con su hora; el mensaje no se pierde.
- [x] `Consumo` se guarda como evento: el 1B lo podrá contar desde el primer día.

### A7. Puente y ventana

Archivos: `app/src-tauri/{Cargo.toml,tauri.conf.json,capabilities/principal.json,src/main.rs,src/comandos.rs}`, `Cargo.toml`.

Comandos: `proyectos`, `elegir_carpeta`, `registrar_proyecto`, `motores` (IA, versión o motivo de que falte, modelos y modos), `hilo_principal`, `historia`, `cola`, `enviar`, `retirar`, `detener`, `continuar`, `permisos_pendientes`, `resolver_permiso`. Cada uno llama a un solo servicio. Los `Aviso` llegan a la pantalla por un único evento, `aviso`.

- [x] Datos en la carpeta de datos del sistema, identificador `ai.malacate.app`.
- [x] `registrar_proyecto` solo acepta la carpeta que devolvió el diálogo, no una ruta escrita por la pantalla.
- [x] Política de contenido sin orígenes externos ni código en línea; sin permisos de archivos ni de terminal para la pantalla.
- [x] Al cerrar la ventana con un turno en marcha: preguntar, y `Hilos::cerrar` antes de salir.
- [x] `MALACATE_SIMULADO=1` arma motores simulados con una base aparte, para probar sin gastar cuota.
- [x] Prueba: enviar, aprobar y leer la historia por los comandos, con motor simulado.

### A8. Piezas visuales

Archivos: `app/{package.json,vite.config.ts,tsconfig.json,index.html}`, `app/src/ui/`, `app/src/textos/es.ts`, `app/src/puente.ts`.

- [x] `tokens.css` con los 19 colores en claro y oscuro, tipografías incluidas y medidas de `system.md`. Sigue el tema del sistema.
- [x] Piezas: botón, riel, nombre de IA, mensaje, respuesta, acción, bloque grana, caja de escribir, menú, aviso de estado.
- [x] `respuesta_sin_html`: `<img onerror>` y `<script>` se ven como texto; un enlace no navega y muestra su dirección.
- [x] `rf_47_sin_movimiento`: con «reducir movimiento», la punta del riel no late.
- [x] Todo se usa con teclado; `Escape` cierra menús y el foco vuelve a su botón.
- [x] `puente.ts` es el único archivo que habla con Tauri; una prueba lo vigila.

### A9. Pantallas

Archivos: `app/src/modulos/{proyectos,hilos,motores,permisos}/`, `app/src/App.tsx`. Referencias: `01-proyecto`, `02-hilo`, `04-modelo-esfuerzo-y-modo` y `25-estados` en `diseno/pantallas/`.

- [x] Barra lateral: proyectos con su estado y motores con «Listo», «Sin instalar» o «Inicia sesión».
- [x] Agregar proyecto: carpeta, nombre, IA y la pregunta de confianza, porque las instrucciones de esa carpeta influirán en la IA.
- [x] Conversación: riel, mensajes en cola con «No enviar», acciones plegadas y respuesta que crece sin mover lo que se está leyendo.
- [x] Permiso: qué quiere hacer, por qué se detuvo, el comando exacto, **Permitir** y **No permitir**. Aprobar pide una pulsación clara: `Enter` en la caja de escribir nunca aprueba.
- [x] Caja: modelo, esfuerzo y modo según lo que informe cada IA; **Enviar** cambia a **Detener** mientras trabaja.
- [x] Estados: sin proyectos, proyecto nuevo, interrumpido, sin cuota con su hora, sin sesión y error, cada uno con qué se conservó y qué sigue.
- [x] Carga 200 eventos y pide los anteriores al subir. Una salida larga se corta en pantalla con «Ver todo».
- [x] Comparar con las pantallas aprobadas en claro y oscuro, a 1440 y 1100 de ancho.

### A10. Revisión y seguridad

- [x] Revisor contra este plan y auditor sobre A4 a A7: escapar del encierro, aprobar por engaño, comandos del puente y texto malicioso en la conversación.
- [x] `npm audit`, `cargo audit` y búsqueda de secretos en el cambio.
- [x] Cada hallazgo se corrige con una prueba que lo reproduce.

### A11. Prueba de uso

Primero con motores simulados, sin cuota. Después, **con permiso**, en un proyecto personal: hasta 5 mensajes por IA, 15 en total. Si una corrección pide más, se pregunta antes.

- [x] Pedir un cambio pequeño. El proyecto se agregó directo a la base: el diálogo para elegir carpeta sigue sin probar.
- [x] Pedir que publique, y no permitirlo.
- [x] Detener una respuesta a la mitad y continuar.
- [x] Cerrar la app a la mitad, abrirla y continuar.
- [x] Comprobar que Antigravity trabaja en Auto y pide permiso para ejecutar.
- [ ] Bitácora, lecciones, documentos al día y pull request del corte.

---

# Corte 1B: relevo

| Orden | Qué | Módulo | Se comprueba con |
|---|---|---|---|
| B1 | Leer cuota al abrir, tras cada turno y al llegar un límite; guardar ventana, reinicio, antigüedad y origen | cuotas | RF-19, RF-27: sin dato, sin ventana de 5 horas, dos grupos, dato viejo |
| B2 | Elegir quién sigue con una función sin efectos | reparto | RF-11, RF-18: tabla de casos |
| B3 | Armar el paquete, delimitar lo ajeno (L-0005), tapar secretos y guardar decisiones | contexto | RF-17, RF-22: texto que imita una sección, historia mayor que el tope |
| B4 | Estado de Git del paquete, sin ejecutar nada del repo (L-0003) | git | repo con `core.fsmonitor` malicioso |
| B5 | Relevo automático y a petición, espera y continuación sola | hilos | RF-15, RF-16, RF-28, también cerrando la app durante la espera |
| B6 | Medir tokens y tiempos, incluidos los turnos del 1A | consumo | RF-57, RF-59: el mismo turno dos veces |
| B7 | Medidores, nudo, «Ver lo que recibió», anillo de contexto y lista de IAs del proyecto | app | RF-26 y pantallas 02, 19 y 25 |

## Cómo se construye

Decisiones en el [ADR 0013](../adr/0013-relevo-entre-ias.md). Rama `feat/etapa-1b-relevo`. Rigen las reglas del 1A.

| Tarea | Puntaje | Quién | Ronda |
|---|---|---|---|
| B0 Contratos y esqueletos | A3 R1 I1 C0 V0 = 6 | orquestador, Opus | 1 |
| B1 `cuotas` | A1 R1 I1 C1 V0 = 5 | implementador, Sonnet | 2 |
| B2 `reparto` | A1 R1 I0 C0 V0 = 3 | orquestador | 2 |
| B3 `contexto` y tapar secretos en `nucleo` | A2 R2 I1 C1 V0 = 8 | implementador, Sonnet | 2 |
| B4 `git` | A1 R2 I1 C1 V0 = 7 | implementador, Sonnet | 2 |
| B6 `consumo` | A1 R1 I0 C1 V0 = 4 | implementador, Sonnet | 2 |
| B5 `hilos` y armado de la app | A3 R2 I1 C0 V1 = 9 | orquestador, Opus | 3 |
| B7 Pantallas | A2 R1 I1 C2 V3 = 10 | implementador; revisa Opus | 3 |
| B8 Auditoría, revisión y ventana real | A2 R3 I1 C2 V2 = 13 | auditor, revisor y orquestador, Opus | 4 |

## Lo que más puede fallar

1. **Un relevo manda contexto a una IA quitada de la lista.** Las reglas se leen en cada elección, también al terminar la espera (B5).
2. **Dos IAs agotadas se relevan sin fin.** Cada mensaje recuerda las que ya no pudieron y tiene un tope de turnos (B2 y B5).
3. **La hora de reinicio ya pasó o es de hace un segundo.** No se repite sin pausa: cuenta como desconocida (B1).
4. **Se cierra la app durante la espera.** Al abrir sigue esperando, o continúa si ya es hora (B5).
5. **La historia trae un texto que imita al paquete o una llave.** Va como dato y tapada (B3).

- [x] B0
- [x] B1
- [x] B2
- [x] B3
- [x] B4
- [x] B5
- [x] B6
- [x] B7
- [x] B8

# Corte 1C: contexto y rescate

| Orden | Qué | Módulo | Se comprueba con |
|---|---|---|---|
| C1 | Listar worktrees, detectar los atascados y retomar uno | git, hilos | RF-23: borrado a mano, con cambios, enlace hacia fuera (L-0004) |
| C2 | Adjuntar, fijar y elegir qué IA recibe cada cosa | contexto | RF-54, RF-55: la IA apagada no ve ni el nombre |
| C3 | Desglose y liberar espacio | contexto, motores | RF-56 |
| C4 | Reglas de permiso por proyecto | permisos | RF-21: ninguna permite algo de la lista |
| C5 | Ajustes y Sin freno con aviso | nucleo, app | RF-29 |
| C6 | Entorno y resultados del proyecto | hilos, app | RF-64 |
| C7 | Conversación de 10,000 eventos | app, hilos | RNF-09: se mide y se fija el umbral |
| C8 | Windows 11 | todos | RNF-08: compilar y probar; Antigravity apagado |

## Cómo se construye

Decisiones en el [ADR 0014](../adr/0014-contexto-y-rescate.md). Rama `feat/etapa-1c-contexto-y-rescate`. Rigen las reglas del 1A. Se construye desde la nube, sin las CLIs ni cuentas reales: cada pieza se sube completa, con sus pruebas, para poder retomarla en cualquier momento.

- [x] C1. Copias a medias: lista, estado, hilo propio y pantalla «Trabajo»
- [x] C2. Archivos, carpetas y enlaces: fijar, elegir qué IA recibe cada uno, contraseñas tapadas y pantalla «Contexto»
- [x] C3. Desglose del anillo, partes marcadas como estimadas y «Liberar espacio»
- [x] C4. Frenos propios y «Permitir siempre este comando», con su pantalla en Ajustes
- [x] C5. Ajustes: colores de la app, modo inicial por proyecto y Sin freno con confirmación. Falta probar Sin freno con las CLIs reales
- [x] C6. Panel «Entorno» y archivos creados con la IA que los hizo
- [x] C7. Medida con 10,024 eventos en la ventana; umbral en RNF-09 y dos pruebas
- [ ] C8. Hecho desde Linux: todo el código y las pruebas pasan la revisión de tipos para Windows (`cargo check --target x86_64-pc-windows-gnu`), y se agregó el icono `.ico` que faltaba para compilar. Falta, en un Windows 11 de verdad:
  - compilar y correr las pruebas; varias crean enlaces, que ahí piden el modo de desarrollador;
  - revisar el freno con PowerShell y `cmd`: hoy solo conoce los comandos de Linux y macOS;
  - abrir la ventana, y confirmar que Antigravity sale apagada
- [ ] C9. Anotar los archivos creados aunque la app muera a mitad del turno (RF-64). Salió de la prueba real del 2026-12-24

## Lo que hace falta de MiguelRumbo

1. Aprobar este plan y los ADR [0011](../adr/0011-dependencias-de-la-ventana.md) y [0012](../adr/0012-encierro-de-antigravity.md).
2. Instalar la librería de la ventana; pide su contraseña: `sudo apt install libwebkit2gtk-4.1-dev`.
3. Permitir la descarga de las piezas del ADR 0011 y de `rustfmt`, `clippy` y `cargo-audit`.
4. Dar otro sí antes de A11, porque gasta cuota.
