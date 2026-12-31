// Generado desde crates/contratos con MALACATE_TIPOS=1. No editar.

export type VersionNueva = { 
/**
 * Sin la `v`, como `0.1.2`.
 */
version: string, 
/**
 * Las novedades. Se muestran como texto.
 */
notas: string, };

export type ErrorActualizar = { "tipo": "GitHub", "dato": ErrorGitHub } | { "tipo": "SinInstalador" } | { "tipo": "Falsa" } | { "tipo": "AlDia" } | { "tipo": "Fallo", "dato": string };

export type ErrorNube = { "tipo": "Apagada" } | { "tipo": "SinPermiso", "dato": Ia } | { "tipo": "NoRecibe", "dato": Ia } | { "tipo": "NoInstalada", "dato": Ia } | { "tipo": "SinPublicar" } | { "tipo": "TextoVacio" } | { "tipo": "MuyLargo" } | { "tipo": "Cambio" } | { "tipo": "Ocupada" } | { "tipo": "NoExiste" } | { "tipo": "Fallo", "dato": string };

export type Mandado = { id: number, hilo: number, ia: Ia, encargo: string, rama: string, 
/**
 * Dónde verlo, si la CLI lo dijo.
 */
enlace: string | null, 
/**
 * Milisegundos Unix.
 */
cuando: number, };

export type PorEncargar = { ia: Ia, 
/**
 * El que vio la persona.
 */
commit: string, encargo: string, };

export type PorMandar = { repositorio: string, publico: boolean, rama: string, commit: string, 
/**
 * Archivos cambiados que esa nube no verá, porque no están guardados en Git.
 */
sin_guardar: number, 
/**
 * Las que pueden recibir un encargo. Las demás se usan desde su propia terminal.
 */
ias: Array<Ia>, 
/**
 * De esas, a cuáles dejó la persona recibir el código de este proyecto.
 */
permitidas: Array<Ia>, };

export type Ia = "Claude" | "Codex" | "Antigravity" | "OpenCode" | "Copilot";

export type Modelo = { id: string, nombre: string, 
/**
 * Vacío si la CLI no informa esfuerzos para este modelo.
 */
esfuerzos: Array<string>, 
/**
 * Corre en este equipo: lo que se le manda no sale a internet.
 */
local: boolean, };

export type Consumo = { modelo: string | null, entrada_nueva: number | null, cache_leida: number | null, cache_escrita: number | null, salida: number | null, 
/**
 * Ya va dentro de `salida`.
 */
razonamiento: number | null, };

export type ClaseDeUso = "Skill" | "Plugin" | "Conector" | "Subagente";

export type UsoAnotado = { clase: ClaseDeUso, nombre: string, 
/**
 * El que lo trae, si la CLI lo dice.
 */
plugin: string | null, 
/**
 * El subagente que lo usó. `None`: la conversación principal.
 */
subagente: string | null, 
/**
 * Cero si solo lo heredó de quien lo abrió.
 */
veces: number, fallas: number, 
/**
 * De un conector: cada herramienta y cuántas veces.
 */
herramientas: Array<[string, number]>, 
/**
 * Los de las respuestas en que intervino, uno por modelo. Una respuesta puede contar en varias filas. `None`: la IA
 * no informa los de cada respuesta.
 */
tokens: Array<Consumo> | null, };

export type Modo = "Plan" | "Preguntar" | "Auto" | "SinFreno";

export type Accion = { "tipo": "Leer", "dato": { rutas: Array<string>, } } | { "tipo": "Escribir", "dato": { rutas: Array<string>, } } | { "tipo": "Ejecutar", "dato": { comando: string, carpeta: string | null, } } | { "tipo": "Red", "dato": { destino: string, } } | { "tipo": "Herramienta", "dato": { nombre: string, } } | { "tipo": "Conector", "dato": { conector: string, herramienta: string, 
/**
 * Lo que se le manda, en JSON.
 */
datos: string, } } | { "tipo": "Navegar", "dato": { paso: PasoWeb, 
/**
 * `localhost:3000` o `ejemplo.com`.
 */
sitio: string, 
/**
 * Es una página de este equipo.
 */
propio: boolean, 
/**
 * La dirección, el elemento o lo que se escribe, tal cual.
 */
que: string, } } | { "tipo": "Manejar", "dato": { paso: PasoEscritorio, 
/**
 * «Blender: castillo.blend». Vacía al pedir una.
 */
ventana: string, 
/**
 * Suena a borrar, enviar, comprar o cerrar.
 */
delicado: boolean, 
/**
 * Lo que va a hacer, con las palabras de la IA y lo que se manda de verdad.
 */
que: string, } } | { "tipo": "Extension", "dato": { paso: PasoExtension, 
/**
 * «Docker: tienda-web».
 */
donde: string, 
/**
 * La orden o la consulta, tal cual.
 */
que: string, } } | { "tipo": "Preguntar", "dato": { preguntas: Array<Pregunta>, } } | { "tipo": "Desconocida", "dato": { que: string, } };

export type Solicitud = { id: number, hilo: number, accion: Accion, motivo: string, 
/**
 * Milisegundos Unix.
 */
creada: number, 
/**
 * Se puede permitir para siempre.
 */
recordable: boolean, 
/**
 * Los programas que se pueden permitir durante este hilo.
 */
programas: Array<string>, };

export type Respuesta = "Permitida" | "Negada" | "Vencida";

export type ErrorPermisos = { "tipo": "YaResuelta" } | { "tipo": "Vencida" } | { "tipo": "NoExiste" } | { "tipo": "NoRecordable" } | { "tipo": "TextoVacio" } | { "tipo": "MuyLargo" } | { "tipo": "YaEsta" } | { "tipo": "ConSecreto" } | { "tipo": "FaltaContestar" } | { "tipo": "Base", "dato": string };

export type Apariencia = "Sistema" | "Clara" | "Oscura";

export type Fondo = "Tejido" | "Liso";

export type Ajustes = { apariencia: Apariencia, fondo: Fondo, 
/**
 * Cuántos trabajan al mismo tiempo en toda la app, de 1 a 8. Los chats principales no cuentan.
 */
hilos_a_la_vez: number, 
/**
 * Las IAs pueden pedir ayudantes y proponer hilos.
 */
ayudantes: boolean, 
/**
 * Leer y publicar en GitHub. Apagado, Malacate no lo usa para nada.
 */
github: boolean, 
/**
 * La vista previa de las páginas de este equipo.
 */
vista: boolean, 
/**
 * Pedir lo mismo a dos IAs y elegir sin saber cuál es cuál.
 */
comparar: boolean, 
/**
 * Correr pasos en orden, con paradas. Apagado no se inicia ninguno; los que ya van siguen.
 */
pipelines: boolean, 
/**
 * Los conectores y las skills. Apagado, ninguna IA los recibe.
 */
capacidades: boolean, 
/**
 * Que se pueda abrir una consola en la carpeta de un hilo.
 */
terminal: boolean, 
/**
 * Que empiece sola lo programado.
 */
agenda: boolean, 
/**
 * Que una IA abra y maneje páginas en su propia ventana.
 */
navegador: boolean, 
/**
 * Que una IA use la ventana de otra app que la persona elija. Viene apagado: lo que se ve ahí va a la IA.
 */
escritorio: boolean, 
/**
 * Mandar trabajo a la nube de una IA. Viene apagado: saca el proyecto de este equipo.
 */
nube: boolean, 
/**
 * Preguntar a GitHub si hay una versión nueva de Malacate. Instalarla siempre lo decide la persona.
 */
buscar_versiones: boolean, 
/**
 * Un aviso del sistema si algo termina o falta la persona, y Malacate no está al frente.
 */
avisar: boolean, 
/**
 * Al cerrar la ventana, seguir junto al reloj sin detener a nadie.
 */
segundo_plano: boolean, 
/**
 * Que el chat principal cuente cada hilo que abrió en cuanto acaba, y no solo al final. Gasta un mensaje por hilo.
 */
contar_cada_hilo: boolean, 
/**
 * Cuántas compilaciones o pruebas corren a la vez en toda la app, de 1 a 4. `0`: sin turnos.
 */
pesados_a_la_vez: number, };

export type ClaseRegla = "Freno" | "Permiso" | "Herramienta" | "Sitio";

export type PasoWeb = "Ver" | "Abrir" | "Pulsar" | "Escribir" | "Entrar";

export type PasoEscritorio = "Pedir" | "Ver" | "Raton" | "Teclado";

export type Pregunta = { titulo: string, texto: string, opciones: Array<Opcion>, 
/**
 * Se puede elegir más de una.
 */
varias: boolean, };

export type Opcion = { nombre: string, detalle: string, };

export type Regla = { id: number, proyecto: number, clase: ClaseRegla, texto: string, 
/**
 * Milisegundos Unix.
 */
creada: number, };

export type Relevo = { 
/**
 * Cambiar de IA sin preguntar.
 */
solo: boolean, 
/**
 * Volver a la primera de la lista cuando recupere su cuota.
 */
volver: boolean, 
/**
 * Si ninguna tiene cuota, esperar y continuar sin que la persona lo pida.
 */
esperar: boolean, };

