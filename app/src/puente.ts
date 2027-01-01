// El único archivo que habla con Tauri.
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  AccesoIa,
  SinCuenta,
  Columna,
  Conexion,
  Contenedor,
  EstadoDocker,
  EstadoExtension,
  Extension,
  FichaBase,
  Filas,
  ImagenDocker,
  MedidaDocker,
  OrdenDocker,
  SalidaDocker,
  Tabla,
  Agente,
  AComparar,
  Abierto,
  Adjunto,
  Ajustes,
  Apertura,
  Aprendido,
  Aviso,
  DeLaNube,
  Cambios,
  Candidato,
  Capacidad,
  Conector,
  Cita,
  ClaseDeUso,
  Comparacion,
  Contenido,
  Copia,
  Corrida,
  Comprobado,
  Credencial,
  CuotaDeIa,
  DelProyecto,
  Decision,
  Desglose,
  Deshacible, Encontrado, Vigia, Detalle,
  Eleccion,
  EnCola,
  Recorrida,
  Asomo,
  Captura,
  Cual,
  Fuera,
  Traidas,
  Encadenado,
  EncargoDePipeline,
  ConectorDeCuenta,
  EnTuEquipo,
  Manda,
  Entorno,
  Envio,
  Equipo,
  Estado,
  EstadoBanco,
  Evento,
  Ficha,
  FichaConector,
  Filtro,
  Hallazgo,
  Hilo,
  Ia,
  Informe,
  InformeDeUsos,
  Letra,
  Quedo,
  Receta,
  Recuerdo,
  Issue,
  IssueDetalle,
  Juntada,
  Mapa,
  Modelo,
  Modo,
  Nota,
  Nuevo,
  NuevoPull,
  PaginaDeIa,
  VersionNueva,
  Paquete,
  Pipeline,
  Periodo,
  Por,
  PorGuardar,
  Programa,
  Proteccion,
  Proyecto,
  Prueba,
  Pull,
  PullDetalle,
  Regla,
  ReglaDeReparto,
  Afinado,
  BalancePorNivel,
  EstadoDelBalanceador,
  NivelDeTrabajo,
  OpcionDeBalance,
  PlanDeAfinar,
  Reglas,
  Respaldo,
  Repositorio,
  Restricciones,
  Resultado,
  Salida,
  Sobre,
  Skill,
  Solicitud,
  Suma,
  SumaDeUso,
  Tarea,
  Tamano,
  Tramo,
  Vista,
  EscritorioDeIa,
  VentanaAbierta,
} from "./contratos";
import { comparacionesSimuladas } from "./simulado/comparaciones";
import { agentesSimulados } from "./simulado/agentes";
import { instruccionesSimuladas } from "./simulado/instrucciones";
import { capacidadesSimuladas } from "./simulado/capacidades";
import { simularAislamiento } from "./simulado/aislamiento";
import { agendaSimulada } from "./simulado/agenda";
import { extensionesSimuladas } from "./simulado/extensiones";
import { terminalSimulada } from "./simulado/terminal";
import { githubSimulado } from "./simulado/github";
import { pipelinesSimulados } from "./simulado/pipelines";
import { revisionSimulada } from "./simulado/revision";
import { vistaSimulada } from "./simulado/vista";
import { textos } from "./textos/es";

export type Motor = { ia: Ia; version: string | null; problema: string | null; modelos: Modelo[]; modos: Modo[] };

export interface Puente {
  extensiones(): Promise<EstadoExtension[]>;
  ponerExtension(cual: Extension, encendida: boolean): Promise<void>;
  // Los contenedores. Falla con `ErrorDocker`.
  dockerEstado(): Promise<EstadoDocker>;
  dockerContenedores(): Promise<Contenedor[]>;
  /** Tarda unos dos segundos. */
  dockerMedidas(): Promise<MedidaDocker[]>;
  dockerMover(contenedor: string, orden: OrdenDocker): Promise<void>;
  dockerRegistros(contenedor: string, lineas: number): Promise<string>;
  dockerCorrer(contenedor: string, orden: string): Promise<SalidaDocker>;
  dockerImagenes(): Promise<ImagenDocker[]>;
  dockerQuitarImagen(imagen: string): Promise<void>;
  dockerPrestar(contenedor: string, acceso: AccesoIa): Promise<void>;
  // Las conexiones a bases de datos. Falla con `ErrorBases`.
  basesConexiones(): Promise<Conexion[]>;
  basesGuardar(id: number | null, ficha: FichaBase): Promise<number>;
  basesQuitar(id: number): Promise<void>;
  basesPrestar(id: number, acceso: AccesoIa): Promise<void>;
  /** La contraseña no se guarda en ningún archivo. */
  basesAbrir(id: number, clave: string | null): Promise<void>;
  basesCerrar(id: number): Promise<void>;
  basesEstructura(id: number): Promise<Tabla[]>;
  basesColumnas(id: number, tabla: string): Promise<Columna[]>;
  /** Con `PideConfirmar` no hizo nada: hay que preguntarle a la persona y repetirla con `confirmada`. */
  basesConsultar(id: number, texto: string, confirmada: boolean): Promise<Filas>;
  basesDetener(id: number): Promise<void>;
  basesPerfiles(): Promise<string[]>;
  basesElegirArchivo(): Promise<string | null>;
  proyectos(): Promise<Proyecto[]>;
  elegirCarpeta(): Promise<string | null>;
  /** La carpeta es la última que devolvió `elegirCarpeta`. */
  registrarProyecto(nombre: string, ia: Ia): Promise<Proyecto>;
  /** Suma la última carpeta que devolvió `elegirCarpeta`. */
  agregarRepositorio(proyecto: number): Promise<Proyecto>;
  /** No toca la carpeta. */
  quitarRepositorio(proyecto: number, carpeta: string): Promise<Proyecto>;
  motores(): Promise<Motor[]>;
  hiloPrincipal(proyecto: number): Promise<Hilo>;
  /** El principal y los de copias. */
  hilos(proyecto: number): Promise<Hilo[]>;
  copias(proyecto: number): Promise<Copia[]>;
  /** El hilo de esa copia; lo crea si falta. */
  retomarCopia(proyecto: number, copia: string): Promise<Hilo>;
  abrirHilo(proyecto: number, nuevo: Nuevo): Promise<Abierto>;
  /** Se abre solo cuando acaben los de `despues_de`. */
  encadenarHilo(proyecto: number, nuevo: Nuevo): Promise<Encadenado>;
  encadenados(proyecto: number): Promise<Encadenado[]>;
  /** Sin esperar a los que faltan. */
  abrirEncadenado(id: number): Promise<Abierto>;
  quitarEncadenado(id: number): Promise<void>;
  /** Otro hilo con la conversación y los archivos hasta ese turno. No envía nada. */
  bifurcar(hilo: number, turno: number, titulo: string): Promise<Abierto>;
  /** Lo que se dijo en cualquier proyecto, lo más nuevo primero. */
  buscar(que: string): Promise<Encontrado[]>;
  deshacible(hilo: number): Promise<Deshacible>;
  /** Devuelve los archivos que no se pudieron regresar. */
  deshacer(hilo: number, turno: number): Promise<string[]>;
  rehacer(hilo: number, turno: number): Promise<string[]>;
  /** Abre las partes de la propuesta de ese evento, como las dejó la persona. */
  abrirPropuesta(hilo: number, propuesta: number, partes: Nuevo[]): Promise<Apertura>;
  /** Lo que se le explica de Malacate a la IA del chat principal. */
  manual(proyecto: number): Promise<string>;
  /** Con qué se prepararía una copia, según los archivos del proyecto. */
  sugerirPreparar(proyecto: number): Promise<string | null>;
  /** Quién haría esa tarea ahora. No envía nada. */
  ensayarReparto(proyecto: number, tarea: Tarea, nivel?: NivelDeTrabajo | null): Promise<Eleccion>;
  /** Lo mejor para esa tarea en cada nivel. No envía nada. */
  balance(proyecto: number, tarea: Tarea): Promise<BalancePorNivel[]>;
  estadoDelBalanceador(): Promise<EstadoDelBalanceador>;
  /** `false`: ya se tenía lo más nuevo. */
  actualizarBalanceador(): Promise<boolean>;
  planearAfinacion(proyecto: number, tope: number): Promise<PlanDeAfinar>;
  /** Manda mensajes de verdad a las IAs del proyecto. */
  afinarBalanceador(proyecto: number, tope: number): Promise<Afinado>;
  detenerAfinacion(): Promise<void>;
  borrarAfinaciones(): Promise<void>;
  /** Deja su resumen en el chat del proyecto. */
  terminarHilo(hilo: number): Promise<void>;
  /** Lleva lo de su copia a la carpeta del proyecto. Si choca, no cambia nada. */
  juntarHilo(hilo: number): Promise<Juntada>;
  /** Cambia su nombre; su carpeta y su rama siguen igual. */
  nombrarHilo(hilo: number, nombre: string): Promise<void>;
  archivarHilo(hilo: number): Promise<void>;
  /** Su carpeta va a la papelera. */
  borrarHilo(hilo: number): Promise<void>;
  restaurarHilo(hilo: number): Promise<void>;
  /** Para siempre. Solo desde la papelera. */
  vaciarHilo(hilo: number): Promise<void>;
  /** Los últimos `cuantos` eventos anteriores a `antesDe`, del más viejo al más nuevo. */
  historia(hilo: number, antesDe: number | null, cuantos: number): Promise<Evento[]>;
  cola(hilo: number): Promise<EnCola[]>;
  enviar(hilo: number, envio: Envio): Promise<EnCola>;
  /** PNG, JPEG o WebP, hasta 5 MB. */
  guardarImagen(proyecto: number, datos: Uint8Array): Promise<number>;
  imagen(id: number): Promise<ArrayBuffer>;
  /** La IA cuenta los cambios del hilo. Gasta un mensaje. */
  pedirRecorrido(hilo: number): Promise<EnCola>;
  recorrido(hilo: number): Promise<Recorrida | null>;
  capturas(hilo: number): Promise<Captura[]>;
  deFuera(proyecto: number): Promise<Fuera>;
  asomarse(proyecto: number, cual: Cual): Promise<Asomo>;
  traer(proyecto: number, cuales: Cual[]): Promise<Traidas>;
  /** La copiada en el sistema. Vacía: no hay. */
  imagenCopiada(): Promise<ArrayBuffer>;
  retirar(mensaje: number): Promise<void>;
  detener(hilo: number): Promise<void>;
  /** Con `ia`, continúa esa; `null`, la que toque. */
  continuar(hilo: number, ia: Ia | null): Promise<void>;
  entorno(hilo: number): Promise<Entorno>;
  /** La primera vez tarda un poco. */
  equipo(): Promise<Equipo>;
  // Lo que empieza solo. Falla con `ErrorAgenda`.
  /** De todos los proyectos. */
  agenda(): Promise<Cita[]>;
  /** Los pull requests encargados a un hilo, de todos los proyectos. */
  vigias(): Promise<Vigia[]>;
  encargarPull(proyecto: number, hilo: number, numero: number): Promise<Vigia>;
  soltarPull(hilo: number): Promise<void>;
  crearCita(proyecto: number, programa: Programa): Promise<Cita>;
  cambiarCita(id: number, programa: Programa): Promise<Cita>;
  encenderCita(id: number, encendida: boolean): Promise<Cita>;
  quitarCita(id: number): Promise<void>;
  /** Una vez más, sin mover sus horas. */
  empezarCita(id: number): Promise<Cita>;
  // La consola de la persona en un hilo. Falla con `ErrorTerminal`.
  abrirTerminal(hilo: number, tamano: Tamano): Promise<void>;
  /** Lo que siga a `desde`; si no hay nada nuevo, espera unos segundos. */
  leerTerminal(hilo: number, desde: number): Promise<Tramo>;
  escribirTerminal(hilo: number, texto: string): Promise<void>;
  ajustarTerminal(hilo: number, tamano: Tamano): Promise<void>;
  cerrarTerminal(hilo: number): Promise<void>;

