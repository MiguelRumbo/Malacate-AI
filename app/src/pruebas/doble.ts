import { vi } from "vitest";
import type { Adjunto, Agente, Ajustes, Aprendido, Aviso, Cambios, Candidata, Candidato, Cita, Comparacion, Conector, Contenido, Copia, Corrida, Credencial, CuotaDeIa, Decision, EnTuEquipo, Entorno, Estado, EstadoBanco, Evento, Filtro, Hilo, Informe, Mapa, Nota, Paquete, Pipeline, Por, Suma, Proyecto, PullDetalle, Receta, Recuerdo, Regla, Respaldo, Resultado, Salida, Skill, Solicitud } from "../contratos";
import type { Motor, Puente } from "../puente";

export const proyecto = (id: number, nombre: string): Proyecto => ({
  id,
  nombre,
  carpeta: `/p/${nombre}`,
  otros: [],
  reglas: { ias: ["Claude"], modo: "Auto", relevo: { solo: true, volver: false, esperar: true }, reparto: [] },
});

export const decision: Decision = { id: 1, proyecto: 1, texto: "", propuso: null, hilo: null, guardada: null, prueba: null };

export const candidata = (letra: "A" | "B", mas: Partial<Candidata> = {}): Candidata => ({
  letra,
  falla: null,
  resumen: `Resumen ${letra}`,
  cambios: { archivos: [{ ruta: `color${letra}.ts`, antes: null, clase: "Nuevo", mas: 3, menos: 0 }], total: 1 },
  quien: null,
  hilo: null,
  con_regla: null,
  ...mas,
});

export const comparacion = (mas: Partial<Comparacion> = {}): Comparacion => ({
  id: 7,
  proyecto: 1,
  titulo: "Buscar por color",
  objetivo: "Que se pueda buscar por color",
  creada: 0,
  sin_guardar: 0,
  en_marcha: false,
  piden: [],
  partes: [candidata("A"), candidata("B")],
  eleccion: null,
  ensaya: null,
  ...mas,
});

export const cuota = (mas: Partial<CuotaDeIa> = {}): CuotaDeIa => ({
  ia: "Claude",
  ventanas: [],
  leida: null,
  limite: null,
  problema: null,
  ...mas,
});

export const paquete = (mas: Partial<Paquete> = {}): Paquete => ({
  id: 3,
  texto: "Contexto <b>del proyecto</b>\u200B",
  objetivo: "Cobrar con tarjeta",
  decisiones: 4,
  adjuntos: 0,
  archivos: 6,
  turnos: 12,
  omitidos: 31,
  ...mas,
});

export const motor = (mas: Partial<Motor> = {}): Motor => ({
  ia: "Claude",
  version: "1",
  problema: null,
  modelos: [{ id: "opus", nombre: "Opus", esfuerzos: ["low", "xhigh", "raro"] }],
  modos: ["Plan", "Auto"],
  ...mas,
});

export const ev = (numero: number, contenido: Contenido, turno = 1): Evento => ({ numero, turno, cuando: numero, contenido });

export const texto = (numero: number, dato: string, turno = 1) => ev(numero, { tipo: "Texto", dato }, turno);

export const solicitud = (comando: string, hilo = 1, id = 7): Solicitud => ({
  id,
  hilo,
  accion: { tipo: "Ejecutar", dato: { comando, carpeta: null } },
  motivo: "Publicar siempre pregunta",
  creada: 0,
  recordable: false,
  programas: [],
});

export const adjunto = (id: number, nombre: string, mas: Partial<Adjunto> = {}): Adjunto => ({
  id,
  proyecto: 1,
  nombre,
  origen: { tipo: "Archivo" },
  fijado: false,
  apagadas: [],
  tokens: 100,
  creado: 0,
  falta: false,
  ...mas,
});

export const hiloAparte = (mas: Partial<Hilo> = {}): Hilo => ({ id: 30, proyecto: 1, copia: "/casa/Malacate/uno/pago", titulo: "Pago con tarjeta", padre: null, ia: "Claude", situacion: "Abierto", estado: { tipo: "Listo" }, sin_ver: false, movido: null, antes: null, agente: null, ...mas });

export const agente = (mas: Partial<Agente> = {}): Agente => ({
  id: 5,
  proyecto: 1,
  ficha: { nombre: "Revisa", figura: "circulo", instrucciones: "Busca errores graves.", tarea: "Revisar", modo: "Plan", ia: null },
  encendido: true,
  ...mas,
});