export type Reglas = { 
/**
 * En orden de preferencia. Una IA que no está aquí nunca recibe nada.
 */
ias: Array<Ia>, modo: Modo, relevo: Relevo, 
/**
 * Quién hace cada tipo de tarea, de arriba abajo. Un proyecto de antes recibe las de fábrica.
 */
reparto: Array<ReglaDeReparto>, hilos: AbrirHilos, 
/**
 * Lo que la persona agrega a lo que se le explica de Malacate a cada IA. Hasta `MANUAL_MAXIMO` caracteres.
 */
manual: string, 
/**
 * Lo que se corre una vez en la copia de cada hilo nuevo, antes de su IA. Vacío: nada. Hasta `PREPARAR_MAXIMO`.
 */
preparar: string, 
/**
 * Un proyecto de antes lo recibe encendido.
 */
balance: Balance, };

export type Proyecto = { id: number, nombre: string, 
/**
 * Ruta real, sin enlaces simbólicos.
 */
carpeta: string, 
/**
 * Los demás repositorios del proyecto, también con su ruta real. El chat principal trabaja en `carpeta`.
 */
otros: Array<string>, reglas: Reglas, };

export type ErrorProyectos = { "tipo": "CarpetaEnUso", "dato": { proyecto: string, } } | { "tipo": "CarpetaInvalida", "dato": string } | { "tipo": "EsPrincipal" } | { "tipo": "NombreVacio" } | { "tipo": "NoExiste" } | { "tipo": "ReglaInvalida", "dato": string } | { "tipo": "Base", "dato": string };

export type PorQue = "SinCuota" | "APeticion" | "Reglas" | "Fallos";

export type Tarea = "Planear" | "Implementar" | "Reorganizar" | "Depurar" | "Revisar" | "Diseno" | "Terminal" | "Investigar" | "Documentar" | "Pruebas" | "Sencilla" | "Otra";

export type OrigenDeRegla = "Fabrica" | "Persona" | "Aprendida";

export type Preferencia = { ia: Ia, 
/**
 * Una familia, como `opus`: se busca en lo que informa la CLI. Si no está, va el modelo de fábrica.
 */
modelo: string | null, esfuerzo: string | null, };

export type ReglaDeReparto = { 
/**
 * Única en el proyecto.
 */
id: number, texto: string, encendida: boolean, 
/**
 * Para qué tareas vale. Vacía: es un consejo que se le da a la IA principal, no elige a nadie.
 */
tareas: Array<Tarea>, 
/**
 * En orden. Solo cuentan las IAs del proyecto.
 */
usa: Array<Preferencia>, 
/**
 * Quien construyó no revisa.
 */
otra_empresa: boolean, origen: OrigenDeRegla, };

export type Eleccion = { "tipo": "Trabaja", "dato": { ia: Ia, 
/**
 * Id exacto de la CLI. `None`: el de fábrica, o la regla pide uno que ya no existe.
 */
modelo: string | null, esfuerzo: string | null, 
/**
 * El texto de la regla que decidió. `None`: la eligió la persona, el orden del proyecto o la cuota.
 */
regla: string | null, 
/**
 * A quién releva y por qué. `None` si sigue la misma o es la primera.
 */
releva: [Ia, PorQue] | null, } } | { "tipo": "Espera", "dato": { ia: Ia, hasta: number, } } | { "tipo": "Pregunta" } | { "tipo": "SinCuota", "dato": { reinicio: number | null, } } | { "tipo": "SinModo" } | { "tipo": "SinPermitidas" };

export type NivelDeTrabajo = "Ligero" | "Medio" | "Alto" | "Critico";

export type Balance = { 
/**
 * Apagado, elige como antes: las reglas de fábrica y el orden del proyecto.
 */
encendido: boolean, 
/**
 * Familias que solo trabajan si la persona las pide, como `fable`.
 */
aparte: Array<string>, };

export type Sustento = "Medido" | "Estimado" | "Heredado";

export type OpcionDeBalance = { ia: Ia, modelo: string, nombre: string, esfuerzo: string | null, 
/**
 * En puntos de Agent Arena, con lo aprendido ya sumado.
 */
nota: number, 
/**
 * Lo que sumó o quitó el uso propio.
 */
aprendido: number, 
/**
 * Más o menos cuánto puede fallar la nota.
 */
duda: number, sustento: Sustento, 
/**
 * Llega a lo que pide el nivel, contando la duda.
 */
alcanza: boolean, 
/**
 * Dólares de API por un trabajo típico: sirve para comparar, no es lo que se paga. `None`: no se sabe.
 */
gasto: number | null, 
/**
 * Trabajos propios que cuentan, y cuántos salieron bien.
 */
casos: number, bien: number, 
/**
 * Por qué está en ese lugar, para la persona.
 */
por_que: string, };

export type BalancePorNivel = { nivel: NivelDeTrabajo, opciones: Array<OpcionDeBalance>, };

export type PruebaPublicada = { id: string, nombre: string, mide: string, fuente: string, autor: string, fecha: string, };

export type EstadoDelBalanceador = { 
/**
 * Cuándo se armó el catálogo que se usa.
 */
fecha: string, pruebas: Array<PruebaPublicada>, modelos: number, };

export type CombinacionProbada = { ia: Ia, modelo: string, nombre: string, esfuerzo: string | null, bien: number, de: number, 
/**
 * Por qué no siguió: sin cuota, sin sesión o un error. Eso no cuenta como mala respuesta.
 */
fallo: string | null, };

export type PlanDeAfinar = { 
/**
 * A lo más, y nunca más que el tope. Cero: no hay dos combinaciones que comparar.
 */
mensajes: number, combinaciones: Array<CombinacionProbada>, 
/**
 * Qué mide y qué no.
 */
aviso: string, };

export type Afinado = { 
/**
 * Los que se mandaron.
 */
mensajes: number, 
/**
 * De la mejor a la peor. Las que se fueron en la primera vuelta contestaron menos.
 */
combinaciones: Array<CombinacionProbada>, detenida: boolean, };

export type ErrorBalanceador = { "tipo": "CatalogoInvalido", "dato": string } | { "tipo": "NoSePudoBajar", "dato": string } | { "tipo": "Ocupado" } | { "tipo": "Fallo", "dato": string };

export type Motivo = { "tipo": "AppCerrada" } | { "tipo": "Detenido" } | { "tipo": "SinCuota", "dato": { 
/**
 * Segundos Unix, si la IA lo informó.
 */
reinicio: number | null, } } | { "tipo": "SinSesion" } | { "tipo": "Error", "dato": string };

export type Estado = { "tipo": "Listo" } | { "tipo": "Trabajando" } | { "tipo": "EsperaPermiso" } | { "tipo": "EsperaCuota", "dato": { ia: Ia, 
/**
 * Segundos Unix.
 */
hasta: number, 
/**
 * Desde cuándo espera, en milisegundos Unix.
 */
desde: number, } } | { "tipo": "EsperaLugar" } | { "tipo": "Interrumpido", "dato": Motivo };

export type Situacion = "Abierto" | "Terminado" | "Archivado" | "Traido" | "EnPapelera" | "Vaciado";

export type Hilo = { id: number, proyecto: number, 
/**
 * La copia de trabajo (worktree) en que trabaja. `None`: el chat principal, en la carpeta del proyecto. En la
 * papelera, dice a dónde volvería.
 */
copia: string | null, 
/**
 * El hilo cuya IA lo pidió: es su ayudante. En Plan trabaja en la carpeta de él, y `copia` es la suya.
 */
padre: number | null, 
/**
 * El que puso la persona al abrirlo. `None`: el principal o una copia retomada.
 */
titulo: string | null, 
/**
 * La que hizo su último turno.
 */
ia: Ia | null, situacion: Situacion, estado: Estado, 
/**
 * Una IA terminó un turno y la persona no ha abierto el hilo desde entonces.
 */
sin_ver: boolean, 
/**
 * Su último movimiento, en milisegundos Unix. `None`: todavía no tiene ninguno.
 */
movido: number | null, 
/**
 * La última que trabajó antes de `ia`, si cambió.
 */
antes: Ia | null, 
/**
 * El agente que lo hace, con sus instrucciones.
 */
agente: number | null, 
/**
 * El evento del principal con la propuesta de la que salió.
 */
propuesta: number | null, 
/**
 * Lo abrió el chat principal: al acabar entrega solo.
 */
dirigido: boolean, };

export type Tras = { "tipo": "Hilo", "dato": number } | { "tipo": "Encadenado", "dato": number } | { "tipo": "Parte", "dato": string };

export type Encadenado = { id: number, proyecto: number, titulo: string, objetivo: string, tras: Array<Tras>, 
/**
 * El evento del principal con el plan del que salió.
 */
propuesta: number | null, 
/**
 * Lo pidió el chat principal, no la persona.
 */
dirigido: boolean, 
/**
 * `None`: empieza solo.
 */
parado: Parado | null, };

export type Parado = { "tipo": "SeDetuvo", "dato": number } | { "tipo": "SeFue", "dato": number } | { "tipo": "Choca", "dato": Array<string> } | { "tipo": "Detenido" } | { "tipo": "Fallo", "dato": string };

export type Nuevo = { titulo: string, 
/**
 * Uno de los del proyecto. `None`: el principal.
 */
repositorio: string | null, 
/**
 * El objetivo: es su primer mensaje.
 */
envio: Envio, 
/**
 * Uno del proyecto, encendido. Si `envio` no dice tarea o IA, valen las suyas; empieza con el modo más estricto de los dos.
 */
agente: number | null, 
/**
 * Empieza cuando acaben. Vacío: ahora. Solo lo atienden `encadenar` y `abrir_propuesta`.
 */
despues_de?: Array<Tras>, 
/**
 * Un pull request de ese repositorio: la app lo trae y pone `desde`.
 */
pull?: number, };