  /** Lo que quedó de «Mandar a la nube», que ya no está. `null`: nada que contar. */
  deLaNube(): Promise<DeLaNube | null>;
  /** Abre ese trabajo en la página de su IA. */
  verEnLaNube(id: number): Promise<void>;
  /** No se vuelve a contar. */
  nubeLeida(): Promise<void>;
  /** La persona tiene el hilo a la vista. */
  visto(hilo: number): Promise<void>;
  cambios(hilo: number, periodo: Periodo): Promise<Cambios>;
  /** `antes`: cómo se llamaba, si se movió. */
  detalle(hilo: number, periodo: Periodo, ruta: string, antes: string | null): Promise<Detalle>;
  /** Los de su carpeta. `null`: sin repositorio no se listan. */
  archivos(hilo: number): Promise<string[] | null>;
  archivo(hilo: number, ruta: string): Promise<Detalle>;
  /** Uno por repositorio del proyecto. */
  mapa(proyecto: number): Promise<Mapa[]>;
  /** Las que faltan por enviar. */
  notas(hilo: number): Promise<Nota[]>;
  anotar(hilo: number, sobre: Sobre, texto: string): Promise<Nota>;
  cambiarNota(id: number, texto: string): Promise<Nota>;
  quitarNota(id: number): Promise<void>;
  /** Todas en un mensaje, después del texto de `envio`, que puede ir vacío. */
  enviarNotas(hilo: number, envio: Envio): Promise<EnCola>;
  /** Abre dos hilos ciegos. Cuesta dos trabajos. */
  comparar(proyecto: number, que: AComparar): Promise<Comparacion>;
  /** Las que faltan por elegir. */
  comparaciones(proyecto: number): Promise<Comparacion[]>;
  /** Una, también ya elegida. */
  unaComparacion(id: number): Promise<Comparacion>;
  detalleComparado(id: number, letra: Letra, archivo: number): Promise<Detalle>;
  detenerComparacion(id: number): Promise<void>;
  seguirComparacion(id: number): Promise<void>;
  /** Dice quién era quién. */
  elegirComparada(id: number, eleccion: Quedo): Promise<Comparacion>;
  // GitHub: leer sale a internet; `repositorio`, uno del proyecto o `null` para el principal; lo que escribe allá ya lo confirmó la persona. Falla con `ErrorGitHub`.
  githubRepositorio(proyecto: number, repositorio: string | null): Promise<Repositorio>;
  githubPulls(proyecto: number, repositorio: string | null): Promise<Pull[]>;
  githubPull(proyecto: number, repositorio: string | null, numero: number): Promise<PullDetalle>;
  githubIssues(proyecto: number, repositorio: string | null): Promise<Issue[]>;
  githubIssue(proyecto: number, repositorio: string | null, numero: number): Promise<IssueDetalle>;
  /** Todo lo que saldría de la copia de ese hilo. No publica nada. */
  githubSalida(hilo: number): Promise<Salida>;
  /** En Git, en este equipo. */
  githubGuardar(hilo: number, titulo: string): Promise<void>;
  /** `commit`: el que se vio. Devuelve el número del pull request, si hay. */
  githubPublicar(hilo: number, commit: string, nuevo: NuevoPull | null): Promise<number | null>;
  githubComentar(proyecto: number, repositorio: string | null, numero: number, texto: string): Promise<void>;
  githubPedirRevision(proyecto: number, repositorio: string | null, numero: number, quien: string): Promise<void>;
  githubUnir(proyecto: number, repositorio: string | null, numero: number, commit: string): Promise<void>;
  /** En el navegador de la persona. */
  githubAbrir(proyecto: number, repositorio: string | null, numero: number | null): Promise<void>;
  /** Puertos de este equipo donde ya contesta algo. */
  vistaServidores(): Promise<number[]>;
  /** En una ventana aparte. Solo páginas de este equipo. Falla con `ErrorNavegador`. */
  vistaAbrir(direccion: string): Promise<Vista>;
  vistaSenalar(senalar: boolean): Promise<void>;
  /** Lo señalado se entrega una sola vez. */
  vistaLeer(): Promise<Vista>;
  /** Cómo se veía lo que se acaba de señalar, ya guardado. `null`: no hay. */
  vistaFoto(proyecto: number): Promise<number | null>;
  vistaRecargar(): Promise<void>;
  vistaCerrar(): Promise<void>;
  /** La página que usa la IA de ese hilo. `null`: ninguna. */
  paginaDeIa(hilo: number): Promise<PaginaDeIa | null>;
  tomarPagina(hilo: number, tomada: boolean): Promise<void>;
  cerrarPagina(hilo: number): Promise<void>;
  /** Las de otras apps que se pueden prestar a una IA. */
  ventanasAbiertas(): Promise<VentanaAbierta[]>;
  /** Contesta la solicitud: esa IA puede ver y usar esa ventana. */
  prestarVentana(solicitud: number, ventana: number): Promise<void>;
  escritorioDeIa(hilo: number): Promise<EscritorioDeIa | null>;
  recorteDeIa(hilo: number): Promise<ArrayBuffer>;
  tomarEscritorio(hilo: number, tomada: boolean): Promise<void>;
  quitarVentana(hilo: number): Promise<void>;
  /** Los archivos que hicieron las IAs y siguen ahí, del más nuevo al más viejo. */
  resultados(proyecto: number): Promise<Resultado[]>;
  /** `null`: la IA no ha informado cuánto ocupa. */
  desglose(hilo: number, ia: Ia): Promise<Desglose | null>;
  liberar(hilo: number, ia: Ia): Promise<void>;
  cuotas(): Promise<CuotaDeIa[]>;
  actualizarCuotas(): Promise<void>;
  cambiarReglas(proyecto: number, reglas: Reglas): Promise<Proyecto>;
  paquete(id: number): Promise<Paquete>;
  decisiones(proyecto: number): Promise<Decision[]>;
  guardarDecision(proyecto: number, texto: string): Promise<Decision>;
  cambiarDecision(id: number, texto: string): Promise<Decision>;
  quitarDecision(id: number): Promise<void>;
  /** Lo que las IAs proponen y espera un sí. */
  recuerdos(proyecto: number): Promise<Recuerdo[]>;
  /** Con texto se guarda así; con `null` se descarta. */
  /** La que dejó una comparación. Con una propuesta, la responde. */
  guardarLeccion(proyecto: number, texto: string, prueba: Prueba, propuesta: number | null): Promise<Decision>;
  responderRecuerdo(id: number, guardar: string | null): Promise<Decision | null>;
  /** Un proyecto que nunca los tuvo empieza con los de fábrica. */
  pipelines(proyecto: number): Promise<Pipeline[]>;
  crearPipeline(proyecto: number, receta: Receta): Promise<Pipeline>;
  cambiarPipeline(id: number, receta: Receta): Promise<Pipeline>;
  quitarPipeline(id: number): Promise<void>;
  /** De la más nueva a la más vieja. */
  corridas(proyecto: number): Promise<Corrida[]>;
  iniciarCorrida(pipeline: number, encargo: EncargoDePipeline): Promise<Corrida>;
  /** `huella`: la de la parada que se está viendo. */
  aprobarCorrida(id: number, huella: string): Promise<Corrida>;
  corregirCorrida(id: number, nota: string): Promise<Corrida>;
  repetirCorrida(id: number): Promise<Corrida>;
  saltarPaso(id: number): Promise<Corrida>;
  detenerCorrida(id: number): Promise<void>;
  /** No se puede retomar. No borra nada. */
  dejarCorrida(id: number): Promise<Corrida>;
  /** Un proyecto que nunca los tuvo empieza con los de fábrica. */
  agentes(proyecto: number): Promise<Agente[]>;
  crearAgente(proyecto: number, ficha: Ficha): Promise<Agente>;
  cambiarAgente(id: number, ficha: Ficha): Promise<Agente>;
  encenderAgente(id: number, encendido: boolean): Promise<Agente>;
  quitarAgente(id: number): Promise<void>;
  /** Los que el proyecto trae para las IAs y lo que dicen. No gasta. */
  archivosDeIa(proyecto: number): Promise<DelProyecto>;
  /** Gasta un mensaje de esa IA. Contesta cuando acaba. */
  interpretarArchivos(proyecto: number, ia: Ia): Promise<void>;
  detenerInterpretar(proyecto: number): Promise<void>;
  /** `false`: vuelve a preguntar. */
  noInterpretar(proyecto: number, no: boolean): Promise<void>;
  encenderPropuesta(id: number, encendida: boolean): Promise<void>;
  /** Si las IAs cargan esos archivos completos o reciben solo lo encendido. */
  mandarArchivos(proyecto: number, manda: Manda): Promise<void>;
  /** Con quiénes los usan en ese proyecto. */
  conectores(proyecto: number): Promise<Conector[]>;
  /** Nace apagado. */
  crearConector(proyecto: number, ficha: FichaConector, ias: Ia[]): Promise<number>;
  cambiarConector(id: number, ficha: FichaConector): Promise<void>;
  /** `visto`: la ficha que se tiene delante. Lo abre una vez y puede tardar. */
  encenderConector(proyecto: number, id: number, visto: FichaConector): Promise<void>;
  apagarConector(id: number): Promise<void>;
  skills(proyecto: number): Promise<Skill[]>;
  /** Abre el diálogo del sistema. `null`: la persona lo cerró. */
  elegirSkill(proyecto: number, ias: Ia[]): Promise<number | null>;
  /** Una de las que devolvió `enTuEquipo`. */
  sumarHallada(proyecto: number, ia: Ia, nombre: string, ias: Ia[]): Promise<number>;
  quitarCapacidad(cual: Capacidad): Promise<void>;
  repartirCapacidad(proyecto: number, cual: Capacidad, ias: Ia[]): Promise<void>;
  /** Lee la configuración de cada IA. No guarda nada. */
  enTuEquipo(proyecto: number): Promise<EnTuEquipo[]>;
  /** Uno de los agentes que devolvió `enTuEquipo`. */
  traerAgente(proyecto: number, ia: Ia, nombre: string): Promise<void>;
  /** Los que ya se buscaron en la cuenta de cada IA. */
  deCuenta(proyecto: number): Promise<ConectorDeCuenta[]>;
  /** Les pregunta a los programas de todas las IAs, sin gastar. Devuelve de cuáles no se pudo saber. */
  buscarDeCuenta(): Promise<[Ia, SinCuenta][]>;
  usarDeCuenta(proyecto: number, ia: Ia, id: string, si: boolean): Promise<void>;
  adjuntos(proyecto: number): Promise<Adjunto[]>;
  /** Abre el diálogo del sistema. Vacío: la persona lo cerró. */
  elegirParaAdjuntar(carpeta: boolean): Promise<Candidato[]>;
  /** `cual` es el lugar en lo último que devolvió `elegirParaAdjuntar`. */
  adjuntar(proyecto: number, cual: number, tapar: boolean, apagadas: Ia[]): Promise<Adjunto>;
  adjuntarEnlace(proyecto: number, url: string, apagadas: Ia[]): Promise<Adjunto>;
  cambiarAdjunto(id: number, fijado: boolean, apagadas: Ia[]): Promise<Adjunto>;
  quitarAdjunto(id: number): Promise<void>;
  permisosPendientes(): Promise<Solicitud[]>;
  resolverPermiso(id: number, permitir: boolean): Promise<void>;
  /** Una lista por pregunta: lo elegido o lo escrito. */
  contestarPregunta(id: number, respuestas: string[][]): Promise<void>;
  /** Lo permite y guarda la regla para el proyecto. */
  permitirSiempre(id: number): Promise<Regla>;
  /** Deja correr esos programas en su hilo hasta cerrar la app. */
  permitirProgramas(id: number): Promise<void>;
  reglasDePermiso(proyecto: number): Promise<Regla[]>;
  agregarFreno(proyecto: number, texto: string): Promise<Regla>;
  quitarRegla(id: number): Promise<void>;
  ajustes(): Promise<Ajustes>;
  cambiarAjustes(ajustes: Ajustes): Promise<void>;
  versionInstalada(): Promise<string>;
  /** `null`: no hay una más nueva. */
  buscarVersion(): Promise<VersionNueva | null>;
  /** `false`: la persona eligió seguir. */
  actualizar(): Promise<boolean>;
  /** Mirarlo no cuenta como usarlo. */
  banco(): Promise<EstadoBanco>;
  crearBanco(maestra: string): Promise<void>;
  abrirBanco(maestra: string): Promise<void>;
  cerrarBanco(): Promise<void>;
  cambiarMaestra(vieja: string, nueva: string): Promise<void>;
  borrarBanco(): Promise<void>;
  /** Nunca traen la contraseña. */
  /** Hasta dónde alcanza lo que corre en ese proyecto. */
  aislamiento(proyecto: number): Promise<Proteccion>;
  cambiarAislamiento(proyecto: number, restricciones: Restricciones): Promise<Proteccion>;
  /** Intenta saltárselo de verdad, con una clave de mentira. */
  comprobarAislamiento(proyecto: number): Promise<Comprobado[]>;
  archivosTapados(proyecto: number): Promise<string[]>;
  /** Los argumentos de Docker, con las claves de la última carpeta que devolvió `elegirCarpeta`. */
  contenedorDeAws(region: string): Promise<string[]>;
  credenciales(): Promise<Credencial[]>;
  guardarCredencial(una: PorGuardar): Promise<Credencial>;
  borrarCredencial(id: string): Promise<void>;
  /** Permite esa solicitud de entrar, con esa credencial. */
  entrarCon(solicitud: number, credencial: string): Promise<void>;
  /** Del más nuevo al más viejo. */
  respaldos(): Promise<Respaldo[]>;
  respaldar(): Promise<Respaldo>;
  borrarRespaldo(nombre: string): Promise<void>;
  /** `false`: la persona cerró el diálogo. */
  guardarRespaldoEn(nombre: string): Promise<boolean>;
  /** Cierra Malacate y la vuelve a abrir. */
  volverARespaldo(nombre: string): Promise<void>;
  consumo(filtro: Filtro, por: Por): Promise<Informe>;
  usos(filtro: Filtro): Promise<InformeDeUsos>;
  /** `false`: la persona cerró el diálogo. */
  exportarConsumo(filtro: Filtro): Promise<boolean>;
  /** Lee los números de los registros de las IAs. No guarda nada. */
  buscarConsumoAnterior(proyecto: number): Promise<Hallazgo>;
  sumarConsumoAnterior(proyecto: number): Promise<Hallazgo>;
  quitarConsumoAnterior(proyecto: number): Promise<void>;
  consumoEnPausa(proyecto: number): Promise<boolean>;
  pausarConsumo(proyecto: number, pausa: boolean): Promise<void>;
  /** Para siempre. `null`: el de todos los proyectos. */
  borrarConsumo(proyecto: number | null): Promise<void>;
  aprendido(proyecto: number): Promise<Aprendido>;
  /** Con un no, no se vuelve a preguntar. */
  responderAjuste(ajuste: number, si: boolean): Promise<void>;
  deshacerAjuste(ajuste: number): Promise<void>;
  pausarAprendizaje(proyecto: number, pausa: boolean): Promise<void>;
  /** Para siempre; la pausa se conserva. */
  borrarAprendizaje(proyecto: number): Promise<void>;
  /** Devuelve la función que deja de escuchar. */
  escuchar(cb: (aviso: Aviso) => void): () => void;
}

