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
creada: number, };

export type Respuesta = "Permitida" | "Negada" | "Vencida";

export type ErrorPermisos = { "tipo": "YaResuelta" } | { "tipo": "Vencida" } | { "tipo": "NoExiste" } | { "tipo": "Base", "dato": string };

export type Reglas = { 
/**
 * En orden de preferencia. Una IA que no está aquí nunca recibe nada.
 */
ias: Array<Ia>, modo: Modo, };

export type Proyecto = { id: number, nombre: string, 
/**
 * Ruta real, sin enlaces simbólicos.
 */
carpeta: string, reglas: Reglas, };

export type ErrorProyectos = { "tipo": "CarpetaEnUso", "dato": { proyecto: string, } } | { "tipo": "CarpetaInvalida", "dato": string } | { "tipo": "NombreVacio" } | { "tipo": "NoExiste" } | { "tipo": "ReglaInvalida", "dato": string } | { "tipo": "Base", "dato": string };

export type Motivo = { "tipo": "AppCerrada" } | { "tipo": "Detenido" } | { "tipo": "SinCuota", "dato": { 
/**
 * Segundos Unix, si la IA lo informó.
 */
reinicio: number | null, } } | { "tipo": "SinSesion" } | { "tipo": "Error", "dato": string };

export type Estado = { "tipo": "Listo" } | { "tipo": "Trabajando" } | { "tipo": "EsperaPermiso" } | { "tipo": "Interrumpido", "dato": Motivo };

export type Hilo = { id: number, proyecto: number, estado: Estado, };

export type Envio = { texto: string, 
/**
 * `None`: lo que la CLI use por defecto.
 */
modelo: string | null, esfuerzo: string | null, modo: Modo, };

export type EnCola = { id: number, envio: Envio, };

export type Contenido = { "tipo": "Mensaje", "dato": string } | { "tipo": "Inicio", "dato": { ia: Ia, modelo: string | null, esfuerzo: string | null, modo: Modo, } } | { "tipo": "Texto", "dato": string } | { "tipo": "AccionInicia", "dato": { id: string, que: string, } } | { "tipo": "AccionTermina", "dato": { id: string, bien: boolean, salida: string, } } | { "tipo": "Permiso", "dato": Solicitud } | { "tipo": "PermisoResuelto", "dato": { solicitud: number, respuesta: Respuesta, } } | { "tipo": "Consumo", "dato": Consumo } | { "tipo": "Contexto", "dato": { usados: number, ventana: number | null, } } | { "tipo": "Interrumpido", "dato": Motivo } | { "tipo": "Fin" };

export type Evento = { 
/**
 * Crece siempre; ordena la conversación.
 */
numero: number, turno: number, 
/**
 * Milisegundos Unix.
 */
cuando: number, contenido: Contenido, };

export type ErrorHilos = { "tipo": "NoExiste" } | { "tipo": "TextoVacio" } | { "tipo": "SinTurno" } | { "tipo": "NadaQueContinuar" } | { "tipo": "YaEnviado" } | { "tipo": "ModoNoDisponible" } | { "tipo": "IaNoPermitida" } | { "tipo": "Base", "dato": string };

export type Aviso = { "tipo": "Proyecto", "dato": Proyecto } | { "tipo": "HiloEstado", "dato": { hilo: number, estado: Estado, } } | { "tipo": "HiloEvento", "dato": { hilo: number, evento: Evento, } } | { "tipo": "HiloCola", "dato": { hilo: number, } } | { "tipo": "Permiso", "dato": Solicitud } | { "tipo": "PermisoResuelto", "dato": { id: number, respuesta: Respuesta, } };
