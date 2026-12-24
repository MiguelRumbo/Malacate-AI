// Generado desde crates/contratos con MALACATE_TIPOS=1. No editar.

export type Ia = "Claude" | "Codex" | "Antigravity";

export type Modelo = { id: string, nombre: string, 
/**
 * Vacío si la CLI no informa esfuerzos para este modelo.
 */
esfuerzos: Array<string>, };

export type Consumo = { modelo: string | null, entrada_nueva: number | null, cache_leida: number | null, cache_escrita: number | null, salida: number | null, 
/**
 * Ya va dentro de `salida`.
 */
razonamiento: number | null, };

export type Modo = "Plan" | "Preguntar" | "Auto" | "SinFreno";

export type Accion = { "tipo": "Leer", "dato": { rutas: Array<string>, } } | { "tipo": "Escribir", "dato": { rutas: Array<string>, } } | { "tipo": "Ejecutar", "dato": { comando: string, carpeta: string | null, } } | { "tipo": "Red", "dato": { destino: string, } } | { "tipo": "Herramienta", "dato": { nombre: string, } } | { "tipo": "Desconocida", "dato": { que: string, } };

export type Solicitud = { id: number, hilo: number, accion: Accion, motivo: string, 
/**
 * Milisegundos Unix.
 */
creada: number, 
/**
 * Se puede permitir para siempre.
 */
recordable: boolean, };

export type Respuesta = "Permitida" | "Negada" | "Vencida";

export type ErrorPermisos = { "tipo": "YaResuelta" } | { "tipo": "Vencida" } | { "tipo": "NoExiste" } | { "tipo": "NoRecordable" } | { "tipo": "TextoVacio" } | { "tipo": "MuyLargo" } | { "tipo": "YaEsta" } | { "tipo": "ConSecreto" } | { "tipo": "Base", "dato": string };

export type Apariencia = "Sistema" | "Clara" | "Oscura";

export type Ajustes = { apariencia: Apariencia, 
/**
 * Cuántos trabajan al mismo tiempo en toda la app, de 1 a 8. Los chats principales no cuentan.
 */
hilos_a_la_vez: number, };

export type ClaseRegla = "Freno" | "Permiso";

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
ias: Array<Ia>, modo: Modo, relevo: Relevo, };

export type Proyecto = { id: number, nombre: string, 
/**
 * Ruta real, sin enlaces simbólicos.
 */
carpeta: string, reglas: Reglas, };

export type ErrorProyectos = { "tipo": "CarpetaEnUso", "dato": { proyecto: string, } } | { "tipo": "CarpetaInvalida", "dato": string } | { "tipo": "NombreVacio" } | { "tipo": "NoExiste" } | { "tipo": "ReglaInvalida", "dato": string } | { "tipo": "Base", "dato": string };

export type PorQue = "SinCuota" | "APeticion" | "Reglas";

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

export type Situacion = "Abierto" | "Terminado" | "Archivado" | "EnPapelera" | "Vaciado";

export type Hilo = { id: number, proyecto: number, 
/**
 * La copia de trabajo (worktree) en que trabaja. `None`: el chat principal, en la carpeta del proyecto. En la
 * papelera, dice a dónde volvería.
 */
copia: string | null, 
/**
 * El que puso la persona al abrirlo. `None`: el principal o una copia retomada.
 */
titulo: string | null, 
/**
 * La que hizo su último turno.
 */
ia: Ia | null, situacion: Situacion, estado: Estado, };

export type Nuevo = { titulo: string, 
/**
 * El objetivo: es su primer mensaje.
 */
envio: Envio, };

export type Abierto = { hilo: Hilo, 
/**
 * Archivos del proyecto que no viajaron por no estar guardados en Git.
 */
sin_guardar: number, 
/**
 * Hay archivos grandes que quedaron como referencias.
 */
con_lfs: boolean, };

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
modelo: string | null, esfuerzo: string | null, modo: Modo, };

export type EnCola = { id: number, envio: Envio, };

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