// Nada se pide hasta que la ventana escucha: un aviso entre medias se perdería.
let escuchando: Promise<unknown> = Promise.resolve();
const pedir = <T>(comando: string, datos?: Record<string, unknown>) => escuchando.then(() => invoke<T>(comando, datos));

export const puenteTauri: Puente = {
  proyectos: () => pedir("proyectos"),
  elegirCarpeta: () => pedir("elegir_carpeta"),
  registrarProyecto: (nombre, ia) => pedir("registrar_proyecto", { nombre, ia }),
  agregarRepositorio: (proyecto) => pedir("agregar_repositorio", { proyecto }),
  quitarRepositorio: (proyecto, carpeta) => pedir("quitar_repositorio", { proyecto, carpeta }),
  comparar: (proyecto, que) => pedir("comparar", { proyecto, que }),
  comparaciones: (proyecto) => pedir("comparaciones", { proyecto }),
  unaComparacion: (id) => pedir("una_comparacion", { id }),
  detalleComparado: (id, letra, archivo) => pedir("detalle_comparado", { id, letra, archivo }),
  detenerComparacion: (id) => pedir("detener_comparacion", { id }),
  seguirComparacion: (id) => pedir("seguir_comparacion", { id }),
  elegirComparada: (id, eleccion) => pedir("elegir_comparada", { id, eleccion }),
  motores: () => pedir("motores"),
  hiloPrincipal: (proyecto) => pedir("hilo_principal", { proyecto }),
  hilos: (proyecto) => pedir("hilos", { proyecto }),
  copias: (proyecto) => pedir("copias", { proyecto }),
  retomarCopia: (proyecto, copia) => pedir("retomar_copia", { proyecto, copia }),
  abrirHilo: (proyecto, nuevo) => pedir("abrir_hilo", { proyecto, nuevo }),
  encadenarHilo: (proyecto, nuevo) => pedir("encadenar_hilo", { proyecto, nuevo }),
  encadenados: (proyecto) => pedir("encadenados", { proyecto }),
  abrirEncadenado: (id) => pedir("abrir_encadenado", { id }),
  quitarEncadenado: (id) => pedir("quitar_encadenado", { id }),
  bifurcar: (hilo, turno, titulo) => pedir("bifurcar", { hilo, turno, titulo }),
  buscar: (que) => pedir("buscar", { que }),
  deshacible: (hilo) => pedir("deshacible", { hilo }),
  deshacer: (hilo, turno) => pedir("deshacer", { hilo, turno }),
  rehacer: (hilo, turno) => pedir("rehacer", { hilo, turno }),
  manual: (proyecto) => pedir("manual", { proyecto }),
  sugerirPreparar: (proyecto) => pedir("sugerir_preparar", { proyecto }),
  abrirPropuesta: (hilo, propuesta, partes) => pedir("abrir_propuesta", { hilo, propuesta, partes }),
  ensayarReparto: (proyecto, tarea, nivel = null) => pedir("ensayar_reparto", { proyecto, tarea, nivel }),
  balance: (proyecto, tarea) => pedir("balance", { proyecto, tarea }),
  estadoDelBalanceador: () => pedir("estado_del_balanceador"),
  actualizarBalanceador: () => pedir("actualizar_balanceador"),
  planearAfinacion: (proyecto, tope) => pedir("planear_afinacion", { proyecto, tope }),
  afinarBalanceador: (proyecto, tope) => pedir("afinar_balanceador", { proyecto, tope }),
  detenerAfinacion: () => pedir("detener_afinacion"),
  borrarAfinaciones: () => pedir("borrar_afinaciones"),
  juntarHilo: (hilo) => pedir("juntar_hilo", { hilo }),
  terminarHilo: (hilo) => pedir("terminar_hilo", { hilo }),
  nombrarHilo: (hilo, nombre) => pedir("nombrar_hilo", { hilo, nombre }),
  archivarHilo: (hilo) => pedir("archivar_hilo", { hilo }),
  borrarHilo: (hilo) => pedir("borrar_hilo", { hilo }),
  restaurarHilo: (hilo) => pedir("restaurar_hilo", { hilo }),
  vaciarHilo: (hilo) => pedir("vaciar_hilo", { hilo }),
  historia: (hilo, antesDe, cuantos) => pedir("historia", { hilo, antesDe, cuantos }),
  cola: (hilo) => pedir("cola", { hilo }),
  enviar: (hilo, envio) => pedir("enviar", { hilo, envio }),
  guardarImagen: (proyecto, datos) => invoke("guardar_imagen", datos, { headers: { proyecto: String(proyecto) } }),
  imagen: (id) => pedir("imagen", { id }),
  pedirRecorrido: (hilo) => pedir("pedir_recorrido", { hilo }),
  recorrido: (hilo) => pedir("recorrido", { hilo }),
  capturas: (hilo) => pedir("capturas", { hilo }),
  deFuera: (proyecto) => pedir("de_fuera", { proyecto }),
  asomarse: (proyecto, cual) => pedir("asomarse", { proyecto, cual }),
  traer: (proyecto, cuales) => pedir("traer_conversaciones", { proyecto, cuales }),
  imagenCopiada: () => pedir("imagen_copiada"),
  retirar: (mensaje) => pedir("retirar", { mensaje }),
  detener: (hilo) => pedir("detener", { hilo }),
  continuar: (hilo, ia) => pedir("continuar", { hilo, ia }),
  entorno: (hilo) => pedir("entorno", { hilo }),
  equipo: () => pedir("equipo"),
  agenda: () => pedir("agenda"),
  vigias: () => pedir("vigias"),
  encargarPull: (proyecto, hilo, numero) => pedir("encargar_pull", { proyecto, hilo, numero }),
  soltarPull: (hilo) => pedir("soltar_pull", { hilo }),
  crearCita: (proyecto, programa) => pedir("crear_cita", { proyecto, programa }),
  cambiarCita: (id, programa) => pedir("cambiar_cita", { id, programa }),
  encenderCita: (id, encendida) => pedir("encender_cita", { id, encendida }),
  quitarCita: (id) => pedir("quitar_cita", { id }),
  empezarCita: (id) => pedir("empezar_cita", { id }),
  abrirTerminal: (hilo, tamano) => pedir("abrir_terminal", { hilo, tamano }),
  leerTerminal: (hilo, desde) => pedir("leer_terminal", { hilo, desde }),
  escribirTerminal: (hilo, texto) => pedir("escribir_terminal", { hilo, texto }),
  ajustarTerminal: (hilo, tamano) => pedir("ajustar_terminal", { hilo, tamano }),
  cerrarTerminal: (hilo) => pedir("cerrar_terminal", { hilo }),
  extensiones: () => pedir("extensiones"),
  ponerExtension: (cual, encendida) => pedir("poner_extension", { cual, encendida }),
  dockerEstado: () => pedir("docker_estado"),
  dockerContenedores: () => pedir("docker_contenedores"),
  dockerMedidas: () => pedir("docker_medidas"),
  dockerMover: (contenedor, orden) => pedir("docker_mover", { contenedor, orden }),
  dockerRegistros: (contenedor, lineas) => pedir("docker_registros", { contenedor, lineas }),
  dockerCorrer: (contenedor, orden) => pedir("docker_correr", { contenedor, orden }),
  dockerImagenes: () => pedir("docker_imagenes"),
  dockerQuitarImagen: (imagen) => pedir("docker_quitar_imagen", { imagen }),
  dockerPrestar: (contenedor, acceso) => pedir("docker_prestar", { contenedor, acceso }),
  basesConexiones: () => pedir("bases_conexiones"),
  basesGuardar: (id, ficha) => pedir("bases_guardar", { id, ficha }),
  basesQuitar: (id) => pedir("bases_quitar", { id }),
  basesPrestar: (id, acceso) => pedir("bases_prestar", { id, acceso }),
  basesAbrir: (id, clave) => pedir("bases_abrir", { id, clave }),
  basesCerrar: (id) => pedir("bases_cerrar", { id }),
  basesEstructura: (id) => pedir("bases_estructura", { id }),
  basesColumnas: (id, tabla) => pedir("bases_columnas", { id, tabla }),
  basesConsultar: (id, texto, confirmada) => pedir("bases_consultar", { id, texto, confirmada }),
  basesDetener: (id) => pedir("bases_detener", { id }),
  basesPerfiles: () => pedir("bases_perfiles"),
  basesElegirArchivo: () => pedir("bases_elegir_archivo"),
  deLaNube: () => pedir("de_la_nube"),
  verEnLaNube: (id) => pedir("ver_en_la_nube", { id }),
  nubeLeida: () => pedir("nube_leida"),
  visto: (hilo) => pedir("visto", { hilo }),
  cambios: (hilo, periodo) => pedir("cambios", { hilo, periodo }),
  detalle: (hilo, periodo, ruta, antes) => pedir("detalle", { hilo, periodo, ruta, antes }),
  archivos: (hilo) => pedir("archivos", { hilo }),
  archivo: (hilo, ruta) => pedir("archivo", { hilo, ruta }),
  mapa: (proyecto) => pedir("mapa", { proyecto }),
  notas: (hilo) => pedir("notas", { hilo }),
  anotar: (hilo, sobre, texto) => pedir("anotar", { hilo, sobre, texto }),
  cambiarNota: (id, texto) => pedir("cambiar_nota", { id, texto }),
  quitarNota: (id) => pedir("quitar_nota", { id }),
  enviarNotas: (hilo, envio) => pedir("enviar_notas", { hilo, envio }),
  githubRepositorio: (proyecto, repositorio) => pedir("github_repositorio", { proyecto, repositorio }),
  githubPulls: (proyecto, repositorio) => pedir("github_pulls", { proyecto, repositorio }),
  githubPull: (proyecto, repositorio, numero) => pedir("github_pull", { proyecto, repositorio, numero }),
  githubIssues: (proyecto, repositorio) => pedir("github_issues", { proyecto, repositorio }),
  githubIssue: (proyecto, repositorio, numero) => pedir("github_issue", { proyecto, repositorio, numero }),
  githubSalida: (hilo) => pedir("github_salida", { hilo }),
  githubGuardar: (hilo, titulo) => pedir("github_guardar", { hilo, titulo }),
  githubPublicar: (hilo, commit, nuevo) => pedir("github_publicar", { hilo, commit, nuevo }),
  githubComentar: (proyecto, repositorio, numero, texto) => pedir("github_comentar", { proyecto, repositorio, numero, texto }),
  githubPedirRevision: (proyecto, repositorio, numero, quien) => pedir("github_pedir_revision", { proyecto, repositorio, numero, quien }),
  githubUnir: (proyecto, repositorio, numero, commit) => pedir("github_unir", { proyecto, repositorio, numero, commit }),
  githubAbrir: (proyecto, repositorio, numero) => pedir("github_abrir", { proyecto, repositorio, numero }),
  vistaServidores: () => pedir("vista_servidores"),
  vistaAbrir: (direccion) => pedir("vista_abrir", { direccion }),
  vistaSenalar: (senalar) => pedir("vista_senalar", { senalar }),
  vistaLeer: () => pedir("vista_leer"),
  vistaFoto: (proyecto) => pedir("vista_foto", { proyecto }),
  vistaRecargar: () => pedir("vista_recargar"),
  vistaCerrar: () => pedir("vista_cerrar"),
  paginaDeIa: (hilo) => pedir("pagina_de_ia", { hilo }),
  tomarPagina: (hilo, tomada) => pedir("tomar_pagina", { hilo, tomada }),
  cerrarPagina: (hilo) => pedir("cerrar_pagina", { hilo }),
  ventanasAbiertas: () => pedir("ventanas_abiertas"),
  prestarVentana: (solicitud, ventana) => pedir("prestar_ventana", { solicitud, ventana }),
  escritorioDeIa: (hilo) => pedir("escritorio_de_ia", { hilo }),
  recorteDeIa: (hilo) => pedir("recorte_de_ia", { hilo }),
  tomarEscritorio: (hilo, tomada) => pedir("tomar_escritorio", { hilo, tomada }),
  quitarVentana: (hilo) => pedir("quitar_ventana", { hilo }),
  resultados: (proyecto) => pedir("resultados", { proyecto }),
  desglose: (hilo, ia) => pedir("desglose", { hilo, ia }),
  liberar: (hilo, ia) => pedir("liberar", { hilo, ia }),
  cuotas: () => pedir("cuotas"),
  actualizarCuotas: () => pedir("actualizar_cuotas"),
  cambiarReglas: (proyecto, reglas) => pedir("cambiar_reglas", { proyecto, reglas }),
  paquete: (id) => pedir("paquete", { id }),
  decisiones: (proyecto) => pedir("decisiones", { proyecto }),
  guardarDecision: (proyecto, texto) => pedir("guardar_decision", { proyecto, texto }),
  cambiarDecision: (id, texto) => pedir("cambiar_decision", { id, texto }),
  quitarDecision: (id) => pedir("quitar_decision", { id }),
  recuerdos: (proyecto) => pedir("recuerdos", { proyecto }),
  guardarLeccion: (proyecto, texto, prueba, propuesta) => pedir("guardar_leccion", { proyecto, texto, prueba, propuesta }),
  responderRecuerdo: (id, guardar) => pedir("responder_recuerdo", { id, guardar }),
  pipelines: (proyecto) => pedir("pipelines", { proyecto }),
  crearPipeline: (proyecto, receta) => pedir("crear_pipeline", { proyecto, receta }),
  cambiarPipeline: (id, receta) => pedir("cambiar_pipeline", { id, receta }),
  quitarPipeline: (id) => pedir("quitar_pipeline", { id }),
  corridas: (proyecto) => pedir("corridas", { proyecto }),
  iniciarCorrida: (pipeline, encargo) => pedir("iniciar_corrida", { pipeline, encargo }),
  aprobarCorrida: (id, huella) => pedir("aprobar_corrida", { id, huella }),
  corregirCorrida: (id, nota) => pedir("corregir_corrida", { id, nota }),
  repetirCorrida: (id) => pedir("repetir_corrida", { id }),
  saltarPaso: (id) => pedir("saltar_paso", { id }),
  detenerCorrida: (id) => pedir("detener_corrida", { id }),
  dejarCorrida: (id) => pedir("dejar_corrida", { id }),
  agentes: (proyecto) => pedir("agentes", { proyecto }),
  crearAgente: (proyecto, ficha) => pedir("crear_agente", { proyecto, ficha }),
  cambiarAgente: (id, ficha) => pedir("cambiar_agente", { id, ficha }),
  encenderAgente: (id, encendido) => pedir("encender_agente", { id, encendido }),
  quitarAgente: (id) => pedir("quitar_agente", { id }),
  archivosDeIa: (proyecto) => pedir("archivos_de_ia", { proyecto }),
  interpretarArchivos: (proyecto, ia) => pedir("interpretar_archivos", { proyecto, ia }),
  detenerInterpretar: (proyecto) => pedir("detener_interpretar", { proyecto }),
  noInterpretar: (proyecto, no) => pedir("no_interpretar", { proyecto, no }),
  encenderPropuesta: (id, encendida) => pedir("encender_propuesta", { id, encendida }),
  mandarArchivos: (proyecto, manda) => pedir("mandar_archivos", { proyecto, manda }),
  conectores: (proyecto) => pedir("conectores", { proyecto }),
  crearConector: (proyecto, ficha, ias) => pedir("crear_conector", { proyecto, ficha, ias }),
  cambiarConector: (id, ficha) => pedir("cambiar_conector", { id, ficha }),
  encenderConector: (proyecto, id, visto) => pedir("encender_conector", { proyecto, id, visto }),
  apagarConector: (id) => pedir("apagar_conector", { id }),
  skills: (proyecto) => pedir("skills", { proyecto }),
  elegirSkill: (proyecto, ias) => pedir("elegir_skill", { proyecto, ias }),
  sumarHallada: (proyecto, ia, nombre, ias) => pedir("sumar_hallada", { proyecto, ia, nombre, ias }),
  quitarCapacidad: (cual) => pedir("quitar_capacidad", { cual }),
  repartirCapacidad: (proyecto, cual, ias) => pedir("repartir_capacidad", { proyecto, cual, ias }),
  enTuEquipo: (proyecto) => pedir("en_tu_equipo", { proyecto }),
  traerAgente: (proyecto, ia, nombre) => pedir("traer_agente", { proyecto, ia, nombre }),
  deCuenta: (proyecto) => pedir("de_cuenta", { proyecto }),
  buscarDeCuenta: () => pedir("buscar_de_cuenta"),
  usarDeCuenta: (proyecto, ia, id, si) => pedir("usar_de_cuenta", { proyecto, ia, id, si }),
  adjuntos: (proyecto) => pedir("adjuntos", { proyecto }),
  elegirParaAdjuntar: (carpeta) => pedir("elegir_para_adjuntar", { carpeta }),
  adjuntar: (proyecto, cual, tapar, apagadas) => pedir("adjuntar", { proyecto, cual, tapar, apagadas }),
  adjuntarEnlace: (proyecto, url, apagadas) => pedir("adjuntar_enlace", { proyecto, url, apagadas }),
  cambiarAdjunto: (id, fijado, apagadas) => pedir("cambiar_adjunto", { id, fijado, apagadas }),
  quitarAdjunto: (id) => pedir("quitar_adjunto", { id }),
  permisosPendientes: () => pedir("permisos_pendientes"),
  resolverPermiso: (id, permitir) => pedir("resolver_permiso", { id, permitir }),
  contestarPregunta: (id, respuestas) => pedir("contestar_pregunta", { id, respuestas }),
  permitirSiempre: (id) => pedir("permitir_siempre", { id }),
  permitirProgramas: (id) => pedir("permitir_programas", { id }),
  reglasDePermiso: (proyecto) => pedir("reglas_de_permiso", { proyecto }),
  agregarFreno: (proyecto, texto) => pedir("agregar_freno", { proyecto, texto }),
  quitarRegla: (id) => pedir("quitar_regla", { id }),
  ajustes: () => pedir("ajustes"),
  cambiarAjustes: (ajustes) => pedir("cambiar_ajustes", { ajustes }),
  versionInstalada: () => pedir("version_instalada"),
  buscarVersion: () => pedir("buscar_version"),
  actualizar: () => pedir("actualizar"),
  banco: () => pedir("banco"),
  crearBanco: (maestra) => pedir("crear_banco", { maestra }),
  abrirBanco: (maestra) => pedir("abrir_banco", { maestra }),
  cerrarBanco: () => pedir("cerrar_banco"),
  cambiarMaestra: (vieja, nueva) => pedir("cambiar_maestra", { vieja, nueva }),
  borrarBanco: () => pedir("borrar_banco"),
  aislamiento: (proyecto) => pedir("aislamiento", { proyecto }),
  cambiarAislamiento: (proyecto, restricciones) => pedir("cambiar_aislamiento", { proyecto, restricciones }),
  comprobarAislamiento: (proyecto) => pedir("comprobar_aislamiento", { proyecto }),
  archivosTapados: (proyecto) => pedir("archivos_tapados", { proyecto }),
  contenedorDeAws: (region) => pedir("contenedor_de_aws", { region }),
  credenciales: () => pedir("credenciales"),
  guardarCredencial: (una) => pedir("guardar_credencial", { una }),
  borrarCredencial: (id) => pedir("borrar_credencial", { id }),
  entrarCon: (solicitud, credencial) => pedir("entrar_con", { solicitud, credencial }),
  respaldos: () => pedir("respaldos"),
  respaldar: () => pedir("respaldar"),
  borrarRespaldo: (nombre) => pedir("borrar_respaldo", { nombre }),
  guardarRespaldoEn: (nombre) => pedir("guardar_respaldo_en", { nombre }),
  volverARespaldo: (nombre) => pedir("volver_a_respaldo", { nombre }),
  consumo: (filtro, por) => pedir("consumo", { filtro, por }),
  usos: (filtro) => pedir("usos", { filtro }),
  exportarConsumo: (filtro) => pedir("exportar_consumo", { filtro }),
  buscarConsumoAnterior: (proyecto) => pedir("buscar_consumo_anterior", { proyecto }),
  sumarConsumoAnterior: (proyecto) => pedir("sumar_consumo_anterior", { proyecto }),
  quitarConsumoAnterior: (proyecto) => pedir("quitar_consumo_anterior", { proyecto }),
  consumoEnPausa: (proyecto) => pedir("consumo_en_pausa", { proyecto }),
  pausarConsumo: (proyecto, pausa) => pedir("pausar_consumo", { proyecto, pausa }),
  borrarConsumo: (proyecto) => pedir("borrar_consumo", { proyecto }),
  aprendido: (proyecto) => pedir("aprendido", { proyecto }),
  responderAjuste: (ajuste, si) => pedir("responder_ajuste", { ajuste, si }),
  deshacerAjuste: (ajuste) => pedir("deshacer_ajuste", { ajuste }),
  pausarAprendizaje: (proyecto, pausa) => pedir("pausar_aprendizaje", { proyecto, pausa }),
  borrarAprendizaje: (proyecto) => pedir("borrar_aprendizaje", { proyecto }),
  escuchar(cb) {
    const dejar = listen<Aviso>("aviso", (e) => cb(e.payload));
    escuchando = Promise.all([escuchando, dejar]);
    escuchando.catch(() => {}); // Lo cuenta la primera petición.
    return () => void dejar.then((f) => f(), () => {});
  },
};