export const cita = (mas: Partial<Cita> = {}): Cita => ({
  id: 5,
  proyecto: 1,
  programa: { titulo: "Revisar pendientes", objetivo: "Mira qué falta", quien: { tipo: "Agente", dato: 1 }, modo: "Plan", repositorio: null, cuando: { tipo: "Dias", dato: [1, 2, 3, 4, 5] }, hora: 540 },
  encendida: true,
  sigue: null,
  veces: [],
  ...mas,
});

export const receta: Receta = {
  nombre: "Con revisión",
  detalle: "Una construye y otra revisa",
  pasos: [
    { tipo: "Ia", dato: { titulo: "Construir", instrucciones: "Hazlo", tarea: "Implementar", solo_lectura: false, ia: null } },
    { tipo: "Ia", dato: { titulo: "Revisar", instrucciones: "Míralo", tarea: "Revisar", solo_lectura: true, ia: null } },
    { tipo: "Aprobar" },
    { tipo: "Publicar" },
  ],
};

export const corrida = (mas: Partial<Corrida> = {}): Corrida => ({
  id: 8,
  proyecto: 1,
  pipeline: "Con revisión",
  titulo: "Pago",
  objetivo: "Cobrar con tarjeta",
  pasos: receta.pasos,
  va: 0,
  estado: { tipo: "EnMarcha" },
  hilo: 30,
  hechos: [],
  sin_guardar: 0,
  creada: 0,
  movida: 0,
  ...mas,
});

export const suma = (mas: Partial<Suma> = {}): Suma => ({
  turnos: 4,
  anteriores: 0,
  sin_tokens: 0,
  entrada_nueva: 1000,
  cache_leida: 8000,
  cache_escrita: 500,
  salida: 500,
  trabajo: 600_000,
  espera_permiso: 60_000,
  espera_cuota: 0,
  reloj: 500_000,
  equivalente: 19_720_000,
  ahorro_cache: 5_000_000,
  sin_precio: 0,
  estimado: false,
  ...mas,
});

export const informe = (mas: Partial<Informe> = {}): Informe => ({ total: suma(), filas: [{ clave: "Claude", suma: suma() }], precios: "2026-12-23", ...mas });