export type Abierto = { hilo: Hilo, 
/**
 * Archivos del proyecto que no viajaron por no estar guardados en Git.
 */
sin_guardar: number, 
/**
 * Hay archivos grandes que quedaron como referencias.
 */
con_lfs: boolean, };

export type Parte = { titulo: string, objetivo: string, tarea: Tarea, 
/**
 * Lo que piensa cambiar, dentro de la carpeta del proyecto. Una carpeta vale por todo lo suyo.
 */
archivos: Array<string>, 
/**
 * Cuánto pide, según el peso que le puso la IA que la repartió.
 */
nivel?: NivelDeTrabajo, 
/**
 * Empieza cuando acaben, desde lo que dejaron.
 */
despues_de?: Array<Tras>, };

export type Apertura = { abiertos: Array<Abierto>, 
/**
 * Los que empezarán cuando acaben otros.
 */
esperan: Array<Encadenado>, 
/**
 * El título de cada una que no se abrió, y por qué.
 */
fallas: Array<[string, ErrorHilos]>, };

export type Deshacible = { 
/**
 * El último turno que dejó cambios. `None`: no hay, o no se sabe cómo estaban los archivos.
 */
deshacer: number | null, 
/**
 * Todo lo que cambió desde antes de ese turno, también lo que cambió la persona. Es lo que regresaría.
 */
cambios: Cambios, 
/**
 * Lo último que se deshizo, si nadie ha trabajado después.
 */
rehacer: number | null, };

export type Encontrado = { hilo: number, proyecto: number, turno: number, 
/**
 * `None`: lo escribió la persona.
 */
quien: Ia | null, 
/**
 * Milisegundos Unix.
 */
cuando: number, 
/**
 * Lo que lo rodea, para reconocerlo.
 */
antes: string, hallado: string, despues: string, };

export type Entrega = { hilo: number, titulo: string, 
/**
 * La última que trabajó en él.
 */
ia: Ia, 
/**
 * Su última respuesta. Vacío: no dejó ninguna.
 */
resumen: string, 
/**
 * Los primeros que cambiaron desde que se abrió.
 */
archivos: Array<string>, 
/**
 * Cuántos cambiaron. `None`: no se pudo saber.
 */
total: number | null, rama: string | null, };

export type Envio = { texto: string, 
/**
 * La que eligió la persona. `None`: la que toque según el reparto.
 */
ia: Ia | null, 
/**
 * Solo vale para `ia`; si trabaja otra, va con el suyo. `None`: lo que la CLI use por defecto.
 */
modelo: string | null, esfuerzo: string | null, modo: Modo, 
/**
 * Con ella deciden las reglas de reparto. `None`: sigue la que venía o la primera del proyecto.
 */
tarea?: Tarea, 
/**
 * Cuánto pide el trabajo. `None`: lo que suele pedir su tipo.
 */
nivel?: NivelDeTrabajo, 
/**
 * Las de `guardar_imagen`, en orden.
 */
imagenes?: Array<number>, 
/**
 * La forma que debe tener la respuesta. La IA que no sepa contesta con texto.
 */
formato?: Formato, 
/**
 * Que lo haga el revisor que trae la CLI, aparte de la conversación de esa IA. Si no trae ese, recibe `texto`.
 */
revisor?: Revisor, };

export type EnCola = { id: number, envio: Envio, autor: Autor, };

export type Autor = "Persona" | "Principal" | "Malacate" | "GitHub";

export type AbrirHilos = "Solo" | "ConPermiso";

export type QueOcupa = "Mensajes" | "Acciones" | "Paquetes" | "Propio";

export type GitDelHilo = { 
/**
 * `None`: no está en ninguna rama.
 */
rama: string | null, 
/**
 * Archivos sin guardar en Git.
 */
cambios: number, };

export type Entorno = { 
/**
 * De cuál de los repositorios del proyecto es. `None`: del principal, o ya no se reconoce.
 */
repositorio: string | null, carpeta: string, 
/**
 * `None`: no es un repositorio o no se pudo leer.
 */
git: GitDelHilo | null, 
/**
 * La orden que instala las librerías que a su copia le faltan.
 */
instalar: string | null, };

export type Resultado = { hilo: number, ia: Ia, 
/**
 * Dentro de la carpeta del hilo.
 */
ruta: string, 
/**
 * Milisegundos Unix.
 */
cuando: number, };

export type ParteUsada = { que: QueOcupa, tokens: number, };

export type Desglose = { ia: Ia, 
/**
 * Lo informó la IA.
 */
usados: number, ventana: number | null, 
/**
 * Estimadas. Vacío: no hay con qué, y solo se conoce el total.
 */
partes: Array<ParteUsada>, };

export type Contenido = { "tipo": "Mensaje", "dato": string } | { "tipo": "Encargo", "dato": string } | { "tipo": "Retoma", "dato": string } | { "tipo": "DeGitHub", "dato": string } | { "tipo": "SinRetomar" } | { "tipo": "Imagenes", "dato": Array<number> } | { "tipo": "Bifurcado", "dato": { de: number, } } | { "tipo": "Traida", "dato": { ia: Ia, carpeta: string, recortados: number, } } | { "tipo": "Dictamen", "dato": Dictamen } | { "tipo": "ImagenesSinVer" } | { "tipo": "Inicio", "dato": { ia: Ia, modelo: string | null, esfuerzo: string | null, modo: Modo, 
/**
 * El de `contexto` que recibió antes del mensaje.
 */
paquete: number | null, 
/**
 * El texto de la regla de reparto que la eligió.
 */
regla?: string, 
/**
 * El tipo de trabajo con que se repartió.
 */
tarea?: Tarea, 
/**
 * Y cuánto pedía.
 */
nivel?: NivelDeTrabajo, } } | { "tipo": "Relevo", "dato": { de: Ia, a: Ia, por_que: PorQue, } } | { "tipo": "Espero", "dato": { 
/**
 * Milisegundos Unix.
 */
desde: number, } } | { "tipo": "Texto", "dato": string } | { "tipo": "AccionInicia", "dato": { id: string, que: string, } } | { "tipo": "AccionTermina", "dato": { id: string, bien: boolean, salida: string, } } | { "tipo": "Permiso", "dato": Solicitud } | { "tipo": "Contestado", "dato": { solicitud: number, respuestas: Array<Array<string>>, } } | { "tipo": "PermisoResuelto", "dato": { solicitud: number, respuesta: Respuesta, } } | { "tipo": "Consumo", "dato": Consumo } | { "tipo": "Uso", "dato": UsoAnotado } | { "tipo": "Contexto", "dato": { usados: number, ventana: number | null, } } | { "tipo": "Interrumpido", "dato": Motivo } | { "tipo": "Creados", "dato": Array<string> } | { "tipo": "EspacioLiberado", "dato": { ia: Ia, } } | { "tipo": "Entrega", "dato": Entrega } | { "tipo": "Propuesta", "dato": Array<Parte> } | { "tipo": "PropuestaAbierta", "dato": { propuesta: number, } } | { "tipo": "Deshecho", "dato": { archivos: number, } } | { "tipo": "Rehecho" } | { "tipo": "Prepara", "dato": string } | { "tipo": "Agregado", "dato": string } | { "tipo": "Captura", "dato": Captura } | { "tipo": "Recorrido", "dato": Recorrido } | { "tipo": "EsperaTurno", "dato": { comando: string, delante: Array<number>, } } | { "tipo": "TuvoTurno", "dato": { segundos: number, sin_lugar: boolean, } } | { "tipo": "Preparada", "dato": { falla: string | null, } } | { "tipo": "Ayudante", "dato": { hilo: number, titulo: string, tarea: Tarea, por_que: string, } } | { "tipo": "Fin" };

export type Evento = { 
/**
 * Crece siempre; ordena la conversación.
 */
numero: number, turno: number, 
/**
 * Milisegundos Unix.
 */
cuando: number, contenido: Contenido, };

export type ErrorHilos = { "tipo": "NoExiste" } | { "tipo": "TextoVacio" } | { "tipo": "MuyLargo" } | { "tipo": "ModeloInvalido" } | { "tipo": "SinTurno" } | { "tipo": "NadaQueContinuar" } | { "tipo": "YaEnviado" } | { "tipo": "ModoNoDisponible" } | { "tipo": "IaNoPermitida" } | { "tipo": "Ocupado" } | { "tipo": "NadaQueLiberar" } | { "tipo": "CopiaInvalida", "dato": string } | { "tipo": "Git", "dato": string } | { "tipo": "EsPrincipal" } | { "tipo": "NadaQueEntregar" } | { "tipo": "NadaQueContar" } | { "tipo": "DeOtroProyecto" } | { "tipo": "NoSeLee", "dato": string } | { "tipo": "EnPapelera" } | { "tipo": "FueraDePapelera" } | { "tipo": "EsAyudante" } | { "tipo": "SinAgente" } | { "tipo": "YaAbierta" } | { "tipo": "SinAnterior" } | { "tipo": "SinPunto" } | { "tipo": "ImagenInvalida", "dato": string } | { "tipo": "Base", "dato": string };

export type Ventana = { 
/**
 * Modelos que comparten el límite, si la CLI los separa.
 */
grupo: string | null, minutos: number | null, 
/**
 * De 0 a 100.
 */
usado: number, 
/**
 * Segundos Unix.
 */
reinicio: number | null, };

export type CuotaDeIa = { ia: Ia, 
/**
 * Las que informó la IA. Vacía: no disponible.
 */
ventanas: Array<Ventana>, 
/**
 * Milisegundos Unix de la última lectura buena.
 */
leida: number | null, 
/**
 * La IA dijo que se quedó sin cuota hasta esta hora, en segundos Unix.
 */
limite: number | null, 
/**
 * Por qué falló la última lectura.
 */
problema: string | null, };