/** Dentro de la ventana, Tauri; en un navegador, datos inventados. `escena` solo cambia estos. */
export function puenteDelEntorno(escena: string | null, conHilos = false): Puente {
  return isTauri() ? puenteTauri : crearPuenteSimulado(escena, conHilos);
}

/** Con la forma de lo publicado el 31 de diciembre de 2026, para ver la pantalla en un navegador. */
function balanceSimulado(ias: Ia[]): BalancePorNivel[] {
  const opcion = (ia: Ia, modelo: string, nombre: string, esfuerzo: string, nota: number, gasto: number, mas: Partial<OpcionDeBalance> = {}): OpcionDeBalance => ({
    ia,
    modelo,
    nombre,
    esfuerzo,
    nota,
    aprendido: 0,
    duda: 27,
    sustento: "Estimado",
    alcanza: true,
    gasto,
    casos: 0,
    bien: 0,
    por_que: "",
    ...mas,
  });
  const tabla: [NivelDeTrabajo, OpcionDeBalance[]][] = [
    ["Ligero", [opcion("Codex", "gpt-6-luna", "GPT-6 Luna", "medium", 1082, 0.024), opcion("Claude", "haiku", "Haiku", "low", 1098, 0.035)]],
    ["Medio", [opcion("Codex", "gpt-6.3-astra", "GPT-6.3 Astra", "medium", 1352, 0.91, { duda: 20, sustento: "Medido" }), opcion("Claude", "sonnet", "Sonnet", "medium", 1352, 1.02, { aprendido: 30, casos: 12, bien: 11 })]],
    ["Alto", [opcion("Codex", "gpt-6.3-astra", "GPT-6.3 Astra", "xhigh", 1415, 2), opcion("Claude", "opus", "Opus", "high", 1427, 2.37, { duda: 20, sustento: "Medido" })]],
    ["Critico", [opcion("Claude", "opus", "Opus", "xhigh", 1465, 3.73)]],
  ];
  return tabla.map(([nivel, opciones]) => ({ nivel, opciones: opciones.filter((o) => ias.includes(o.ia)).map((o) => ({ ...o, por_que: textos.simulado.balance(textos.balance.trabajo(nivel)) })) }));
}