/** Puente doble: datos en memoria, cada método es un espía y `avisar` manda avisos. El hilo lleva el número de su proyecto. */
export function doble(datos: { proyectos?: Proyecto[]; motores?: Motor[]; eventos?: Evento[]; estado?: Estado; pendientes?: Solicitud[]; cuotas?: CuotaDeIa[]; decisiones?: Decision[]; recuerdos?: Recuerdo[]; agentes?: Agente[]; conectores?: Conector[]; skills?: Skill[]; enTuEquipo?: EnTuEquipo[]; pipelines?: Pipeline[]; corridas?: Corrida[]; agenda?: Cita[]; copias?: Copia[]; adjuntos?: Adjunto[]; candidatos?: Candidato[]; comparaciones?: Comparacion[]; reglas?: Regla[]; entorno?: Entorno; hilos?: Hilo[]; resultados?: Resultado[]; cambios?: Cambios; mapa?: Mapa; notas?: Nota[]; pulls?: PullDetalle[]; salida?: Salida; ajustes?: Ajustes; respaldos?: Respaldo[]; banco?: EstadoBanco; credenciales?: Credencial[]; informes?: (filtro: Filtro, por: Por) => Informe } = {}) {
  const oyentes = new Set<(a: Aviso) => void>();
  const proyectos = datos.proyectos ?? [proyecto(1, "Uno")];
  const puente = {
    proyectos: vi.fn<Puente["proyectos"]>(async () => proyectos),
    elegirCarpeta: vi.fn<Puente["elegirCarpeta"]>(async () => "/casa/tienda"),
    registrarProyecto: vi.fn<Puente["registrarProyecto"]>(async (nombre) => proyecto(9, nombre)),
    agregarRepositorio: vi.fn<Puente["agregarRepositorio"]>(async (id) => ({ ...proyectos.find((p) => p.id === id)!, otros: ["/casa/tienda"] })),
    quitarRepositorio: vi.fn<Puente["quitarRepositorio"]>(async (id) => ({ ...proyectos.find((p) => p.id === id)!, otros: [] })),
    comparar: vi.fn<Puente["comparar"]>(async (id, { titulo, objetivo, ensaya }) => ({ ...comparacion({ proyecto: id, titulo, objetivo, ensaya }), en_marcha: true, partes: [] })),
    comparaciones: vi.fn<Puente["comparaciones"]>(async () => datos.comparaciones ?? []),
    unaComparacion: vi.fn<Puente["unaComparacion"]>(async (id) => comparacion({ id, eleccion: { tipo: "Una", dato: "A" } })),
    detalleComparado: vi.fn<Puente["detalleComparado"]>(async () => ({ tipo: "Texto", dato: [[{ clase: "Mas", antes: null, ahora: 1, texto: "color();" }]] })),
    detenerComparacion: vi.fn<Puente["detenerComparacion"]>(async () => {}),
    seguirComparacion: vi.fn<Puente["seguirComparacion"]>(async () => {}),
    elegirComparada: vi.fn<Puente["elegirComparada"]>(async (id, eleccion) => {
      const c = datos.comparaciones!.find((x) => x.id === id)!;
      const quien = (ia: "Claude" | "Codex") => ({ ia, modelo: null, esfuerzo: null });
      return { ...c, eleccion, partes: c.partes.map((p) => ({ ...p, quien: quien(p.letra === "A" ? "Codex" : "Claude"), hilo: p.letra === "A" ? 30 : 31, con_regla: c.ensaya && p.letra === "A" })) };
    }),
    agenda: vi.fn<Puente["agenda"]>(async () => datos.agenda ?? []),
    crearCita: vi.fn<Puente["crearCita"]>(async (de, programa) => cita({ proyecto: de, programa })),
    cambiarCita: vi.fn<Puente["cambiarCita"]>(async (id, programa) => cita({ id, programa })),
    encenderCita: vi.fn<Puente["encenderCita"]>(async (id, encendida) => cita({ id, encendida })),
    quitarCita: vi.fn<Puente["quitarCita"]>(async () => {}),
    empezarCita: vi.fn<Puente["empezarCita"]>(async (id) => cita({ id })),
    abrirTerminal: vi.fn<Puente["abrirTerminal"]>(async () => {}),
    leerTerminal: vi.fn<Puente["leerTerminal"]>(async () => {
      throw { tipo: "NoExiste" };
    }),
    escribirTerminal: vi.fn<Puente["escribirTerminal"]>(async () => {}),
    ajustarTerminal: vi.fn<Puente["ajustarTerminal"]>(async () => {}),
    nubeRevisar: vi.fn<Puente["nubeRevisar"]>(async () => ({ repositorio: "ana/tienda", publico: false, rama: "hilo/pago", commit: "c1", sin_guardar: 0, ias: ["Claude", "Codex"], permitidas: [] })),
    nubePermitir: vi.fn<Puente["nubePermitir"]>(async () => {}),
    nubeMandar: vi.fn<Puente["nubeMandar"]>(async (_, hilo, { ia, encargo }) => ({ id: 1, hilo, ia, encargo, rama: "hilo/pago", enlace: null, cuando: 0 })),
    nubeMandados: vi.fn<Puente["nubeMandados"]>(async () => []),
    nubeOlvidar: vi.fn<Puente["nubeOlvidar"]>(async () => {}),
    nubeVer: vi.fn<Puente["nubeVer"]>(async () => {}),
    cerrarTerminal: vi.fn<Puente["cerrarTerminal"]>(async () => {}),
    motores: vi.fn<Puente["motores"]>(async () => datos.motores ?? [motor()]),
    hiloPrincipal: vi.fn<Puente["hiloPrincipal"]>(async (id) => ({ id, proyecto: id, copia: null, titulo: null, ia: null, padre: null, situacion: "Abierto", estado: datos.estado ?? { tipo: "Listo" }, sin_ver: false, movido: null, antes: null, agente: null })),
    hilos: vi.fn<Puente["hilos"]>(async (id) => [{ id, proyecto: id, copia: null, titulo: null, ia: null, padre: null, situacion: "Abierto", estado: datos.estado ?? { tipo: "Listo" }, sin_ver: false, movido: null, antes: null, agente: null }, ...(datos.hilos ?? []).filter((h) => h.proyecto === id)]),
    abrirPropuesta: vi.fn<Puente["abrirPropuesta"]>(async (_hilo, _propuesta, partes) => ({ abiertos: partes.map((p, i) => ({ hilo: hiloAparte({ id: 90 + i, titulo: p.titulo }), sin_guardar: 0, con_lfs: false })), fallas: [] })),
    ensayarReparto: vi.fn<Puente["ensayarReparto"]>(async () => ({ tipo: "Pregunta" })),
    copias: vi.fn<Puente["copias"]>(async () => datos.copias ?? []),
    retomarCopia: vi.fn<Puente["retomarCopia"]>(async (proyecto, copia) => ({ id: 40, proyecto, copia, titulo: null, ia: null, padre: null, situacion: "Abierto", estado: { tipo: "Listo" }, sin_ver: false, movido: null, antes: null, agente: null })),
    bifurcar: vi.fn<Puente["bifurcar"]>(async (_hilo, _turno, titulo) => ({ hilo: hiloAparte({ id: 42, titulo }), sin_guardar: 0, con_lfs: false })),
    abrirHilo: vi.fn<Puente["abrirHilo"]>(async (proyecto, { titulo }) => ({ hilo: hiloAparte({ id: 41, proyecto, titulo }), sin_guardar: 0, con_lfs: false })),
    juntarHilo: vi.fn<Puente["juntarHilo"]>(async () => ({ rama: "main", archivos: 1, choca: [] })),
    terminarHilo: vi.fn<Puente["terminarHilo"]>(async () => {}),
    equipo: vi.fn<Puente["equipo"]>(async () => ({ sistema: "Ubuntu", nucleos: 8, cpu: 18, memoria: { usado: 14, total: 32 }, disco: null })),
    visto: vi.fn<Puente["visto"]>(async () => {}),
    cambios: vi.fn<Puente["cambios"]>(async () => datos.cambios ?? { archivos: [], total: 0 }),
    detalle: vi.fn<Puente["detalle"]>(async () => ({ tipo: "Texto", dato: [] })),
    archivos: vi.fn<Puente["archivos"]>(async () => []),
    archivo: vi.fn<Puente["archivo"]>(async () => ({ tipo: "Texto", dato: [] })),
    mapa: vi.fn<Puente["mapa"]>(async () => [datos.mapa ?? { repositorio: "/p/Uno", publicado: null, trabajos: [] }]),
    notas: vi.fn<Puente["notas"]>(async () => datos.notas ?? []),
    anotar: vi.fn<Puente["anotar"]>(async (hilo, sobre, texto) => ({ id: 70, hilo, sobre, texto, creada: 0 })),
    cambiarNota: vi.fn<Puente["cambiarNota"]>(async (id, texto) => ({ ...datos.notas!.find((n) => n.id === id)!, texto })),
    quitarNota: vi.fn<Puente["quitarNota"]>(async () => {}),
    enviarNotas: vi.fn<Puente["enviarNotas"]>(async (_hilo, envio) => ({ id: 71, envio })),
    githubRepositorio: vi.fn<Puente["githubRepositorio"]>(async () => ({ nombre: "ana/tienda", publico: false, principal: "main", puede_publicar: true })),
    githubPulls: vi.fn<Puente["githubPulls"]>(async () => (datos.pulls ?? []).map((p) => p.pull)),
    githubPull: vi.fn<Puente["githubPull"]>(async (_proyecto, _repositorio, numero) => datos.pulls!.find((p) => p.pull.numero === numero)!),
    githubIssues: vi.fn<Puente["githubIssues"]>(async () => []),
    githubIssue: vi.fn<Puente["githubIssue"]>(async (_proyecto, _repositorio, numero) => ({ issue: { numero, titulo: "Falla", autor: "eva", movido: 0 }, cuerpo: "", comentarios: [] })),
    githubSalida: vi.fn<Puente["githubSalida"]>(async () => datos.salida!),
    githubGuardar: vi.fn<Puente["githubGuardar"]>(async () => {}),
    githubPublicar: vi.fn<Puente["githubPublicar"]>(async () => 16),
    githubComentar: vi.fn<Puente["githubComentar"]>(async () => {}),
    githubPedirRevision: vi.fn<Puente["githubPedirRevision"]>(async () => {}),
    githubUnir: vi.fn<Puente["githubUnir"]>(async () => {}),
    githubAbrir: vi.fn<Puente["githubAbrir"]>(async () => {}),
    vistaServidores: vi.fn<Puente["vistaServidores"]>(async () => [5173]),
    vistaAbrir: vi.fn<Puente["vistaAbrir"]>(async () => ({ pagina: "http://localhost:5173/", senalando: false, senalado: null, detenida: null })),
    vistaSenalar: vi.fn<Puente["vistaSenalar"]>(async () => {}),
    vistaLeer: vi.fn<Puente["vistaLeer"]>(async () => ({ pagina: null, senalando: false, senalado: null, detenida: null })),
    vistaFoto: vi.fn<Puente["vistaFoto"]>(async () => null),
    vistaRecargar: vi.fn<Puente["vistaRecargar"]>(async () => {}),
    vistaCerrar: vi.fn<Puente["vistaCerrar"]>(async () => {}),
    paginaDeIa: vi.fn<Puente["paginaDeIa"]>(async () => null),
    tomarPagina: vi.fn<Puente["tomarPagina"]>(async () => {}),
    cerrarPagina: vi.fn<Puente["cerrarPagina"]>(async () => {}),
    archivarHilo: vi.fn<Puente["archivarHilo"]>(async () => {}),
    borrarHilo: vi.fn<Puente["borrarHilo"]>(async () => {}),
    restaurarHilo: vi.fn<Puente["restaurarHilo"]>(async () => {}),
    vaciarHilo: vi.fn<Puente["vaciarHilo"]>(async () => {}),
    historia: vi.fn<Puente["historia"]>(async () => datos.eventos ?? []),
    cola: vi.fn<Puente["cola"]>(async () => []),
    guardarImagen: vi.fn<Puente["guardarImagen"]>(async () => 31),
    imagen: vi.fn<Puente["imagen"]>(async () => new ArrayBuffer(4)),
    imagenCopiada: vi.fn<Puente["imagenCopiada"]>(async () => new ArrayBuffer(0)),
    enviar: vi.fn<Puente["enviar"]>(async (_hilo, envio) => ({ id: 100, envio })),
    retirar: vi.fn<Puente["retirar"]>(async () => {}),
    detener: vi.fn<Puente["detener"]>(async () => {}),
    continuar: vi.fn<Puente["continuar"]>(async () => {}),
    entorno: vi.fn<Puente["entorno"]>(async () => datos.entorno ?? { repositorio: null, carpeta: "/p/Uno", git: null, instalar: null }),
    resultados: vi.fn<Puente["resultados"]>(async () => datos.resultados ?? []),
    desglose: vi.fn<Puente["desglose"]>(async () => null),
    liberar: vi.fn<Puente["liberar"]>(async () => {}),
    cuotas: vi.fn<Puente["cuotas"]>(async () => datos.cuotas ?? []),
    actualizarCuotas: vi.fn<Puente["actualizarCuotas"]>(async () => {}),
    cambiarReglas: vi.fn<Puente["cambiarReglas"]>(async (id, reglas) => ({ ...proyectos.find((p) => p.id === id)!, reglas })),
    paquete: vi.fn<Puente["paquete"]>(async (id) => paquete({ id })),
    decisiones: vi.fn<Puente["decisiones"]>(async () => datos.decisiones ?? []),
    guardarDecision: vi.fn<Puente["guardarDecision"]>(async (proyecto, texto) => ({ ...decision, id: 50, proyecto, texto })),
    cambiarDecision: vi.fn<Puente["cambiarDecision"]>(async (id, texto) => ({ ...decision, id, texto })),
    conectores: vi.fn<Puente["conectores"]>(async () => datos.conectores ?? []),
    crearConector: vi.fn<Puente["crearConector"]>(async () => 80),
    cambiarConector: vi.fn<Puente["cambiarConector"]>(async () => {}),
    encenderConector: vi.fn<Puente["encenderConector"]>(async () => {}),
    apagarConector: vi.fn<Puente["apagarConector"]>(async () => {}),
    skills: vi.fn<Puente["skills"]>(async () => datos.skills ?? []),
    elegirSkill: vi.fn<Puente["elegirSkill"]>(async () => null),
    sumarHallada: vi.fn<Puente["sumarHallada"]>(async () => 81),
    quitarCapacidad: vi.fn<Puente["quitarCapacidad"]>(async () => {}),
    repartirCapacidad: vi.fn<Puente["repartirCapacidad"]>(async () => {}),
    enTuEquipo: vi.fn<Puente["enTuEquipo"]>(async () => datos.enTuEquipo ?? []),
    pipelines: vi.fn<Puente["pipelines"]>(async () => datos.pipelines ?? []),
    crearPipeline: vi.fn<Puente["crearPipeline"]>(async (de, receta) => ({ id: 70, proyecto: de, receta, sin_parar: 1 })),
    cambiarPipeline: vi.fn<Puente["cambiarPipeline"]>(async (id, receta) => ({ id, proyecto: 1, receta, sin_parar: 1 })),
    quitarPipeline: vi.fn<Puente["quitarPipeline"]>(async () => {}),
    corridas: vi.fn<Puente["corridas"]>(async (de) => (datos.corridas ?? []).filter((c) => c.proyecto === de)),
    iniciarCorrida: vi.fn<Puente["iniciarCorrida"]>(async () => corrida()),
    aprobarCorrida: vi.fn<Puente["aprobarCorrida"]>(async () => corrida()),
    corregirCorrida: vi.fn<Puente["corregirCorrida"]>(async () => corrida()),
    repetirCorrida: vi.fn<Puente["repetirCorrida"]>(async () => corrida()),
    saltarPaso: vi.fn<Puente["saltarPaso"]>(async () => corrida()),
    detenerCorrida: vi.fn<Puente["detenerCorrida"]>(async () => {}),
    dejarCorrida: vi.fn<Puente["dejarCorrida"]>(async () => corrida()),
    agentes: vi.fn<Puente["agentes"]>(async () => datos.agentes ?? []),
    crearAgente: vi.fn<Puente["crearAgente"]>(async (de, ficha) => agente({ id: 60, proyecto: de, ficha })),
    cambiarAgente: vi.fn<Puente["cambiarAgente"]>(async (id, ficha) => agente({ id, ficha })),
    encenderAgente: vi.fn<Puente["encenderAgente"]>(async (id, encendido) => agente({ id, encendido })),
    quitarAgente: vi.fn<Puente["quitarAgente"]>(async () => {}),
    recuerdos: vi.fn<Puente["recuerdos"]>(async () => datos.recuerdos ?? []),
    guardarLeccion: vi.fn<Puente["guardarLeccion"]>(async (proyecto, texto, prueba) => ({ id: 90, proyecto, texto, propuso: null, hilo: null, guardada: 0, prueba })),
    responderRecuerdo: vi.fn<Puente["responderRecuerdo"]>(async (id, texto) => (texto === null ? null : { ...decision, id: 60 + id, texto, propuso: "Codex", hilo: 1 })),
    quitarDecision: vi.fn<Puente["quitarDecision"]>(async () => {}),
    adjuntos: vi.fn<Puente["adjuntos"]>(async () => datos.adjuntos ?? []),
    elegirParaAdjuntar: vi.fn<Puente["elegirParaAdjuntar"]>(async () => datos.candidatos ?? []),
    adjuntar: vi.fn<Puente["adjuntar"]>(async (_proyecto, cual, _tapar, apagadas) => adjunto(60 + cual, datos.candidatos![cual]!.nombre, { apagadas })),
    adjuntarEnlace: vi.fn<Puente["adjuntarEnlace"]>(async (_proyecto, url, apagadas) => adjunto(70, url, { origen: { tipo: "Enlace", dato: { url } }, apagadas })),
    cambiarAdjunto: vi.fn<Puente["cambiarAdjunto"]>(async (id, fijado, apagadas) => ({ ...datos.adjuntos!.find((a) => a.id === id)!, fijado, apagadas })),
    quitarAdjunto: vi.fn<Puente["quitarAdjunto"]>(async () => {}),
    permisosPendientes: vi.fn<Puente["permisosPendientes"]>(async () => datos.pendientes ?? []),
    contestarPregunta: vi.fn<Puente["contestarPregunta"]>(async () => {}),
    resolverPermiso: vi.fn<Puente["resolverPermiso"]>(async () => {}),
    permitirProgramas: vi.fn<Puente["permitirProgramas"]>(async () => {}),
    permitirSiempre: vi.fn<Puente["permitirSiempre"]>(async (id) => ({ id: 80, proyecto: 1, clase: "Permiso", texto: `de ${id}`, creada: 0 })),
    reglasDePermiso: vi.fn<Puente["reglasDePermiso"]>(async () => datos.reglas ?? []),
    agregarFreno: vi.fn<Puente["agregarFreno"]>(async (proyecto, texto) => ({ id: 81, proyecto, clase: "Freno", texto, creada: 0 })),
    quitarRegla: vi.fn<Puente["quitarRegla"]>(async () => {}),
    banco: vi.fn<Puente["banco"]>(async () => datos.banco ?? "SinCrear"),
    crearBanco: vi.fn<Puente["crearBanco"]>(async () => undefined),
    abrirBanco: vi.fn<Puente["abrirBanco"]>(async () => undefined),
    cerrarBanco: vi.fn<Puente["cerrarBanco"]>(async () => undefined),
    cambiarMaestra: vi.fn<Puente["cambiarMaestra"]>(async () => undefined),
    borrarBanco: vi.fn<Puente["borrarBanco"]>(async () => undefined),
    credenciales: vi.fn<Puente["credenciales"]>(async () => datos.credenciales ?? []),
    guardarCredencial: vi.fn<Puente["guardarCredencial"]>(async ({ id, sitio, usuario, nota }) => ({ id: id ?? "9", sitio, usuario, nota, cambiada: 0 })),
    borrarCredencial: vi.fn<Puente["borrarCredencial"]>(async () => undefined),
    entrarCon: vi.fn<Puente["entrarCon"]>(async () => undefined),
    respaldos: vi.fn<Puente["respaldos"]>(async () => datos.respaldos ?? []),
    respaldar: vi.fn<Puente["respaldar"]>(async () => ({ nombre: "9-pedido.sqlite", cuando: Date.now(), clase: "Pedido", tamano: 2_000_000 })),
    borrarRespaldo: vi.fn<Puente["borrarRespaldo"]>(async () => undefined),
    guardarRespaldoEn: vi.fn<Puente["guardarRespaldoEn"]>(async () => true),
    volverARespaldo: vi.fn<Puente["volverARespaldo"]>(async () => undefined),
    ajustes: vi.fn<Puente["ajustes"]>(async () => datos.ajustes ?? { apariencia: "Sistema", fondo: "Tejido", hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, nube: false }),
    cambiarAjustes: vi.fn<Puente["cambiarAjustes"]>(async () => {}),
    consumo: vi.fn<Puente["consumo"]>(async (filtro, por) => datos.informes?.(filtro, por) ?? informe()),
    exportarConsumo: vi.fn<Puente["exportarConsumo"]>(async () => true),
    buscarConsumoAnterior: vi.fn<Puente["buscarConsumoAnterior"]>(async () => ({ anteriores: [{ ia: "Codex", sesiones: 2, turnos: 9, desde: 0, hasta: 86_400_000, tokens: 12_000 }], saltados: 1, sumados: 0 })),
    sumarConsumoAnterior: vi.fn<Puente["sumarConsumoAnterior"]>(async () => ({ anteriores: [{ ia: "Codex", sesiones: 2, turnos: 9, desde: 0, hasta: 86_400_000, tokens: 12_000 }], saltados: 1, sumados: 9 })),
    quitarConsumoAnterior: vi.fn<Puente["quitarConsumoAnterior"]>(async () => {}),
    consumoEnPausa: vi.fn<Puente["consumoEnPausa"]>(async () => false),
    pausarConsumo: vi.fn<Puente["pausarConsumo"]>(async () => {}),
    borrarConsumo: vi.fn<Puente["borrarConsumo"]>(async () => {}),
    aprendido: vi.fn<Puente["aprendido"]>(async (): Promise<Aprendido> => ({ pausa: false, ajustes: [], por_saber: [], hacen_falta: 30, a_ciegas: [] })),
    responderAjuste: vi.fn<Puente["responderAjuste"]>(async () => {}),
    deshacerAjuste: vi.fn<Puente["deshacerAjuste"]>(async () => {}),
    pausarAprendizaje: vi.fn<Puente["pausarAprendizaje"]>(async () => {}),
    borrarAprendizaje: vi.fn<Puente["borrarAprendizaje"]>(async () => {}),
    escuchar: vi.fn<Puente["escuchar"]>((cb) => {
      oyentes.add(cb);
      return () => void oyentes.delete(cb);
    }),
  } satisfies Puente;
  return { puente, avisar: (a: Aviso) => oyentes.forEach((cb) => cb(a)) };
}