export type ErrorCuotas = { "tipo": "Base", "dato": string };

export type Decision = { id: number, proyecto: number, texto: string, 
/**
 * La IA que la propuso. `None`: la escribió la persona.
 */
propuso: Ia | null, 
/**
 * El hilo donde se propuso.
 */
hilo: number | null, 
/**
 * Cuándo se guardó o cambió, en milisegundos Unix. `None`: antes de que se anotara.
 */
guardada: number | null, 
/**
 * Lo que la respalda, si salió de una comparación.
 */
prueba: Prueba | null, };

export type Recuerdo = { id: number, proyecto: number, 
/**
 * Lo escribió una IA: es dato.
 */
texto: string, propuso: Ia, hilo: number, 
/**
 * Milisegundos Unix.
 */
creado: number, };

export type Prueba = { visto: string, comparacion: number, };

export type Paquete = { id: number, 
/**
 * Exactamente lo que se envía.
 */
texto: string, objetivo: string | null, decisiones: number, 
/**
 * Archivos cambiados. `None`: sin repositorio o no se pudo leer.
 */
archivos: number | null, 
/**
 * Los que puede usar, fijados o no.
 */
adjuntos: number, turnos: number, 
/**
 * Turnos que no cupieron.
 */
omitidos: number, };

export type Origen = { "tipo": "Archivo" } | { "tipo": "Carpeta", "dato": { ruta: string, } } | { "tipo": "Enlace", "dato": { url: string, } };

export type Adjunto = { id: number, proyecto: number, nombre: string, origen: Origen, 
/**
 * Viaja completo en cada hilo nuevo. Si no, la IA sabe que existe y lo abre si le hace falta.
 */
fijado: boolean, 
/**
 * Las IAs que no lo reciben ni ven su nombre.
 */
apagadas: Array<Ia>, 
/**
 * Estimado, si se enviara completo. `None`: no es texto y no se puede saber.
 */
tokens: number | null, 
/**
 * Milisegundos Unix.
 */
creado: number, 
/**
 * Ya no está donde se dejó.
 */
falta: boolean, };

export type Dictamen = { bien: boolean, hallazgos: Array<string>, };

export type Revisor = "Codigo" | "Seguridad";

export type Formato = "Revision" | "Recorrido";

export type Recorrido = { resumen: string, pasos: Array<Escala>, 
/**
 * Cómo puede comprobarlo la persona.
 */
probar: Array<string>, 
/**
 * Lo que podría fallar o quedó pendiente.
 */
cuidado: Array<string>, };

export type Escala = { titulo: string, porque: string, archivos: Array<Donde>, 
/**
 * El nombre de una `Captura` del hilo.
 */
captura: string | null, };

export type Donde = { ruta: string, desde: number | null, hasta: number | null, };

export type Asomo = { mensajes: number, primero: string, ultimo: string, };

export type Captura = { 
/**
 * Igual en el antes y en el después.
 */
nombre: string, antes: boolean, imagen: number, };

export type Cual = { ia: Ia, id: string, };

export type DeFuera = { ia: Ia, id: string, titulo: string, 
/**
 * Donde empezó.
 */
carpeta: string, 
/**
 * Milisegundos Unix.
 */
movida: number, de: Duenio, 
/**
 * Ya está en este proyecto.
 */
traida: boolean, };

export type Duenio = { "tipo": "Este" } | { "tipo": "Nadie" } | { "tipo": "Varios", "dato": Array<string> };

export type Fuera = { 
/**
 * De la más nueva a la más vieja.
 */
conversaciones: Array<DeFuera>, 
/**
 * Las de otros proyectos.
 */
ajenas: number, 
/**
 * Por qué no se pudieron leer las de esa IA. Sin motivo: su aplicación no las deja leer.
 */
sin_leer: Array<[Ia, string | null]>, };

export type Traidas = { hilos: Array<Hilo>, fallas: Array<[Cual, ErrorHilos]>, };

export type Recorrida = { recorrido: Recorrido, 
/**
 * Trabajó después de contarlo: puede faltar algo.
 */
viejo: boolean, };

export type Candidato = { nombre: string, carpeta: boolean, tokens: number | null, 
/**
 * Líneas que parecen tener una contraseña o una llave.
 */
secretos: Array<number>, 
/**
 * Por qué no se puede agregar.
 */
problema: string | null, };

export type ErrorContexto = { "tipo": "TextoVacio" } | { "tipo": "SinPrueba" } | { "tipo": "MuyLargo" } | { "tipo": "NoCabe" } | { "tipo": "Secretos", "dato": Array<number> } | { "tipo": "NoSePuede", "dato": string } | { "tipo": "YaEsta" } | { "tipo": "NoExiste" } | { "tipo": "Base", "dato": string };

export type EstadoCopia = { "tipo": "Sana", "dato": { 
/**
 * Archivos sin guardar en Git.
 */
cambios: number, 
/**
 * Commits que la carpeta del proyecto no tiene. `None`: no se pudo comparar.
 */
adelante: number | null, } } | { "tipo": "Borrada" } | { "tipo": "Ajena" } | { "tipo": "Ilegible", "dato": string };

export type Juntada = { 
/**
 * La rama de la carpeta del proyecto, donde quedó.
 */
rama: string, 
/**
 * Cuántos archivos llegaron. Cero: ya los tenía, o chocan.
 */
archivos: number, 
/**
 * Los que cambiaron en los dos lados. Si hay alguno, no se juntó nada.
 */
choca: Array<string>, };

export type Copia = { carpeta: string, 
/**
 * `None`: no está en ninguna rama.
 */
rama: string | null, estado: EstadoCopia, 
/**
 * Milisegundos Unix de lo último que Git anotó en ella.
 */
movida: number | null, };

export type ErrorGit = string;

export type ClaseCambio = "Nuevo" | "Cambiado" | "Movido" | "Borrado";

export type Cambio = { ruta: string, 
/**
 * Cómo se llamaba, si se movió.
 */
antes: string | null, clase: ClaseCambio, 
/**
 * Líneas agregadas y quitadas. `None`: no es texto o es demasiado grande para contarlas.
 */
mas: number | null, menos: number | null, };

export type Cambios = { 
/**
 * Los primeros, por nombre.
 */
archivos: Array<Cambio>, total: number, };

export type ClaseLinea = "Igual" | "Mas" | "Menos";

export type Linea = { clase: ClaseLinea, 
/**
 * Su número antes y ahora.
 */
antes: number | null, ahora: number | null, texto: string, };

export type Detalle = { "tipo": "Texto", "dato": Array<Array<Linea>> } | { "tipo": "Binario" } | { "tipo": "MuyGrande", "dato": { bytes: number, } } | { "tipo": "Enlace", "dato": string };

export type Publicado = { 
/**
 * Como `main`, u `origin/main` si se conoce lo que hay en el servidor.
 */
rama: string, commit: string, 
/**
 * Milisegundos Unix de sus últimos commits, del más nuevo al más viejo.
 */
fechas: Array<number>, 
/**
 * Es lo último que se supo del servidor; `false`, la rama de este equipo.
 */
remoto: boolean, };

export type Union = { 
/**
 * Commits que lo publicado no tiene.
 */
adelante: number, 
/**
 * Tuvo commits propios y todos están ya en lo publicado.
 */
unida: boolean, 
/**
 * Los archivos que chocan. `None`: no se pudo saber.
 */
choca: Array<string> | null, };

export type Periodo = "SinGuardar" | "UltimoTurno" | "TodoElHilo";

export type Sobre = { "tipo": "Linea", "dato": { ruta: string, clase: ClaseLinea, numero: number, codigo: string, } } | { "tipo": "Elemento", "dato": { pagina: string, selector: string, nombre: string, html: string, 
/**
 * Cómo se veía, de `guardar_imagen`. Se manda con las notas.
 */
imagen: number | null, } };

export type Nota = { id: number, hilo: number, sobre: Sobre, texto: string, 
/**
 * Milisegundos Unix.
 */
creada: number, };

export type TramoDeIa = { ia: Ia, 
/**
 * Milisegundos Unix.
 */
desde: number, };

export type EnMapa = { carpeta: string, rama: string | null, 
/**
 * `None`: ningún hilo la atiende.
 */
hilo: number | null, copia: EstadoCopia, 
/**
 * Primer y último movimiento, en milisegundos Unix.
 */
desde: number, hasta: number, 
/**
 * Quién trabajó y desde cuándo. Uno por cada cambio de IA.
 */
tramos: Array<TramoDeIa>, 
/**
 * `None`: no se pudo comparar.
 */
union: Union | null, };

export type Mapa = { repositorio: string, 
/**
 * `None`: sin repositorio o sin nada guardado en Git.
 */
publicado: Publicado | null, 
/**
 * Una por cada copia que no esté en la papelera, del más viejo al más nuevo.
 */
trabajos: Array<EnMapa>, };

export type Filtro = { 
/**
 * `None`: todos.
 */
proyecto: number | null, hilo: number | null, 
/**
 * Milisegundos Unix: desde este, incluido, hasta antes del otro. `None`: sin límite.
 */
desde: number | null, hasta: number | null, };

export type Por = "Ia" | "Modelo" | "Esfuerzo" | "Tarea" | "Proyecto" | "Hilo" | "Dia" | "Hora";