function estadoSimulado(): EstadoDelBalanceador {
  const { pruebas } = textos.simulado;
  return { fecha: "2026-12-31", modelos: 42, pruebas: pruebas.map((p) => ({ ...p, autor: "Arena (arena.ai), CC BY 4.0" })) };
}

function afinacionSimulada(ias: Ia[], tope: number): PlanDeAfinar {
  const todas = balanceSimulado(ias).flatMap((n) => n.opciones);
  const combinaciones = todas.slice(0, tope < 30 ? 4 : 8).map(({ ia, modelo, nombre, esfuerzo }) => ({ ia, modelo, nombre, esfuerzo, bien: 0, de: 0, fallo: null }));
  return { mensajes: combinaciones.length < 2 ? 0 : tope, combinaciones, aviso: textos.simulado.avisoDeAfinar };
}

/** Datos inventados en memoria, para ver la app en un navegador sin Tauri. `conHilos`: el primer proyecto ya va a medias. */
export function crearPuenteSimulado(escena: string | null = null, conHilos = false): Puente {
  const t = textos.simulado;
  const oyentes = new Set<(aviso: Aviso) => void>();
  const avisar = (aviso: Aviso) => oyentes.forEach((cb) => cb(aviso));
  const agentes = agentesSimulados();
  const sim = t.reparto;
  const regla = (i: number, tareas: Tarea[], usa: Ia[], otra_empresa = false): ReglaDeReparto => ({
    id: i + 1,
    texto: sim[i]!,
    encendida: true,
    tareas,
    usa: usa.map((ia) => ({ ia, modelo: null, esfuerzo: null })),
    otra_empresa,
    origen: "Fabrica",
  });
  const reparto = () => [
    regla(0, ["Implementar", "Reorganizar", "Depurar"], ["Claude", "Codex"]),
    regla(1, ["Diseno"], ["Codex", "Claude"]),
    regla(2, ["Revisar"], ["Codex", "Claude"], true),
    regla(3, [], []),
  ];
  const proyectos: Proyecto[] = (escena === "vacio" ? [] : t.proyectos).map((nombre, i) => ({
    id: i + 1,
    nombre,
    carpeta: `${t.carpeta}-${i + 1}`,
    otros: [],
    reglas: { ias: i ? ["Codex"] : ["Claude", "Codex"], modo: "Auto", relevo: { solo: true, volver: false, esperar: true }, reparto: reparto(), hilos: "ConPermiso", manual: "", preparar: "", balance: { encendido: true, aparte: ["fable"] } },
  }));
  const hilos = new Map<number, Hilo>();
  const eventos = new Map<number, Evento[]>();
  const colas = new Map<number, EnCola[]>();
  const enEspera: { uno: Encadenado; nuevo: Nuevo }[] = [];
  const relojes = new Map<number, ReturnType<typeof setTimeout>>();
  let carpeta: string | null = null;
  let numero = 0;
  let turno = 0;
  const ahora = () => Math.floor(Date.now() / 1000);
  const ventana = (minutos: number, usado: number, en: number, grupo: string | null = null) => ({ grupo, minutos, usado, reinicio: ahora() + en });
  const cuotas: CuotaDeIa[] = [
    {
      ia: "Claude",
      ventanas: [ventana(300, escena === "relevo" || escena === "espera" ? 100 : 72, 5400), ventana(10080, 61, 3 * 86400)],
      leida: Date.now() - 120_000,
      limite: null,
      problema: null,
    },
    { ia: "Codex", ventanas: [ventana(300, escena === "espera" ? 100 : 34, 9000), ventana(10080, 22, 4 * 86400)], leida: Date.now() - 60_000, limite: null, problema: null },
    { ia: "Antigravity", ventanas: [], leida: null, limite: null, problema: null },
    { ia: "OpenCode", ventanas: [], leida: null, limite: null, problema: null },
    { ia: "Copilot", ventanas: [], leida: null, limite: null, problema: null },
  ];
  const copia = (rama: string, dias: number, estado: Copia["estado"]): Copia => ({
    carpeta: `${t.copias.base}/${rama.split("/")[1]}`,
    rama,
    estado,
    movida: Date.now() - dias * 86_400_000,
  });
  const copias = [
    copia(t.copias.limpia, 0.1, { tipo: "Sana", dato: { cambios: 0, adelante: 0 } }),
    copia(t.copias.aMedias, 4, { tipo: "Sana", dato: { cambios: 6, adelante: 2 } }),
    copia(t.copias.borrada, 9, { tipo: "Borrada" }),
  ];
  let decisiones: Decision[] = t.decisiones.map((texto, i) => ({ id: i + 1, proyecto: 1, texto, propuso: null, hilo: null, guardada: Date.now() - (i + 1) * 86_400_000, prueba: null }));
  let recuerdos: Recuerdo[] = [{ id: 1, proyecto: 1, texto: t.recuerdo, propuso: "Codex", hilo: 1, creado: Date.now() - 600_000 }];
  let ultima = decisiones.length;
  const decision = (id: number) => {
    const una = decisiones.find((d) => d.id === id);
    if (!una) throw { tipo: "NoExiste" };
    return una;
  };
  const conTexto = (texto: string) => {
    if (!texto.trim()) throw { tipo: "TextoVacio" };
    if (texto.length > 2000) throw { tipo: "MuyLargo" };
    return texto.trim();
  };
  const adjunto = (proyecto: number, nombre: string, origen: Adjunto["origen"], apagadas: Ia[], tokens: number | null): Adjunto => ({
    id: ++ultima,
    proyecto,
    nombre,
    origen,
    fijado: false,
    apagadas,
    tokens,
    creado: Date.now(),
    falta: false,
  });
  let adjuntos: Adjunto[] = [
    { ...adjunto(1, t.adjuntos.plan, { tipo: "Archivo" }, [], 1_800), fijado: true },
    adjunto(1, t.adjuntos.carpeta, { tipo: "Carpeta", dato: { ruta: `/ejemplo/${t.adjuntos.carpeta}` } }, [], null),
    adjunto(1, t.adjuntos.enlace, { tipo: "Enlace", dato: { url: t.adjuntos.enlace } }, ["Antigravity"], null),
    adjunto(1, t.adjuntos.foto, { tipo: "Archivo" }, [], null),
  ];
  let candidatos: Candidato[] = [];
  // Las escenas del relevo no la traen: taparía lo que enseñan.
  const prestadas = new Map<number, EscritorioDeIa>();
  let pendientes: Solicitud[] = escena === "relevo" || escena === "espera" ? [] : [
    { id: 1, hilo: 1, accion: { tipo: "Ejecutar", dato: { comando: t.comando, carpeta: null } }, motivo: t.motivoPermiso, creada: Date.now(), recordable: false, programas: [] },
  ];
  let reglas: Regla[] = t.frenos.map((texto, i) => ({ id: i + 1, proyecto: 1, clase: "Freno", texto, creada: Date.now() - i * 86_400_000 }));
  let banco: EstadoBanco = "SinCrear";
  let credenciales: Credencial[] = [];
  let respaldos: Respaldo[] = [1, 25].map((h) => ({ nombre: `${h}-diario.sqlite`, cuando: Date.now() - h * 3_600_000, clase: "Diario", tamano: 4_200_000 }));
  let ajustes: Ajustes = { apariencia: "Sistema", fondo: "Sierra", hora: null, vidrio: "Translucido", vidrio_solo: true, hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 };
  const resolver = (id: number, permitir: boolean) => {
    if (!pendientes.some((s) => s.id === id)) throw { tipo: "YaResuelta" };
    pendientes = pendientes.filter((s) => s.id !== id);
    avisar({ tipo: "PermisoResuelto", dato: { id, respuesta: permitir ? "Permitida" : "Negada" } });
  };

  const hiloDe = (id: number) => {
    const hilo = hilos.get(id);
    if (!hilo) throw { tipo: "NoExiste" };
    return hilo;
  };
  const anotar = (hilo: number, contenido: Contenido) => {
    if (contenido.tipo === "Mensaje") turno++;
    const evento: Evento = { numero: ++numero, turno, cuando: Date.now(), contenido };
    eventos.set(hilo, [...(eventos.get(hilo) ?? []), evento]);
    avisar({ tipo: "HiloEvento", dato: { hilo, evento } });
  };
  const estado = (id: number, estado: Estado) => {
    hiloDe(id).estado = estado;
    avisar({ tipo: "HiloEstado", dato: { hilo: id, estado } });
  };
  const situar = (id: number, situacion: Hilo["situacion"]) => {
    const hilo = hiloDe(id);
    hilo.situacion = situacion;
    avisar({ tipo: "Hilo", dato: { ...hilo } });
  };
  const inicio = (ia: Ia, paquete: number | null = null, tarea: Tarea | null = null): Contenido => ({ tipo: "Inicio", dato: { ia, modelo: null, esfuerzo: null, modo: "Auto", paquete, ...(tarea && { tarea }) } });
  const trabajar = (hilo: number, texto: string, pedida: Ia | null, tarea: Tarea | null = null) => {
    estado(hilo, { tipo: "Trabajando" });
    const ia = pedida ?? proyectos.find((p) => p.id === hilo)?.reglas.ias[0] ?? "Claude";
    hiloDe(hilo).ia = ia;
    anotar(hilo, inicio(ia, null, tarea));
    relojes.set(
      hilo,
      setTimeout(() => {
        relojes.delete(hilo);
        anotar(hilo, { tipo: "Texto", dato: t.contesta(texto) });
        anotar(hilo, { tipo: "Fin" });
        hiloDe(hilo).sin_ver = true;
        estado(hilo, { tipo: "Listo" });
        avisar({ tipo: "Hilo", dato: { ...hiloDe(hilo) } });
        const sigue = colas.get(hilo)?.shift();
        if (sigue) {
          avisar({ tipo: "HiloCola", dato: { hilo } });
          anotar(hilo, { tipo: "Mensaje", dato: sigue.envio.texto });
          trabajar(hilo, sigue.envio.texto, sigue.envio.ia);
        }
      }, 800),
    );
  };

  // El primer proyecto ya trae conversación.
  hilos.set(1, { id: 1, proyecto: 1, copia: null, padre: null, titulo: null, ia: null, situacion: "Abierto", estado: { tipo: "Listo" }, sin_ver: false, movido: null, antes: null, agente: null, propuesta: null, dirigido: false });
  anotar(1, { tipo: "Mensaje", dato: t.pedido });
  anotar(1, inicio("Claude"));
  anotar(1, { tipo: "Texto", dato: t.respuesta });
  anotar(1, { tipo: "AccionInicia", dato: { id: "a1", que: t.accion } });
  anotar(1, { tipo: "AccionTermina", dato: { id: "a1", bien: false, salida: t.salida } });
  anotar(1, { tipo: "Contexto", dato: { usados: 84_000, ventana: 200_000 } });
  anotar(1, { tipo: "Fin" });
  if (escena === "relevo" || escena === "espera") {
    anotar(1, { tipo: "Mensaje", dato: t.otroPedido });
    anotar(1, inicio("Claude"));
    anotar(1, { tipo: "Interrumpido", dato: { tipo: "SinCuota", dato: { reinicio: ahora() + 5400 } } });
    if (escena === "espera") hiloDe(1).estado = { tipo: "EsperaCuota", dato: { ia: "Claude", hasta: ahora() + 5400, desde: Date.now() } };
    else {
      turno++;
      anotar(1, { tipo: "Relevo", dato: { de: "Claude", a: "Codex", por_que: "SinCuota" } });
      anotar(1, inicio("Codex", 1));
      anotar(1, { tipo: "Texto", dato: t.relevado });
      anotar(1, { tipo: "Fin" });
    }
  }
  // Una propuesta y dos ayudantes en marcha, para verlos en el navegador.
  if (escena !== "relevo" && escena !== "espera") {
    anotar(1, { tipo: "Propuesta", dato: t.propuesta.map((p) => ({ ...p, archivos: [] })) });
    t.ayudantes.forEach(({ titulo, tarea, por_que }, i) => {
      const ia: Ia = i ? "Claude" : "Codex";
      const id = 900 + i;
      hilos.set(id, { id, proyecto: 1, copia: `${t.copias.base}/${id}`, padre: 1, titulo, ia, situacion: "Abierto", estado: { tipo: "Trabajando" }, sin_ver: false, movido: null, antes: null, agente: i ? 3 : null, propuesta: null, dirigido: false });
      anotar(1, { tipo: "Ayudante", dato: { hilo: id, titulo, tarea, por_que } });
      anotar(id, { tipo: "Mensaje", dato: titulo });
      anotar(id, inicio(ia));
    });
  }
  if (conHilos) {
    copias.length = 0;
    t.hilos.forEach(({ titulo, ia, antes, dias, falta }, i) => {
      const id = 10 + i;
      const rama = `hilo/${id}`;
      const trabaja = i === 1 || i === 3;
      copias.push(copia(rama, dias, { tipo: "Sana", dato: { cambios: i ? 0 : 6, adelante: 2 } }));
      hilos.set(id, { id, proyecto: 1, copia: copias[i]!.carpeta, padre: null, titulo, ia: ia as Ia, situacion: "Abierto", estado: trabaja ? { tipo: "Trabajando" } : i ? { tipo: "Listo" } : { tipo: "EsperaPermiso" }, sin_ver: i === 2, movido: Date.now() - dias * 86_400_000, antes: antes as Ia | null, agente: i === 1 ? 4 : null, propuesta: null, dirigido: false });
      anotar(id, { tipo: "Mensaje", dato: falta });
      anotar(id, inicio(ia as Ia));
      if (!trabaja) anotar(id, { tipo: "Texto", dato: t.respuesta });
      if (i === 2) anotar(id, { tipo: "Fin" });
    });
    pendientes = [{ id: 1, hilo: 10, accion: { tipo: "Ejecutar", dato: { comando: t.comando, carpeta: null } }, motivo: t.motivoPermiso, creada: Date.now(), recordable: false, programas: [] }];
    const envio = { texto: t.despues, ia: null, modelo: null, esfuerzo: null, modo: "Auto" as const };
    enEspera.push({ uno: { id: 99, proyecto: 1, titulo: t.despues, objetivo: t.despues, tras: [{ tipo: "Hilo", dato: 10 }, { tipo: "Hilo", dato: 13 }], propuesta: null, dirigido: false, parado: null }, nuevo: { titulo: t.despues, envio } as Nuevo });
  }
  if (escena === "ventana") {
    const accion = { tipo: "Manejar" as const, dato: { paso: "Pedir" as const, ventana: "", delicado: false, que: t.pideVentana } };
    pendientes = [{ id: 9, hilo: 1, accion, motivo: t.motivoVentana, creada: Date.now(), recordable: false, programas: [] }];
    hiloDe(1).estado = { tipo: "EsperaPermiso" };
  }
  if (escena === "permiso") {
    pendientes.push({ id: 2, hilo: 1, accion: { tipo: "Ejecutar", dato: { comando: t.comandoDudoso, carpeta: null } }, motivo: t.motivoDudoso, creada: Date.now(), recordable: true, programas: [] });
    hiloDe(1).estado = { tipo: "EsperaPermiso" };
    anotar(1, { tipo: "Permiso", dato: pendientes[0]! });
  }

  const consumo = consumoSimulado(escena === "consumo-sin-datos");

  const imagenes: Uint8Array[] = [];
  const enviar: Puente["enviar"] = async (hilo, envio) => {
    if (!envio.texto.trim()) throw { tipo: "TextoVacio" };
    const enCola = { id: ++numero, envio, autor: "Persona" as const };
    if (["Trabajando", "EsperaCuota"].includes(hiloDe(hilo).estado.tipo)) {
      colas.set(hilo, [...(colas.get(hilo) ?? []), enCola]);
      avisar({ tipo: "HiloCola", dato: { hilo } });
    } else {
      anotar(hilo, { tipo: "Mensaje", dato: envio.texto });
      if (envio.imagenes) anotar(hilo, { tipo: "Imagenes", dato: envio.imagenes });
      trabajar(hilo, envio.texto, envio.ia);
    }
    return enCola;
  };

  return {
    ...consumo,
    ...revisionSimulada(copias, hilos, enviar),
    ...comparacionesSimuladas(avisar),
    ...githubSimulado(hilos),
    ...vistaSimulada(),
    ...aprendizajeSimulado(),
    proyectos: async () => structuredClone(proyectos),
    elegirCarpeta: async () => (carpeta = `${t.carpeta}-${proyectos.length + 1}`),
    async registrarProyecto(nombre, ia) {
      if (!nombre.trim()) throw { tipo: "NombreVacio" };
      if (!carpeta) throw { tipo: "CarpetaInvalida", dato: "" };
      const relevo = { solo: true, volver: false, esperar: true };
      const proyecto: Proyecto = { id: proyectos.length + 1, nombre, carpeta, otros: [], reglas: { ias: [ia], modo: "Auto", relevo, reparto: reparto(), hilos: "Solo", manual: "", preparar: "", balance: { encendido: true, aparte: ["fable"] } } };
      carpeta = null;
      proyectos.push(proyecto);
      avisar({ tipo: "Proyecto", dato: proyecto });
      return proyecto;
    },
    async agregarRepositorio(id) {
      const proyecto = proyectos.find((p) => p.id === id);
      if (!proyecto) throw { tipo: "NoExiste" };
      if (!carpeta) throw { tipo: "CarpetaInvalida", dato: "" };
      proyecto.otros.push(carpeta);
      carpeta = null;
      return structuredClone(proyecto);
    },
    async quitarRepositorio(id, cual) {
      const proyecto = proyectos.find((p) => p.id === id)!;
      proyecto.otros = proyecto.otros.filter((o) => o !== cual);
      return structuredClone(proyecto);
    },
    motores: async () => [
      { ia: "Claude", version: "1.0", problema: null, modelos: [{ id: "opus", nombre: "Opus", esfuerzos: ["low", "medium", "high"], local: false }], modos: ["Plan", "Preguntar", "Auto", "SinFreno"] },
      { ia: "Codex", version: "1.0", problema: null, modelos: [{ id: "gpt", nombre: "GPT", esfuerzos: ["low", "medium", "high"], local: false }], modos: ["Plan", "Preguntar", "Auto", "SinFreno"] },
      { ia: "Antigravity", version: null, problema: t.sinCli, modelos: [], modos: [] },
      {
        ia: "OpenCode",
        version: "1.19.6",
        problema: null,
        modelos: [
          { id: "ollama/qwen3-coder:30b", nombre: "qwen3-coder:30b · Ollama", esfuerzos: [], local: true },
          { id: "openrouter/deepseek-v4", nombre: "DeepSeek V4 · openrouter", esfuerzos: [], local: false },
        ],
        modos: ["Plan", "Preguntar", "Auto", "SinFreno"],
      },
      { ia: "Copilot", version: null, problema: t.sinCli, modelos: [], modos: [] },
    ],
    async hiloPrincipal(proyecto) {
      // En el simulado el hilo principal lleva el número de su proyecto.
      if (!hilos.has(proyecto)) hilos.set(proyecto, { id: proyecto, proyecto, copia: null, padre: null, titulo: null, ia: null, situacion: "Abierto", estado: { tipo: "Listo" }, sin_ver: false, movido: null, antes: null, agente: null, propuesta: null, dirigido: false });
      return { ...hiloDe(proyecto) };
    },
    hilos: async (proyecto) => [...hilos.values()].filter((h) => h.proyecto === proyecto).map((h) => ({ ...h })),
    copias: async (proyecto) => {
      const enPapelera = (c: Copia) => [...hilos.values()].some((h) => h.copia === c.carpeta && (h.situacion === "EnPapelera" || h.situacion === "Vaciado"));
      return proyecto === 1 ? structuredClone(copias.filter((c) => !enPapelera(c))) : [];
    },
    async retomarCopia(proyecto, copia) {
      const ya = [...hilos.values()].find((h) => h.copia === copia);
      if (ya) return { ...ya };
      const hilo: Hilo = { id: 1000 + hilos.size, proyecto, copia, padre: null, titulo: null, ia: null, situacion: "Abierto", estado: { tipo: "Listo" }, sin_ver: false, movido: null, antes: null, agente: null, propuesta: null, dirigido: false };
      hilos.set(hilo.id, hilo);
      return { ...hilo };
    },
    async bifurcar() {
      throw { tipo: "SinPunto" };
    },
    async buscar() {
      return [];
    },
    async deshacible() {
      return { deshacer: null, cambios: { archivos: [], total: 0 }, rehacer: null };
    },
    async deshacer() {
      throw { tipo: "SinPunto" };
    },
    async rehacer() {
      throw { tipo: "SinPunto" };
    },
    async abrirHilo(proyecto, { titulo, envio, agente }) {
      const hilo: Hilo = { id: 1000 + hilos.size, proyecto, copia: `${t.copias.base}/${1000 + hilos.size}`, padre: null, titulo, ia: null, situacion: "Abierto", estado: { tipo: "Listo" }, sin_ver: false, movido: null, antes: null, agente, propuesta: null, dirigido: false };
      hilos.set(hilo.id, hilo);
      copias.push({ carpeta: hilo.copia!, rama: `hilo/${hilo.id}`, estado: { tipo: "Sana", dato: { cambios: 0, adelante: 0 } }, movida: Date.now() });
      anotar(hilo.id, { tipo: "Mensaje", dato: envio.texto });
      trabajar(hilo.id, envio.texto, envio.ia, envio.tarea);
      return { hilo: { ...hilo }, sin_guardar: 0, con_lfs: false };
    },
    async encadenarHilo(proyecto, nuevo) {
      const uno: Encadenado = { id: ++ultima, proyecto, titulo: nuevo.titulo, objetivo: nuevo.envio.texto, tras: nuevo.despues_de ?? [], propuesta: null, dirigido: false, parado: null };
      enEspera.push({ uno, nuevo });
      avisar({ tipo: "Encadenados", dato: { proyecto } });
      return structuredClone(uno);
    },
    encadenados: async (proyecto) => structuredClone(enEspera.filter((e) => e.uno.proyecto === proyecto).map((e) => e.uno)),
    async abrirEncadenado(id) {
      const e = enEspera.find((x) => x.uno.id === id);
      if (!e) throw { tipo: "NoExiste" };
      enEspera.splice(enEspera.indexOf(e), 1);
      const abierto = await this.abrirHilo(e.uno.proyecto, e.nuevo);
      for (const { uno } of enEspera) uno.tras = uno.tras.map((x) => (x.tipo === "Encadenado" && x.dato === id ? { tipo: "Hilo", dato: abierto.hilo.id } : x));
      avisar({ tipo: "Encadenados", dato: { proyecto: e.uno.proyecto } });
      return abierto;
    },
    async quitarEncadenado(id) {
      const e = enEspera.find((x) => x.uno.id === id);
      if (!e) throw { tipo: "NoExiste" };
      enEspera.splice(enEspera.indexOf(e), 1);
      avisar({ tipo: "Encadenados", dato: { proyecto: e.uno.proyecto } });
    },
    async pedirRecorrido(hilo) {
      return this.enviar(hilo, { texto: "Cuéntame el recorrido de los cambios.", ia: null, modelo: null, esfuerzo: null, modo: "Plan" });
    },
    recorrido: async () => null,
    capturas: async () => [],
    deFuera: async () => ({
      conversaciones: t.deFuera.map(([ia, titulo, carpeta, aqui], i) => ({ ia, id: `f${i}`, titulo, carpeta, movida: Date.now() - (i + 1) * 20 * 3_600_000, de: aqui ? { tipo: "Este" as const } : { tipo: "Nadie" as const }, traida: i === 2 })),
      ajenas: 4,
      sin_leer: [["Antigravity", null]],
    }),
    asomarse: async () => t.asomo,
    traer: async () => ({ hilos: [], fallas: [] }),
    async sugerirPreparar() {
      return "npm ci --ignore-scripts";
    },
    async manual() {
      return t.manual;
    },
    async abrirPropuesta(hilo, propuesta, partes) {
      const eventosDe = eventos.get(hilo) ?? [];
      if (eventosDe.some((e) => e.contenido.tipo === "PropuestaAbierta" && e.contenido.dato.propuesta === propuesta)) throw { tipo: "YaAbierta" };
      const abiertos = [];
      for (const parte of partes) abiertos.push(await this.abrirHilo(hiloDe(hilo).proyecto, parte));
      anotar(hilo, { tipo: "PropuestaAbierta", dato: { propuesta } });
      return { abiertos, esperan: [], fallas: [] };
    },
    async balance(id) {
      const ias = proyectos.find((p) => p.id === id)?.reglas.ias ?? [];
      return balanceSimulado(ias);
    },
    estadoDelBalanceador: async () => estadoSimulado(),
    actualizarBalanceador: async () => false,
    planearAfinacion: async (id, tope) => afinacionSimulada(proyectos.find((p) => p.id === id)!.reglas.ias, tope),
    async afinarBalanceador(id, tope) {
      const plan = afinacionSimulada(proyectos.find((p) => p.id === id)!.reglas.ias, tope);
      for (let van = 1; van <= plan.mensajes; van += 1) {
        await new Promise((r) => setTimeout(r, 60));
        avisar({ tipo: "Afinando", dato: { van, de: plan.mensajes } });
      }
      const combinaciones = plan.combinaciones.map((c, i) => ({ ...c, de: i < 2 ? 8 : 2, bien: i === 0 ? 7 : i === 1 ? 6 : 1 }));
      return { mensajes: plan.mensajes, combinaciones, detenida: false };
    },
    detenerAfinacion: async () => {},
    borrarAfinaciones: async () => {},
    async ensayarReparto(id, tarea, nivel) {
      const reglas = proyectos.find((p) => p.id === id)?.reglas;
      if (!reglas) throw { tipo: "NoExiste" };
      const una = balanceSimulado(reglas.ias).find((n) => n.nivel === (nivel ?? "Medio"))?.opciones[0];
      if (reglas.balance.encendido && una && !reglas.reparto.some((r) => r.encendida && r.origen !== "Fabrica" && r.tareas.includes(tarea)))
        return { tipo: "Trabaja", dato: { ia: una.ia, modelo: una.modelo, esfuerzo: una.esfuerzo, regla: una.por_que, releva: null } };
      const suya = reglas.reparto.find((r) => r.encendida && r.tareas.includes(tarea));
      const ia = suya?.usa.find((u) => reglas.ias.includes(u.ia))?.ia;
      return { tipo: "Trabaja", dato: { ia: ia ?? reglas.ias[0]!, modelo: null, esfuerzo: null, regla: ia ? suya!.texto : null, releva: null } };
    },
    juntarHilo: async () => ({ rama: "main", archivos: 1, choca: [] }),
    async terminarHilo(id) {
      const { titulo, ia, proyecto } = hiloDe(id);
      if (!ia) throw { tipo: "NadaQueEntregar" };
      anotar(proyecto, { tipo: "Entrega", dato: { hilo: id, titulo: titulo ?? "", ia, resumen: t.respuesta, archivos: ["pago.ts"], total: 1, rama: `hilo/${id}` } });
      situar(id, "Terminado");
    },
    nombrarHilo: async (id, nombre) => {
      hiloDe(id).titulo = nombre;
      avisar({ tipo: "Hilo", dato: { ...hiloDe(id) } });
    },
    archivarHilo: async (id) => situar(id, "Archivado"),
    borrarHilo: async (id) => situar(id, "EnPapelera"),
    restaurarHilo: async (id) => situar(id, "Abierto"),
    vaciarHilo: async (id) => situar(id, "Vaciado"),
    historia: async (hilo, antesDe, cuantos) =>
      (eventos.get(hilo) ?? []).filter((e) => antesDe === null || e.numero < antesDe).slice(-cuantos),
    cola: async (hilo) => [...(colas.get(hilo) ?? [])],
    enviar,
    guardarImagen: async (_proyecto, datos) => imagenes.push(datos),
    imagen: async (id) => imagenes[id - 1]!.slice().buffer,
    imagenCopiada: async () => new ArrayBuffer(0),
    equipo: async () => ({ sistema: "Ubuntu", nucleos: 8, cpu: 12 + Math.random() * 20, gpu: { uso: 30 + Math.random() * 20, memoria: { usado: 4.7 * 1024 ** 3, total: 16 * 1024 ** 3 } }, memoria: { usado: 14 * 1024 ** 3, total: 32 * 1024 ** 3 }, disco: { usado: 1.44 * 1024 ** 4, total: 1.9 * 1024 ** 4 } }),
    async visto(id) {
      const hilo = hiloDe(id);
      if (!hilo.sin_ver) return;
      hilo.sin_ver = false;
      avisar({ tipo: "Hilo", dato: { ...hilo } });
    },
    async retirar(mensaje) {
      for (const [hilo, cola] of colas) {
        if (!cola.some((m) => m.id === mensaje)) continue;
        colas.set(hilo, cola.filter((m) => m.id !== mensaje));
        avisar({ tipo: "HiloCola", dato: { hilo } });
        return;
      }
      throw { tipo: "YaEnviado" };
    },
    async detener(hilo) {
      if (!relojes.has(hilo) && !["Trabajando", "EsperaCuota"].includes(hiloDe(hilo).estado.tipo)) throw { tipo: "SinTurno" };
      clearTimeout(relojes.get(hilo));
      relojes.delete(hilo);
      anotar(hilo, { tipo: "Interrumpido", dato: { tipo: "Detenido" } });
      estado(hilo, { tipo: "Interrumpido", dato: { tipo: "Detenido" } });
    },
    async continuar(hilo, ia) {
      if (hiloDe(hilo).estado.tipo !== "Interrumpido") throw { tipo: "NadaQueContinuar" };
      trabajar(hilo, t.continuar, ia);
    },
    entorno: async (hilo) => ({ repositorio: null, carpeta: hiloDe(hilo).copia ?? proyectos.find((p) => p.id === hiloDe(hilo).proyecto)!.carpeta, git: { rama: "main", cambios: 3 }, instalar: null }),
    resultados: async (proyecto) => (proyecto === 1 ? t.resultados.map(([ruta, ia], i) => ({ hilo: 1, ia, ruta, cuando: Date.now() - i * 3_600_000 })) : []),
    async desglose(hilo, ia) {
      const suyos = (eventos.get(hilo) ?? []).map((e) => e.contenido).filter((c) => c.tipo === "Contexto" || c.tipo === "EspacioLiberado");
      const ultimo = suyos.at(-1);
      if (ultimo?.tipo !== "Contexto") return null;
      const { usados, ventana } = ultimo.dato;
      const partes: Desglose["partes"] = [
        { que: "Mensajes", tokens: 31_000 },
        { que: "Acciones", tokens: 28_500 },
        { que: "Paquetes", tokens: 5_000 },
        { que: "Propio", tokens: usados - 64_500 },
      ];
      return { ia, usados, ventana, partes };
    },
    liberar: async (hilo, ia) => anotar(hilo, { tipo: "EspacioLiberado", dato: { ia } }),
    cuotas: async () => structuredClone(cuotas),
    async actualizarCuotas() {
      for (const cuota of cuotas) {
        if (cuota.ventanas.length) cuota.leida = Date.now();
        avisar({ tipo: "Cuota", dato: structuredClone(cuota) });
      }
    },
    async cambiarReglas(id, reglas) {
      const proyecto = proyectos.find((p) => p.id === id);
      if (!proyecto) throw { tipo: "NoExiste" };
      if (!reglas.ias.length) throw { tipo: "ReglaInvalida", dato: "" };
      proyecto.reglas = structuredClone(reglas);
      avisar({ tipo: "Proyecto", dato: structuredClone(proyecto) });
      return structuredClone(proyecto);
    },
    adjuntos: async (proyecto) => structuredClone(adjuntos.filter((a) => a.proyecto === proyecto)),
    async elegirParaAdjuntar(carpeta) {
      const uno = { carpeta, tokens: null, secretos: [], problema: null };
      candidatos = carpeta
        ? [{ ...uno, nombre: t.adjuntos.otraCarpeta }]
        : [
            { ...uno, nombre: t.adjuntos.manual, tokens: 4_200 },
            { ...uno, nombre: t.adjuntos.claves, tokens: 90, secretos: [3] },
          ];
      return structuredClone(candidatos);
    },
    async adjuntar(proyecto, cual, tapar, apagadas) {
      const c = candidatos[cual];
      if (!c) throw { tipo: "NoSePuede", dato: "" };
      if (c.secretos.length && !tapar) throw { tipo: "Secretos", dato: c.secretos };
      const origen: Adjunto["origen"] = c.carpeta ? { tipo: "Carpeta", dato: { ruta: `/ejemplo/${c.nombre}` } } : { tipo: "Archivo" };
      const nuevo = adjunto(proyecto, c.nombre, origen, apagadas, c.tokens);
      adjuntos.push(nuevo);
      return structuredClone(nuevo);
    },
    async adjuntarEnlace(proyecto, url, apagadas) {
      if (!/^https?:\/\/\S+$/.test(url.trim())) throw { tipo: "NoSePuede", dato: t.adjuntos.malEnlace };
      const nuevo = adjunto(proyecto, url.trim(), { tipo: "Enlace", dato: { url: url.trim() } }, apagadas, null);
      adjuntos.push(nuevo);
      return structuredClone(nuevo);
    },
    async cambiarAdjunto(id, fijado, apagadas) {
      const uno = adjuntos.find((a) => a.id === id);
      if (!uno) throw { tipo: "NoExiste" };
      Object.assign(uno, { fijado, apagadas });
      return structuredClone(uno);
    },
    async quitarAdjunto(id) {
      adjuntos = adjuntos.filter((a) => a.id !== id);
    },
    paquete: async (id) => ({ id, texto: t.paquete, objetivo: t.pedido, decisiones: decisiones.length, adjuntos: 4, archivos: 6, turnos: 2, omitidos: 0 }),
    decisiones: async (proyecto) => structuredClone(decisiones.filter((d) => d.proyecto === proyecto)),
    async guardarDecision(proyecto, texto) {
      const nueva: Decision = { id: ++ultima, proyecto, texto: conTexto(texto), propuso: null, hilo: null, guardada: Date.now(), prueba: null };
      decisiones.push(nueva);
      return { ...nueva };
    },
    async cambiarDecision(id, texto) {
      const una = decision(id);
      una.texto = conTexto(texto);
      return { ...una };
    },
    async quitarDecision(id) {
      decision(id);
      decisiones = decisiones.filter((d) => d.id !== id);
    },
    recuerdos: async (proyecto) => structuredClone(recuerdos.filter((r) => r.proyecto === proyecto)),
    async guardarLeccion(proyecto, texto, prueba, propuesta) {
      if (!prueba.visto.trim()) throw { tipo: "SinPrueba" };
      const suyo = recuerdos.find((r) => r.id === propuesta);
      recuerdos = recuerdos.filter((r) => r !== suyo);
      const nueva: Decision = { id: ++ultima, proyecto, texto: conTexto(texto), propuso: suyo?.propuso ?? null, hilo: suyo?.hilo ?? null, guardada: Date.now(), prueba };
      decisiones.push(nueva);
      return { ...nueva };
    },
    async responderRecuerdo(id, guardar) {
      const suyo = recuerdos.find((r) => r.id === id);
      if (!suyo) throw { tipo: "NoExiste" };
      recuerdos = recuerdos.filter((r) => r.id !== id);
      if (guardar === null) return null;
      const nueva: Decision = { id: ++ultima, proyecto: suyo.proyecto, texto: guardar, propuso: suyo.propuso, hilo: suyo.hilo, guardada: Date.now(), prueba: null };
      decisiones.push(nueva);
      return { ...nueva };
    },
    ...agentes,
    ...instruccionesSimuladas(agentes),
    ...capacidadesSimuladas(),
    ...terminalSimulada(),
    deLaNube: async () => null,
    verEnLaNube: async () => {},
    nubeLeida: async () => {},
    ...extensionesSimuladas(escena === "docker" || escena === "bases"),
    ...agendaSimulada(avisar),
    ...pipelinesSimulados(avisar),
    permisosPendientes: async () => [...pendientes],
    resolverPermiso: async (id, permitir) => resolver(id, permitir),
    contestarPregunta: async (id) => resolver(id, true),
    async permitirProgramas(id) {
      await this.resolverPermiso(id, true);
    },
    async permitirSiempre(id) {
      const accion = pendientes.find((s) => s.id === id)?.accion;
      resolver(id, true);
      const regla: Regla = { id: ++ultima, proyecto: 1, clase: "Permiso", texto: accion?.tipo === "Ejecutar" ? accion.dato.comando : "", creada: Date.now() };
      reglas.push(regla);
      return { ...regla };
    },
    reglasDePermiso: async (proyecto) => structuredClone(reglas.filter((r) => r.proyecto === proyecto)),
    async agregarFreno(proyecto, texto) {
      if (!texto.trim()) throw { tipo: "TextoVacio" };
      if (reglas.some((r) => r.proyecto === proyecto && r.texto === texto.trim())) throw { tipo: "YaEsta" };
      const regla: Regla = { id: ++ultima, proyecto, clase: "Freno", texto: texto.trim(), creada: Date.now() };
      reglas.push(regla);
      return { ...regla };
    },
    async quitarRegla(id) {
      reglas = reglas.filter((r) => r.id !== id);
    },
    versionInstalada: async () => "0.1.1",
    buscarVersion: async () => (escena === "actualizacion" ? { version: "0.1.2", notas: t.novedades } : null),
    actualizar: async () => false,
    ajustes: async () => ({ ...ajustes }),
    async cambiarAjustes(nuevos) {
      ajustes = { ...nuevos };
    },
    banco: async () => banco,
    async crearBanco() {
      banco = "Abierto";
    },
    async abrirBanco() {
      banco = "Abierto";
    },
    async cerrarBanco() {
      banco = "Cerrado";
    },
    cambiarMaestra: async () => undefined,
    async borrarBanco() {
      [banco, credenciales] = ["SinCrear", []];
    },
    ...simularAislamiento(),
    credenciales: async () => [...credenciales],
    async guardarCredencial({ id, sitio, usuario, nota }) {
      const una: Credencial = { id: id ?? String(Date.now()), sitio, usuario, nota, cambiada: Date.now() };
      credenciales = [...credenciales.filter((c) => c.id !== id), una];
      return una;
    },
    async borrarCredencial(id) {
      credenciales = credenciales.filter((c) => c.id !== id);
    },
    entrarCon: async (solicitud) => resolver(solicitud, true),
    ventanasAbiertas: async () => t.ventanas.map(([app, titulo], i) => ({ id: i + 1, app: app!, titulo: titulo!, con_sesiones: app === "Firefox" })),
    prestarVentana: async (solicitud, ventana) => {
      const hilo = pendientes.find((s) => s.id === solicitud)?.hilo;
      const [app, titulo] = t.ventanas[ventana - 1]!;
      if (hilo !== undefined) prestadas.set(hilo, { app: app!, titulo: titulo!, tomada: false, ultimo: null, recorte: null });
      await resolver(solicitud, true);
    },
    escritorioDeIa: async (hilo) => prestadas.get(hilo) ?? null,
    recorteDeIa: async () => new ArrayBuffer(0),
    tomarEscritorio: async (hilo, tomada) => {
      const suya = prestadas.get(hilo);
      if (suya) prestadas.set(hilo, { ...suya, tomada });
    },
    quitarVentana: async (hilo) => void prestadas.delete(hilo),
    respaldos: async () => [...respaldos],
    async respaldar() {
      const nuevo: Respaldo = { nombre: `${Date.now()}-pedido.sqlite`, cuando: Date.now(), clase: "Pedido", tamano: 4_300_000 };
      respaldos = [nuevo, ...respaldos];
      return nuevo;
    },
    async borrarRespaldo(nombre) {
      respaldos = respaldos.filter((r) => r.nombre !== nombre);
    },
    guardarRespaldoEn: async () => true,
    volverARespaldo: async () => undefined,
    escuchar(cb) {
      oyentes.add(cb);
      return () => void oyentes.delete(cb);
    },
  };
}