export type Entorno = { carpeta: string, 
/**
 * `None`: no es un repositorio o no se pudo leer.
 */
git: GitDelHilo | null, };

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

export type Contenido = { "tipo": "Mensaje", "dato": string } | { "tipo": "Inicio", "dato": { ia: Ia, modelo: string | null, esfuerzo: string | null, modo: Modo, 
/**
 * El de `contexto` que recibió antes del mensaje.
 */
paquete: number | null, } } | { "tipo": "Relevo", "dato": { de: Ia, a: Ia, por_que: PorQue, } } | { "tipo": "Espero", "dato": { 
/**
 * Milisegundos Unix.
 */
desde: number, } } | { "tipo": "Texto", "dato": string } | { "tipo": "AccionInicia", "dato": { id: string, que: string, } } | { "tipo": "AccionTermina", "dato": { id: string, bien: boolean, salida: string, } } | { "tipo": "Permiso", "dato": Solicitud } | { "tipo": "PermisoResuelto", "dato": { solicitud: number, respuesta: Respuesta, } } | { "tipo": "Consumo", "dato": Consumo } | { "tipo": "Contexto", "dato": { usados: number, ventana: number | null, } } | { "tipo": "Interrumpido", "dato": Motivo } | { "tipo": "Creados", "dato": Array<string> } | { "tipo": "EspacioLiberado", "dato": { ia: Ia, } } | { "tipo": "Entrega", "dato": Entrega } | { "tipo": "Fin" };

export type Evento = { 
/**
 * Crece siempre; ordena la conversación.
 */
numero: number, turno: number, 
/**
 * Milisegundos Unix.
 */
cuando: number, contenido: Contenido, };

export type ErrorHilos = { "tipo": "NoExiste" } | { "tipo": "TextoVacio" } | { "tipo": "SinTurno" } | { "tipo": "NadaQueContinuar" } | { "tipo": "YaEnviado" } | { "tipo": "ModoNoDisponible" } | { "tipo": "IaNoPermitida" } | { "tipo": "Ocupado" } | { "tipo": "NadaQueLiberar" } | { "tipo": "CopiaInvalida", "dato": string } | { "tipo": "Git", "dato": string } | { "tipo": "EsPrincipal" } | { "tipo": "NadaQueEntregar" } | { "tipo": "EnPapelera" } | { "tipo": "FueraDePapelera" } | { "tipo": "Base", "dato": string };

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

export type Decision = { id: number, proyecto: number, texto: string, };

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

export type Candidato = { nombre: string, carpeta: boolean, tokens: number | null, 
/**
 * Líneas que parecen tener una contraseña o una llave.
 */
secretos: Array<number>, 
/**
 * Por qué no se puede agregar.
 */
problema: string | null, };

export type ErrorContexto = { "tipo": "TextoVacio" } | { "tipo": "MuyLargo" } | { "tipo": "NoCabe" } | { "tipo": "Secretos", "dato": Array<number> } | { "tipo": "NoSePuede", "dato": string } | { "tipo": "NoExiste" } | { "tipo": "Base", "dato": string };

export type EstadoCopia = { "tipo": "Sana", "dato": { 
/**
 * Archivos sin guardar en Git.
 */
cambios: number, 
/**
 * Commits que la carpeta del proyecto no tiene. `None`: no se pudo comparar.
 */
adelante: number | null, } } | { "tipo": "Borrada" } | { "tipo": "Ajena" } | { "tipo": "Ilegible", "dato": string };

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

export type Aviso = { "tipo": "Proyecto", "dato": Proyecto } | { "tipo": "Cuota", "dato": CuotaDeIa } | { "tipo": "Hilo", "dato": Hilo } | { "tipo": "HiloEstado", "dato": { hilo: number, estado: Estado, } } | { "tipo": "HiloEvento", "dato": { hilo: number, evento: Evento, } } | { "tipo": "HiloCola", "dato": { hilo: number, } } | { "tipo": "Permiso", "dato": Solicitud } | { "tipo": "PermisoResuelto", "dato": { id: number, respuesta: Respuesta, } };