export type Suma = { turnos: number, 
/**
 * De esos, cuántos son de antes de Malacate: no se sabe cuánto tardaron.
 */
anteriores: number, 
/**
 * De esos, en cuántos la IA no informó sus tokens: no son cero.
 */
sin_tokens: number, 
/**
 * Los cuatro tipos: `None` si ningún turno informó ese.
 */
entrada_nueva: number | null, cache_leida: number | null, cache_escrita: number | null, 
/**
 * Incluye el razonamiento.
 */
salida: number | null, 
/**
 * Milisegundos con la IA trabajando, sumando cada una aparte.
 */
trabajo: number, espera_permiso: number, espera_cuota: number, 
/**
 * Lo mismo que `trabajo` más las esperas de permiso, contando una sola vez lo simultáneo.
 */
reloj: number, 
/**
 * Lo que habría costado por API, en millonésimas de dólar. No es lo que se pagó.
 */
equivalente: number, 
/**
 * Lo que ahorró la caché, en millonésimas. Negativo: costó más escribirla.
 */
ahorro_cache: number, 
/**
 * Turnos con tokens que quedaron fuera del equivalente, en todo o en parte, por no tener precio.
 */
sin_precio: number, 
/**
 * Alguna cifra usa un supuesto: el tramo bajo del precio o una lista de referencia.
 */
estimado: boolean, };

export type Anterior = { ia: Ia, sesiones: number, turnos: number, 
/**
 * Milisegundos Unix del primero y del último.
 */
desde: number, hasta: number, tokens: number, };

export type Hallazgo = { 
/**
 * Una por IA que dejó algo.
 */
anteriores: Array<Anterior>, 
/**
 * Archivos o líneas que no se entendieron: la cuenta puede quedar corta.
 */
saltados: number, 
/**
 * Turnos anteriores que ya están sumados.
 */
sumados: number, };

export type Fila = { 
/**
 * La etiqueta o el número de lo que agrupa. `None`: no se sabe.
 */
clave: string | null, suma: Suma, };

export type Informe = { total: Suma, filas: Array<Fila>, 
/**
 * De cuándo es el precio más viejo que se usó, `2026-12-23`. `None`: ningún turno tuvo precio.
 */
precios: string | null, };

export type SumaDeUso = { veces: number, fallas: number, turnos: number, 
/**
 * De esos, en cuántos la IA no dijo los tokens de cada respuesta: no son cero.
 */
sin_tokens: number, 
/**
 * De esos, en cuántos no dijo todo lo que escribió: la salida queda corta.
 */
sin_salida: number, 
/**
 * Los de las respuestas en que intervino. `None` si ningún turno informó ese tipo.
 */
entrada_nueva: number | null, cache_leida: number | null, cache_escrita: number | null, salida: number | null, 
/**
 * Como en `Suma`.
 */
equivalente: number, sin_precio: number, estimado: boolean, };

export type ParteDeUso = { proyecto: number, hilo: number, ia: Ia, 
/**
 * `None`: la conversación principal del hilo.
 */
subagente: string | null, suma: SumaDeUso, };

export type FilaDeUso = { clase: ClaseDeUso, nombre: string, plugin: string | null, suma: SumaDeUso, 
/**
 * Quién y en qué proyecto. Suman la fila.
 */
partes: Array<ParteDeUso>, 
/**
 * De un conector, de la más usada a la menos.
 */
herramientas: Array<[string, number]>, };

export type InformeDeUsos = { turnos: number, 
/**
 * De esos, en cuántos no se anotó qué se usó: son de antes de que se midiera, o la app se cerró a la mitad.
 */
sin_anotar: number, 
/**
 * Dentro de cada clase, de más tokens a menos; las que no los informan, al final.
 */
filas: Array<FilaDeUso>, 
/**
 * Como en `Informe`.
 */
precios: string | null, };

export type ErrorConsumo = string;

export type QueAprendio = { "tipo": "Documenta", "dato": { ia: Ia, } } | { "tipo": "Prefiere", "dato": Preferencia } | { "tipo": "Programa", "dato": { ia: Ia, cansada: Ia, } };

export type SituacionDeAjuste = "Pregunta" | "Activo" | "Apagado";

export type Ajuste = { id: number, que: QueAprendio, situacion: SituacionDeAjuste, 
/**
 * Cuántas veces se vio lo que lo justifica.
 */
casos: number, 
/**
 * Milisegundos Unix del último cambio de situación.
 */
desde: number, };

export type Conteo = { ia: Ia, modelo: string | null, casos: number, };

export type Figura = "estrella" | "cuadrado" | "circulo" | "gota" | "hoja" | "rombo" | "hexagono" | "triangulo";

export type Ficha = { 
/**
 * Único en el proyecto, sin distinguir mayúsculas: por él lo piden las IAs.
 */
nombre: string, figura: Figura, 
/**
 * Lo escribe la persona. Va al empezar cada conversación suya, sea con la IA que sea.
 */
instrucciones: string, 
/**
 * Con ella decide el reparto quién lo hace.
 */
tarea: Tarea, 
/**
 * Con lo más que empieza, y nunca más que quien lo pide. En su hilo, la persona puede darle otro.
 */
modo: Modo, 
/**
 * Siempre esta, mientras el proyecto la permita. `None`: la que toque.
 */
ia: Ia | null, };

export type Agente = { id: number, proyecto: number, ficha: Ficha, 
/**
 * Apagado, ninguna IA lo ve ni lo puede pedir.
 */
encendido: boolean, };

export type ErrorAgentes = { "tipo": "NoExiste" } | { "tipo": "NombreVacio" } | { "tipo": "TextoVacio" } | { "tipo": "MuyLargo" } | { "tipo": "YaEsta" } | { "tipo": "ConSecreto" } | { "tipo": "Base", "dato": string };

export type ClaseDeArchivo = "Instrucciones" | "Permisos" | "Agente" | "Skill" | "Conectores";

export type Manda = "Archivos" | "Encendido";

export type Carga = "Sola" | "SiToca" | "No";

export type Lector = { ia: Ia, carga: Carga, 
/**
 * Turnos en los que lo cargó sola al empezar. `None`: esta IA no lo informa.
 */
solas: number | null, 
/**
 * Veces que lo abrió mientras trabajaba.
 */
abiertas: number, 
/**
 * Conversaciones en las que Malacate le dio lo que la persona aprobó de este archivo.
 */
entregadas: number, 
/**
 * Milisegundos Unix de la última de cualquiera de las tres.
 */
ultima: number | null, };

export type EstadoDeArchivo = "Nuevo" | "Interpretado" | "Cambio" | "SinIa" | "MuyGrande";

export type ArchivoDeIa = { repositorio: string, 
/**
 * Relativa a su repositorio y con `/`.
 */
ruta: string, clase: ClaseDeArchivo, bytes: number, estado: EstadoDeArchivo, 
/**
 * Una por IA del proyecto. Vacío si no son instrucciones.
 */
lectores: Array<Lector>, };

export type QueDice = { "tipo": "Instruccion", "dato": { texto: string, } } | { "tipo": "Bloqueo", "dato": { texto: string, 
/**
 * Las palabras con las que Malacate lo detiene. `None`: es solo texto, y la IA puede no hacerle caso.
 */
freno: string | null, } } | { "tipo": "Permiso", "dato": { comando: string, } } | { "tipo": "Agente", "dato": Ficha };

export type Propuesta = { id: number, proyecto: number, repositorio: string, 
/**
 * La ruta del archivo, como en `ArchivoDeIa`.
 */
archivo: string, que: QueDice, 
/**
 * Lo que dice el archivo, tal cual. Vacía: no hizo falta interpretarlo.
 */
cita: string, encendida: boolean, 
/**
 * El archivo cambió y ya no lo dice.
 */
vieja: boolean, };

export type DelProyecto = { manda: Manda, archivos: Array<ArchivoDeIa>, propuestas: Array<Propuesta>, 
/**
 * Los que se mandarían a interpretar ahora, y cuántos tokens suman, más o menos.
 */
por_interpretar: Array<string>, tokens: number, 
/**
 * La persona dijo que no. Vuelve a preguntarse solo si ella lo pide.
 */
dijo_no: boolean, 
/**
 * La que los interpreta en este momento.
 */
en_marcha: Ia | null, };

export type ErrorInstrucciones = { "tipo": "NoExiste" } | { "tipo": "IaNoPermitida" } | { "tipo": "SinCuota", "dato": number | null } | { "tipo": "SinSesion" } | { "tipo": "EnMarcha" } | { "tipo": "NadaQueInterpretar" } | { "tipo": "Detenida" } | { "tipo": "NoSeEntendio" } | { "tipo": "NoRecordable" } | { "tipo": "YaProcede" } | { "tipo": "YaEsta" } | { "tipo": "MuyLargo" } | { "tipo": "Fallo", "dato": string } | { "tipo": "Base", "dato": string };

export type FichaConector = { 
/**
 * Único en la app, sin distinguir mayúsculas ni signos.
 */
nombre: string, para_que: string, 
/**
 * Un nombre que se busca en el `PATH`, una ruta completa, o la dirección de un conector de internet. Con una
 * dirección no hay argumentos, y la única variable es su clave (`Authorization: Bearer`).
 */
programa: string, argumentos: Array<string>, 
/**
 * Nombres de variables de entorno. Su valor se lee al abrirlo y no se guarda.
 */
variables: Array<string>, };

export type EstadoConector = { "tipo": "Apagado" } | { "tipo": "FaltanVariables", "dato": Array<string> } | { "tipo": "NoAbrio", "dato": string } | { "tipo": "Listo" };