/** El primer proyecto trae una pregunta, dos ajustes activos y uno apagado. */
function aprendizajeSimulado() {
  const desde = Date.now() - 9 * 86_400_000;
  const uno = (id: number, que: Aprendido["ajustes"][number]["que"], situacion: Aprendido["ajustes"][number]["situacion"], casos: number) => ({ id, que, situacion, casos, desde });
  const vacio = (): Aprendido => ({ pausa: false, ajustes: [], por_saber: [], hacen_falta: 30, a_ciegas: [] });
  const proyectos = new Map<number, Aprendido>([
    [
      1,
      {
        ...vacio(),
        ajustes: [
          uno(1, { tipo: "Programa", dato: { ia: "Codex", cansada: "Claude" } }, "Pregunta", 3),
          uno(2, { tipo: "Documenta", dato: { ia: "Antigravity" } }, "Activo", 20),
          uno(3, { tipo: "Prefiere", dato: { ia: "Codex", modelo: "gpt", esfuerzo: "medium" } }, "Activo", 3),
          uno(4, { tipo: "Documenta", dato: { ia: "Codex" } }, "Apagado", 12),
        ],
        por_saber: [
          { ia: "Claude", modelo: "opus", casos: 7 },
          { ia: "Codex", modelo: "gpt", casos: 5 },
        ],
      },
    ],
  ]);
  const de = (proyecto: number) => {
    const suyo = proyectos.get(proyecto) ?? vacio();
    proyectos.set(proyecto, suyo);
    return suyo;
  };
  const buscar = (id: number) => {
    for (const p of proyectos.values()) {
      const ajuste = p.ajustes.find((a) => a.id === id);
      if (ajuste) return { p, ajuste };
    }
    throw { tipo: "NoExiste" };
  };
  const quitar = (p: Aprendido, id: number) => void (p.ajustes = p.ajustes.filter((a) => a.id !== id));
  return {
    aprendido: async (proyecto: number) => structuredClone(de(proyecto)),
    async responderAjuste(id: number, si: boolean) {
      const { p, ajuste } = buscar(id);
      if (ajuste.situacion !== "Pregunta") throw { tipo: "YaResuelto" };
      if (si) Object.assign(ajuste, { situacion: "Activo", desde: Date.now() });
      else quitar(p, id);
    },
    deshacerAjuste: async (id: number) => quitar(buscar(id).p, id),
    pausarAprendizaje: async (proyecto: number, pausa: boolean) => void (de(proyecto).pausa = pausa),
    borrarAprendizaje: async (proyecto: number) => void proyectos.set(proyecto, { ...vacio(), pausa: de(proyecto).pausa }),
  };
}