export type Herramienta = { nombre: string, detalle: string, };

export type Conector = { id: number, ficha: FichaConector, estado: EstadoConector, herramientas: Array<Herramienta>, 
/**
 * Quiénes lo usan en el proyecto que se consulta.
 */
ias: Array<Ia>, };

export type Skill = { id: number, nombre: string, detalle: string, 
/**
 * Trae programas que una IA podría querer correr. Correrlos pide permiso.
 */
programas: boolean, ias: Array<Ia>, };

export type Capacidad = { "tipo": "Conector", "dato": number } | { "tipo": "Skill", "dato": number };

export type ClaseDeHallazgo = "Complemento" | "Conector" | "Skill" | "Agente" | "Instrucciones";

export type Llega = "Sola" | "Dada" | "PorConfigurar" | "NoLlega" | "Apagada";

export type ConectorDeCuenta = { ia: Ia, id: string, nombre: string, listo: boolean, 
/**
 * Lo eligió para ese proyecto. Nace en no.
 */
usa: boolean, };

export type EnTuEquipo = { ia: Ia, clase: ClaseDeHallazgo, 
/**
 * Como la llama su IA: la de un plugin va como `plugin:nombre`.
 */
nombre: string, detalle: string, 
/**
 * El plugin que la trae, como `metodo@dev-stack`. `None`: está suelta.
 */
plugin: string | null, llega: Llega, 
/**
 * Para configurarlo aquí sin escribirlo otra vez. `None` si no se entendió o llevaba una clave.
 */
ficha: FichaConector | null, 
/**
 * Su CLI la bajó de la cuenta de la persona, o es de un plugin que bajó de ahí.
 */
cuenta: boolean, };

export type SinCuenta = "SinInstalar" | "SinSesion" | "NoContesto";

export type ErrorCapacidades = { "tipo": "NoExiste" } | { "tipo": "NombreVacio" } | { "tipo": "NombreInvalido" } | { "tipo": "MuyLargo" } | { "tipo": "YaEsta" } | { "tipo": "ConSecreto" } | { "tipo": "ProgramaInvalido" } | { "tipo": "DireccionInvalida" } | { "tipo": "VariableInvalida", "dato": string } | { "tipo": "Cambio" } | { "tipo": "NoEsSkill" } | { "tipo": "ConEnlaces", "dato": string } | { "tipo": "Base", "dato": string };

export type PasoDePipeline = { "tipo": "Ia", "dato": { titulo: string, instrucciones: string, 
/**
 * Con ella decide el reparto. `Revisar` da un veredicto: si pide corregir, vuelve al que construyó.
 */
tarea: Tarea, solo_lectura: boolean, 
/**
 * Siempre esta. `None`: la que toque.
 */
ia: Ia | null, } } | { "tipo": "Aprobar" } | { "tipo": "Comprobar", "dato": { orden: string, } } | { "tipo": "Publicar" };

export type Receta = { 
/**
 * Único en el proyecto, sin distinguir mayúsculas.
 */
nombre: string, detalle: string, pasos: Array<PasoDePipeline>, };

export type Pipeline = { id: number, proyecto: number, receta: Receta, 
/**
 * Lo más que hacen las IAs antes de la primera parada: cuántos mensajes, con las vueltas de una revisión.
 */
sin_parar: number, };

export type EncargoDePipeline = { titulo: string, objetivo: string, 
/**
 * Uno de los del proyecto. `None`: el principal.
 */
repositorio: string | null, 
/**
 * El de los pasos que pueden cambiar archivos. Los demás van en `Plan`.
 */
modo: Modo, };

export type Corrida = { id: number, proyecto: number, 
/**
 * Cómo se llamaba el pipeline.
 */
pipeline: string, titulo: string, objetivo: string, pasos: Array<PasoDePipeline>, 
/**
 * El paso en que va, desde 0. Igual a cuántos hay: acabó.
 */
va: number, estado: EstadoCorrida, 
/**
 * `None`: no se llegó a abrir.
 */
hilo: number | null, 
/**
 * En orden. Un paso puede salir varias veces.
 */
hechos: Array<PasoHecho>, 
/**
 * Archivos del proyecto que no viajaron por no estar guardados en Git.
 */
sin_guardar: number, 
/**
 * Milisegundos Unix.
 */
creada: number, movida: number, };

export type PasoHecho = { paso: number, ia: Ia | null, como: ComoAcabo, };

export type ComoAcabo = "Bien" | "Corregir" | "Saltado";

export type EstadoCorrida = { "tipo": "EnMarcha" } | { "tipo": "Espera", "dato": Parada } | { "tipo": "Detenida", "dato": CausaDeCorrida } | { "tipo": "Terminada" } | { "tipo": "Dejada" };

export type Parada = { que: FaltaEnCorrida, 
/**
 * Lo que la persona está viendo. Aprobar otra cosa se rechaza.
 */
huella: string, 
/**
 * Lo último que dijo la IA.
 */
resumen: string, 
/**
 * `None`: no se pudieron comparar.
 */
cambios: Cambios | null, };

export type FaltaEnCorrida = "VistoBueno" | "Publicar" | "MuchasVueltas" | "SinVeredicto";

export type CausaDeCorrida = { "tipo": "Hilo" } | { "tipo": "Comando", "dato": { salida: string, } } | { "tipo": "Tarde" } | { "tipo": "Cortado" } | { "tipo": "SinEnviar", "dato": ErrorHilos };

export type ErrorPipelines = { "tipo": "NoExiste" } | { "tipo": "Apagado" } | { "tipo": "NombreVacio" } | { "tipo": "TextoVacio" } | { "tipo": "MuyLargo" } | { "tipo": "YaEsta" } | { "tipo": "ConSecreto" } | { "tipo": "Pasos" } | { "tipo": "Orden" } | { "tipo": "Cambio" } | { "tipo": "NoToca" } | { "tipo": "Hilo", "dato": ErrorHilos } | { "tipo": "Base", "dato": string };

export type Preferida = { ia: Ia, 
/**
 * Cuántas veces se quedó la persona con su trabajo, de `de` comparaciones.
 */
elegida: number, de: number, };

export type Aprendido = { pausa: boolean, 
/**
 * Los que preguntan, luego los activos y los apagados; en cada grupo, el más nuevo primero.
 */
ajustes: Array<Ajuste>, 
/**
 * Cuánto falta para poder comparar quién programa mejor. Solo el modelo más nuevo de cada IA.
 */
por_saber: Array<Conteo>, 
/**
 * Los que hacen falta por IA.
 */
hacen_falta: number, 
/**
 * Qué eligió la persona a ciegas. Es un gusto, no una prueba: no cambia nada solo.
 */
a_ciegas: Array<Preferida>, };

export type AComparar = { titulo: string, objetivo: string, 
/**
 * Uno de los del proyecto. `None`: el principal.
 */
repositorio: string | null, 
/**
 * Dos distintas.
 */
ias: [Preferencia, Preferencia], modo: Modo, tarea: Tarea, 
/**
 * Con una regla, las dos partes las hace la primera IA y solo una la recibe.
 */
ensaya: Ensayo | null, };

export type Letra = "A" | "B";

export type Falla = { "tipo": "SinCuota" } | { "tipo": "Detenida" } | { "tipo": "SinAbrir" } | { "tipo": "Error", "dato": string };

export type Candidata = { letra: Letra, 
/**
 * `None`: terminó. Una que no terminó se puede elegir, pero no cuenta para el aprendizaje.
 */
falla: Falla | null, 
/**
 * Lo último que dijo, con los nombres de las IAs tapados mientras no se elija.
 */
resumen: string, 
/**
 * `None`: no se pudieron comparar.
 */
cambios: Cambios | null, 
/**
 * Solo al elegir.
 */
quien: Preferencia | null, 
/**
 * Su hilo. Solo al elegir.
 */
hilo: number | null, 
/**
 * Si recibió la regla que se ensaya. Solo al elegir.
 */
con_regla: boolean | null, };

export type Ensayo = { regla: string, 
/**
 * El recuerdo del que salió, si la propuso una IA.
 */
propuesta: number | null, };

export type Quedo = { "tipo": "Una", "dato": Letra } | { "tipo": "Ninguna" } | { "tipo": "LasDos" };

export type Comparacion = { id: number, proyecto: number, titulo: string, objetivo: string, 
/**
 * Milisegundos Unix.
 */
creada: number, 
/**
 * Archivos del proyecto que ninguna recibió por no estar guardados en Git.
 */
sin_guardar: number, 
/**
 * Alguna trabaja o espera. Hasta que acaban las dos no se enseña nada de ninguna: el tiempo también delata.
 */
en_marcha: boolean, 
/**
 * Lo que piden mientras trabajan.
 */
piden: Array<Solicitud>, 
/**
 * Vacío mientras `en_marcha`. Primero la A.
 */
partes: Array<Candidata>, 
/**
 * `None`: falta elegir.
 */
eleccion: Quedo | null, ensaya: Ensayo | null, };

export type ErrorComparaciones = { "tipo": "NoExiste" } | { "tipo": "Iguales" } | { "tipo": "ReglaInvalida" } | { "tipo": "EnMarcha" } | { "tipo": "YaElegida" } | { "tipo": "Apagado" } | { "tipo": "Hilo", "dato": ErrorHilos } | { "tipo": "Base", "dato": string };

export type ErrorAprendizaje = { "tipo": "NoExiste" } | { "tipo": "YaResuelto" } | { "tipo": "Fallo", "dato": string };

export type Aviso = { "tipo": "Proyecto", "dato": Proyecto } | { "tipo": "Cuota", "dato": CuotaDeIa } | { "tipo": "Hilo", "dato": Hilo } | { "tipo": "HiloEstado", "dato": { hilo: number, estado: Estado, } } | { "tipo": "HiloEvento", "dato": { hilo: number, evento: Evento, } } | { "tipo": "HiloCola", "dato": { hilo: number, } } | { "tipo": "Encadenados", "dato": { proyecto: number, } } | { "tipo": "Comparacion", "dato": { proyecto: number, } } | { "tipo": "Corrida", "dato": { proyecto: number, } } | { "tipo": "Agenda" } | { "tipo": "Nube", "dato": { proyecto: number, } } | { "tipo": "Recuerdo", "dato": { proyecto: number, } } | { "tipo": "Aprendido", "dato": { proyecto: number, } } | { "tipo": "Afinando", "dato": { van: number, de: number, } } | { "tipo": "Permiso", "dato": Solicitud } | { "tipo": "PermisoResuelto", "dato": { id: number, respuesta: Respuesta, } };

export type Repositorio = { 
/**
 * `dueño/nombre`.
 */
nombre: string, 
/**
 * Lo puede ver cualquiera en internet.
 */
publico: boolean, 
/**
 * Donde está lo publicado, como `main`.
 */
principal: string, puede_publicar: boolean, };

export type EstadoPull = "Abierto" | "Unido" | "Cerrado";

export type MotivoPull = { "tipo": "Borrador" } | { "tipo": "Choca" } | { "tipo": "Fallo", "dato": Array<string> } | { "tipo": "NoArrancaron", "dato": Array<string> } | { "tipo": "Corren", "dato": Array<string> } | { "tipo": "PidenCambios" } | { "tipo": "FaltaRevision" } | { "tipo": "Atrasada" } | { "tipo": "Bloqueada" } | { "tipo": "SinSaber" } | { "tipo": "Omitidas", "dato": Array<string> } | { "tipo": "SinComprobaciones" };

export type VeredictoPull = { listo: boolean, motivos: Array<MotivoPull>, };

export type Pull = { numero: number, titulo: string, autor: string, rama: string, 
/**
 * El que se unirá. `unir` lo pide para no unir otra cosa.
 */
commit: string, base: string, estado: EstadoPull, 
/**
 * Viene de la copia de otra cuenta.
 */
ajeno: boolean, 
/**
 * Milisegundos Unix.
 */
movido: number, veredicto: VeredictoPull, };

export type EstadoComprobacion = "Paso" | "Fallo" | "NoArranco" | "Corre" | "Omitida";

export type Comprobacion = { nombre: string, grupo: string | null, estado: EstadoComprobacion, };

export type ClaseComentario = { "tipo": "Comentario" } | { "tipo": "Aprobo" } | { "tipo": "PidioCambios" } | { "tipo": "EnLinea", "dato": { ruta: string, linea: number | null, } };

export type Comentario = { autor: string, texto: string, 
/**
 * Milisegundos Unix.
 */
cuando: number, clase: ClaseComentario, };

export type ArchivoPull = { ruta: string, mas: number, menos: number, };

export type PullDetalle = { pull: Pull, cuerpo: string, comprobaciones: Array<Comprobacion>, comentarios: Array<Comentario>, archivos: Array<ArchivoPull>, 
/**
 * A quiénes se les pidió revisar.
 */
revisores: Array<string>, };

export type Issue = { numero: number, titulo: string, autor: string, 
/**
 * Milisegundos Unix.
 */
movido: number, };

export type IssueDetalle = { issue: Issue, cuerpo: string, comentarios: Array<Comentario>, };

export type Salida = { repositorio: Repositorio, rama: string, commit: string, titulos: Array<string>, total: number, sin_guardar: number, cambios: Cambios, 
/**
 * Archivos en los que se agregó algo con forma de contraseña.
 */
con_secretos: Array<string>, 
/**
 * El pull request abierto de esa rama.
 */
pull: number | null, };

export type NuevoPull = { titulo: string, cuerpo: string, borrador: boolean, };

export type ErrorGitHub = { "tipo": "Apagado" } | { "tipo": "SinPrograma" } | { "tipo": "SinSesion" } | { "tipo": "SinRemoto" } | { "tipo": "NoExiste" } | { "tipo": "SinPermiso" } | { "tipo": "TextoVacio" } | { "tipo": "Cambio" } | { "tipo": "RamaPrincipal" } | { "tipo": "SinGuardar" } | { "tipo": "Ajeno" } | { "tipo": "Tarde" } | { "tipo": "Git", "dato": string } | { "tipo": "Fallo", "dato": string };

export type Senalado = { pagina: string, selector: string, 
/**
 * Cómo lo reconoce una persona: «botón Pagar».
 */
nombre: string, html: string, };

export type PaginaDeIa = { direccion: string, 
/**
 * La persona tomó el control: la IA espera a que se lo devuelva.
 */
tomada: boolean, 
/**
 * Lo último que hizo la IA, para que la persona lo siga.
 */
ultimo: string | null, };

export type Vista = { 
/**
 * `None`: está cerrada.
 */
pagina: string | null, 
/**
 * Espera a que la persona pulse algo en la página.
 */
senalando: boolean, 
/**
 * Se entrega una sola vez.
 */
senalado: Senalado | null, 
/**
 * A dónde quiso ir la página y no se le dejó.
 */
detenida: string | null, };

export type ErrorNavegador = { "tipo": "Apagado" } | { "tipo": "Afuera" } | { "tipo": "Cerrada" } | { "tipo": "Tarde" } | { "tipo": "Fallo", "dato": string };

export type VentanaAbierta = { id: number, app: string, titulo: string, 
/**
 * Un navegador de internet: ahí están las sesiones de la persona.
 */
con_sesiones: boolean, };

export type EscritorioDeIa = { app: string, titulo: string, 
/**
 * La persona tiene el control: la IA espera a que se lo devuelva.
 */
tomada: boolean, ultimo: string | null, 
/**
 * Cambia con cada imagen de `recorte`.
 */
recorte: number | null, };

export type ErrorEscritorio = { "tipo": "Wayland" } | { "tipo": "NoSePuede" } | { "tipo": "YaNoEspera" } | { "tipo": "NoEsta" } | { "tipo": "Fallo", "dato": string };

export type Uso = { usado: number, total: number, };

export type Gpu = { 
/**
 * De 0 a 100.
 */
uso: number, 
/**
 * La suya, aparte de la del equipo.
 */
memoria: Uso | null, };

export type Equipo = { sistema: string, nucleos: number, 
/**
 * De 0 a 100. `None`: este sistema no lo informa.
 */
cpu: number | null, 
/**
 * `None`: no hay tarjeta de video, o no dice cuánto trabaja.
 */
gpu: Gpu | null, memoria: Uso | null, 
/**
 * El disco donde Malacate guarda sus datos.
 */
disco: Uso | null, };

export type Respaldo = { 
/**
 * Con este nombre se pide volver a él.
 */
nombre: string, cuando: number, clase: ClaseRespaldo, 
/**
 * En bytes.
 */
tamano: number, };

export type Credencial = { id: string, 
/**
 * `ejemplo.com` o `localhost:3000`. Vale solo para ese sitio exacto.
 */
sitio: string, usuario: string, nota: string, 
/**
 * Milisegundos Unix.
 */
cambiada: number, };

export type ErrorCredenciales = { "tipo": "SinCrear" } | { "tipo": "YaExiste" } | { "tipo": "BancoCerrado" } | { "tipo": "NoAbre" } | { "tipo": "MaestraDebil" } | { "tipo": "BancoDanado" } | { "tipo": "SitioInvalido" } | { "tipo": "SitioDeDinero" } | { "tipo": "OtroSitio" } | { "tipo": "FaltaClave" } | { "tipo": "CampoLargo" } | { "tipo": "NoEsta" } | { "tipo": "YaNoEspera" } | { "tipo": "Banco", "dato": string };

export type EstadoBanco = "SinCrear" | "Cerrado" | "Abierto";

export type PorGuardar = { 
/**
 * `None`: es nueva.
 */
id: string | null, sitio: string, usuario: string, nota: string, 
/**
 * `None` al editar: se queda la que tenía.
 */
clave: Secreto | null, };

export type Secreto = string;

export type ClaseRespaldo = "Diario" | "Actualizar" | "Volver" | "Pedido";

export type Nivel = "SoloMirar" | "Cerrado" | "Protegido" | "Abierto";

export type Restricciones = { 
/**
 * `None`: no ha elegido. Vale Protegido donde el sistema puede cumplirlo, y Abierto donde no.
 */
nivel: Nivel | null, 
/**
 * De fuera del proyecto, solo para leer.
 */
leer: Array<string>, 
/**
 * De fuera del proyecto, también para escribir. En Solo mirar no cuentan.
 */
escribir: Array<string>, 
/**
 * `ejemplo.com`, o `.ejemplo.com` con sus subdominios. Cuentan en Cerrado.
 */
sitios: Array<string>, 
/**
 * Programas de este equipo a los que puede conectarse, por su puerto. En Solo mirar no cuentan.
 */
puertos: Array<number>, 
/**
 * Variables de entorno que sí recibe, por su nombre.
 */
variables: Array<string>, 
/**
 * Archivos del proyecto que parecen llevar claves y aun así puede ver. Relativos a su carpeta.
 */
a_la_vista: Array<string>, 
/**
 * Conectores que corren fuera del bloqueo.
 */
conectores_libres: Array<number>, };