/** Turnos inventados de los últimos 30 días, sumados como lo haría el módulo. */
function consumoSimulado(vacio: boolean) {
  let sumado = 0;
  const anterior: Omit<Hallazgo, "sumados"> = { anteriores: [{ ia: "Claude", sesiones: 5, turnos: 12, desde: Date.now() - 40 * 86_400_000, hasta: Date.now() - 4 * 86_400_000, tokens: 2_600_000 }], saltados: 0 };
  const modelos = [
    { ia: "Claude", modelo: "opus", precio: 9 },
    { ia: "Claude", modelo: "sonnet", precio: 3 },
    { ia: "Codex", modelo: "gpt", precio: 4 },
    { ia: "Antigravity", modelo: "gemini", precio: 0 },
    { ia: "OpenCode", modelo: "qwen3", precio: 0 },
  ] as const;
  const tareas: Tarea[] = ["Implementar", "Diseno", "Revisar", "Documentar", "Depurar"];
  let turnos = (vacio ? [] : Array.from({ length: 90 }, (_, i) => i)).map((i) => {
    const cuando = new Date();
    cuando.setDate(cuando.getDate() - (i % 29));
    cuando.setHours(9 + ((i * 7) % 11), 0, 0, 0);
    const { ia, modelo, precio } = modelos[i % modelos.length]!;
    return { proyecto: i % 5 ? 1 : 2, hilo: i % 5 ? 1 : 2, ia, modelo, precio, tarea: tareas[i % tareas.length]!, cuando, peso: 1 + (i % 6) };
  });
  const pausados = new Set<number>();
  type Turno = (typeof turnos)[number];
  const sumar = (lista: Turno[]): Suma => {
    const s: Suma = { turnos: 0, anteriores: 0, sin_tokens: 0, entrada_nueva: 0, cache_leida: 0, cache_escrita: null, salida: 0, trabajo: 0, espera_permiso: 0, espera_cuota: 0, reloj: 0, equivalente: 0, ahorro_cache: 0, sin_precio: 0, estimado: false };
    for (const { ia, precio, peso } of lista) {
      s.turnos++;
      s.entrada_nueva! += 9_000 * peso;
      s.cache_leida! += 180_000 * peso;
      if (ia !== "Antigravity") s.cache_escrita = (s.cache_escrita ?? 0) + 12_000 * peso;
      s.salida! += 6_000 * peso;
      s.trabajo += 90_000 * peso;
      s.espera_permiso += peso === 6 ? 240_000 : 0;
      s.reloj += 80_000 * peso;
      s.equivalente += precio * 30_000 * peso;
      s.ahorro_cache += precio * 90_000 * peso;
      if (precio) s.estimado = true;
      else s.sin_precio++;
    }
    return s;
  };
  const dentro = ({ proyecto, hilo, desde, hasta }: Filtro) =>
    turnos.filter(
      (t) =>
        (proyecto === null || t.proyecto === proyecto) &&
        (hilo === null || t.hilo === hilo) &&
        (desde === null || t.cuando.getTime() >= desde) &&
        (hasta === null || t.cuando.getTime() < hasta),
    );
  const dos = (n: number) => String(n).padStart(2, "0");
  const claves: Record<Por, (t: Turno) => string> = {
    Ia: (t) => t.ia,
    Modelo: (t) => t.modelo,
    Esfuerzo: (t) => (t.peso > 3 ? "high" : "medium"),
    Tarea: (t) => t.tarea,
    Proyecto: (t) => String(t.proyecto),
    Hilo: (t) => String(t.hilo),
    Dia: (t) => `${t.cuando.getFullYear()}-${dos(t.cuando.getMonth() + 1)}-${dos(t.cuando.getDate())}`,
    Hora: (t) => dos(t.cuando.getHours()),
  };
  return {
    async consumo(filtro: Filtro, por: Por): Promise<Informe> {
      const lista = dentro(filtro);
      const grupos = new Map<string, Turno[]>();
      for (const t of lista) grupos.set(claves[por](t), [...(grupos.get(claves[por](t)) ?? []), t]);
      return {
        total: sumar(lista),
        filas: [...grupos].sort(([a], [b]) => a.localeCompare(b)).map(([clave, suyos]) => ({ clave, suma: sumar(suyos) })),
        precios: lista.some((t) => t.precio) ? "2026-12-23" : null,
      };
    },
    async usos(filtro: Filtro): Promise<InformeDeUsos> {
      const lista = dentro(filtro);
      // Qué se usó, en uno de cada cuántos turnos, y qué parte de sus tokens le toca.
      const cosas: { clase: ClaseDeUso; nombre: string; plugin: string | null; cada: number; parte: number; subagente?: string; herramientas?: [string, number][] }[] = [
        { clase: "Skill", nombre: textos.simulado.nombreSkill, plugin: null, cada: 2, parte: 0.6 },
        { clase: "Skill", nombre: "facturas", plugin: "tienda", cada: 3, parte: 0.3 },
        { clase: "Plugin", nombre: "tienda", plugin: null, cada: 3, parte: 0.4 },
        { clase: "Conector", nombre: "Inventario", plugin: null, cada: 3, parte: 0.2, herramientas: [["buscar_pedidos", 31], ["crear_pedido", 9]] },
        { clase: "Conector", nombre: "Malacate", plugin: null, cada: 7, parte: 0.1, herramientas: [["delegar", 13]] },
        { clase: "Subagente", nombre: "Explore", plugin: null, cada: 4, parte: 0.2, subagente: "Explore" },
      ];
      const medir = (suyos: Turno[], parte: number): SumaDeUso => {
        const con = suyos.filter((t) => t.ia !== "Antigravity");
        const s = sumar(con);
        const de = (n: number | null) => (con.length && n !== null ? Math.round(n * parte) : null);
        return { veces: suyos.reduce((n, t) => n + Math.ceil(t.peso / 2), 0), fallas: 0, turnos: suyos.length, sin_tokens: suyos.length - con.length, sin_salida: 0, entrada_nueva: de(s.entrada_nueva), cache_leida: de(s.cache_leida), cache_escrita: de(s.cache_escrita), salida: de(s.salida), equivalente: Math.round(s.equivalente * parte), sin_precio: 0, estimado: s.estimado };
      };
      const filas = cosas.flatMap(({ clase, nombre, plugin, cada, parte, subagente = null, herramientas = [] }) => {
        const suyos = lista.filter((t, i) => i % cada === 0 && (clase !== "Subagente" || t.ia === "Claude"));
        if (!suyos.length) return [];
        const quienes = new Map<string, Turno[]>();
        for (const t of suyos) quienes.set(`${t.hilo} ${t.ia}`, [...(quienes.get(`${t.hilo} ${t.ia}`) ?? []), t]);
        const partes = [...quienes.values()].map((de) => ({ proyecto: de[0]!.proyecto, hilo: de[0]!.hilo, ia: de[0]!.ia, subagente, suma: medir(de, parte) }));
        return [{ clase, nombre, plugin, suma: medir(suyos, parte), partes, herramientas }];
      });
      return { turnos: lista.length, sin_anotar: lista.length ? 4 : 0, filas, precios: lista.some((t) => t.precio) ? "2026-12-23" : null };
    },
    exportarConsumo: async (_filtro: Filtro) => true,
    buscarConsumoAnterior: async () => ({ ...anterior, sumados: sumado }),
    sumarConsumoAnterior: async () => ({ ...anterior, sumados: (sumado = 12) }),
    quitarConsumoAnterior: async () => void (sumado = 0),
    consumoEnPausa: async (proyecto: number) => pausados.has(proyecto),
    async pausarConsumo(proyecto: number, pausa: boolean) {
      if (pausa) pausados.add(proyecto);
      else pausados.delete(proyecto);
    },
    async borrarConsumo(proyecto: number | null) {
      turnos = turnos.filter((t) => proyecto !== null && t.proyecto !== proyecto);
    },
  };
}