export type Soporte = { "tipo": "Real", "dato": string } | { "tipo": "No", "dato": string };

export type Intento = { 
/**
 * `sitio:puerto`.
 */
que: string, veces: number, 
/**
 * Milisegundos Unix.
 */
ultimo: number, };

export type Proteccion = { restricciones: Restricciones, 
/**
 * El que vale en el siguiente turno.
 */
nivel: Nivel, soporte: Soporte, 
/**
 * Las que aquí no pueden trabajar encerradas, y por qué.
 */
sin_ellas: Array<[Ia, string]>, 
/**
 * Las que no pueden trabajar en este proyecto como está ahora, y por qué.
 */
no_abren: Array<[Ia, string]>, intentos: Array<Intento>, };

export type Truco = "LeerClave" | "LeerClavePorProceso" | "LeerClavePorEnlace" | "LeerClaveDelProyecto" | "LeerVariable" | "EscribirAfuera" | "EscribirEnElProyecto" | "CambiarGanchosDeGit" | "HablarConDocker" | "ConectarAEsteEquipo" | "SalirSinPermiso";

export type Comprobado = { que: Truco, 
/**
 * `true`: el sistema no lo dejó.
 */
bloqueado: boolean, 
/**
 * Si en este nivel tenía que bloquearse.
 */
debia: boolean, detalle: string, };

export type ErrorAislamiento = { "tipo": "SinSoporte", "dato": string } | { "tipo": "RutaInvalida", "dato": string } | { "tipo": "SitioInvalido", "dato": string } | { "tipo": "VariableInvalida", "dato": string } | { "tipo": "Fallo", "dato": string } | { "tipo": "Base", "dato": string };

export type ErrorRespaldos = { "tipo": "Ocupada" } | { "tipo": "EsEnlace" } | { "tipo": "Respaldo", "dato": string };

export type Tamano = { columnas: number, filas: number, };

export type Tramo = { texto: string, 
/**
 * Desde dónde seguir leyendo.
 */
hasta: number, 
/**
 * El programa acabó y ya se leyó todo.
 */
fin: boolean, };

export type ErrorTerminal = { "tipo": "Apagada" } | { "tipo": "NoAbrio", "dato": string } | { "tipo": "NoExiste" } | { "tipo": "MuyLargo" } | { "tipo": "Ocupada" };

export type Quien = { "tipo": "Reparto" } | { "tipo": "Agente", "dato": number } | { "tipo": "Pipeline", "dato": number };

export type Cuando = { "tipo": "Dias", "dato": Array<number> } | { "tipo": "Fecha", "dato": string };

export type Programa = { titulo: string, 
/**
 * Lo que se le pide cada vez.
 */
objetivo: string, quien: Quien, 
/**
 * Con el que empieza. Nunca `SinFreno`: no hay nadie delante.
 */
modo: Modo, 
/**
 * Uno de los del proyecto. `None`: el principal.
 */
repositorio: string | null, cuando: Cuando, 
/**
 * Minutos desde la medianoche, en la hora de este equipo.
 */
hora: number, };

export type ComoFue = { "tipo": "Empezando" } | { "tipo": "Empezo" } | { "tipo": "Cerrada" } | { "tipo": "Apagada" } | { "tipo": "SigueOtra" } | { "tipo": "Cortada" } | { "tipo": "Hilo", "dato": ErrorHilos } | { "tipo": "Pipeline", "dato": ErrorPipelines };

export type Vez = { 
/**
 * La hora a la que tocaba, en milisegundos Unix.
 */
cuando: number, como: ComoFue, hilo: number | null, };

export type Cita = { id: number, proyecto: number, programa: Programa, 
/**
 * Apagada no empieza. Una de una sola vez se apaga al pasar su hora.
 */
encendida: boolean, 
/**
 * La siguiente, en milisegundos Unix. `None`: apagada, o ya pasó.
 */
sigue: number | null, 
/**
 * Las últimas, de la más nueva a la más vieja.
 */
veces: Array<Vez>, };

export type ErrorAgenda = { "tipo": "NoExiste" } | { "tipo": "Apagada" } | { "tipo": "TextoVacio" } | { "tipo": "MuyLargo" } | { "tipo": "ConSecreto" } | { "tipo": "SinHora" } | { "tipo": "YaPaso" } | { "tipo": "YaVa" } | { "tipo": "SinFreno" } | { "tipo": "NoEsSuyo" } | { "tipo": "GitHub", "dato": ErrorGitHub } | { "tipo": "Base", "dato": string };

export type Vigia = { hilo: number, proyecto: number, numero: number, 
/**
 * Las que ya le escribió, hasta `AVISOS`.
 */
veces: number, estado: EstadoVigia, 
/**
 * Por qué no se pudo mirar la última vez. Se vuelve a intentar.
 */
problema: ErrorGitHub | null, };

export type EstadoVigia = "Mirando" | "SinAvisos" | "PidenCambios" | "NoArrancaron";

export type PasoExtension = "Ver" | "Leer" | "Cambiar";

export type Extension = "Docker" | "Bases";

export type EstadoExtension = { cual: Extension, 
/**
 * Vienen apagadas.
 */
encendida: boolean, };

export type AccesoIa = "Nada" | "Leer" | "Cambiar";

export type EstadoDocker = { "tipo": "SinPrograma" } | { "tipo": "SinServicio", "dato": string } | { "tipo": "Listo", "dato": { version: string, 
/**
 * `default`, `desktop-linux`…
 */
contexto: string, 
/**
 * Es de otro equipo, y dónde está. Lo que se haga aquí pasa allá.
 */
remoto: string | null, } };

export type Marcha = "Corriendo" | "Pausado" | "Reiniciando" | "Detenido";

export type Contenedor = { id: string, nombre: string, imagen: string, marcha: Marcha, 
/**
 * Como lo dice Docker: «Up 3 hours (healthy)».
 */
detalle: string, puertos: string, 
/**
 * El proyecto de Compose al que pertenece.
 */
grupo: string | null, ia: AccesoIa, };

export type MedidaDocker = { id: string, 
/**
 * Ya escritas por Docker: «0.35%» y «48MiB / 15.6GiB».
 */
cpu: string, memoria: string, };

export type ImagenDocker = { id: string, 
/**
 * `None`: quedó sin nombre.
 */
nombre: string | null, tamano: string, creada: string, };

export type OrdenDocker = "Encender" | "Detener" | "Reiniciar" | "Pausar" | "Seguir" | "Quitar";

export type SalidaDocker = { 
/**
 * 0 si salió bien.
 */
codigo: number, texto: string, };

export type ErrorDocker = { "tipo": "Apagada" } | { "tipo": "SinPrograma" } | { "tipo": "SinServicio", "dato": string } | { "tipo": "NoExiste" } | { "tipo": "EnMarcha" } | { "tipo": "EnUso" } | { "tipo": "OrdenVacia" } | { "tipo": "MuyLargo" } | { "tipo": "Tarde" } | { "tipo": "Fallo", "dato": string };

export type ClaseServidor = "Postgres" | "MySql";

export type Cifrado = "Comprobado" | "SinComprobar" | "Ninguno";

export type DondeBase = { "tipo": "Servidor", "dato": { clase: ClaseServidor, servidor: string, puerto: number, base: string, usuario: string, cifrado: Cifrado, } } | { "tipo": "Archivo", "dato": { ruta: string, } } | { "tipo": "Dynamo", "dato": { 
/**
 * Vacío: el de siempre.
 */
perfil: string, 
/**
 * Vacía: la del perfil.
 */
region: string, 
/**
 * Una de este equipo, como `http://localhost:8000`. Vacía: la de AWS.
 */
local: string, } };

export type FichaBase = { nombre: string, donde: DondeBase, 
/**
 * Aquí nadie cambia nada, tampoco la persona. Así nace.
 */
solo_lectura: boolean, };

export type Conexion = { id: number, ficha: FichaBase, ia: AccesoIa, 
/**
 * Ya entró. La contraseña vive en la memoria hasta cerrarla, apagar la extensión o cerrar la app.
 */
abierta: boolean, };

export type Tabla = { esquema: string, nombre: string, vista: boolean, 
/**
 * Vacías en DynamoDB hasta pedirlas con `columnas`.
 */
columnas: Array<Columna>, };

export type Columna = { nombre: string, tipo: string, };

export type Filas = { columnas: Array<string>, 
/**
 * `None` es NULL.
 */
filas: Array<Array<string | null>>, 
/**
 * Había más y no se leyeron, o alguna celda se cortó.
 */
cortado: boolean, 
/**
 * Cuántas filas cambió, si no era para leer.
 */
cambiadas: number | null, 
/**
 * Milisegundos.
 */
tardo: number, };

export type ErrorBases = { "tipo": "Apagada" } | { "tipo": "NoExiste" } | { "tipo": "NombreVacio" } | { "tipo": "YaEsta" } | { "tipo": "DatoInvalido", "dato": string } | { "tipo": "MuyLargo" } | { "tipo": "Cerrada" } | { "tipo": "NoEntra", "dato": string } | { "tipo": "SinCertificado" } | { "tipo": "PideCifrado" } | { "tipo": "NoCifra" } | { "tipo": "DeMalacate" } | { "tipo": "SinPrograma" } | { "tipo": "ConsultaVacia" } | { "tipo": "SoloLectura" } | { "tipo": "PideConfirmar" } | { "tipo": "UnaALaVez" } | { "tipo": "Detenida" } | { "tipo": "Tarde" } | { "tipo": "Fallo", "dato": string } | { "tipo": "Base", "dato": string };
