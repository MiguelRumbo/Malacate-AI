import { Fragment, useCallback, useEffect, useRef, useState } from "react";
import type { Abierto, Ajustes as DatosAjustes, Comparacion, Corrida, CuotaDeIa, Ensayo, Estado, EstadoExtension, Extension, Fondo, Hilo, Ia, Proteccion, Proyecto, Revisor, Solicitud, VersionNueva, Encadenado, Tras } from "./contratos";
import { useVigias } from "./modulos/agenda/useVigias";
import { Vigilar } from "./modulos/agenda/Vigilar";
import { Agenda, type Suyo } from "./modulos/agenda/Agenda";
import { Actualizacion } from "./modulos/ajustes/Actualizacion";
import { Aislamiento, Escudo } from "./modulos/aislamiento/Aislamiento";
import { Ajustes } from "./modulos/ajustes/Ajustes";
import { AjustesProyecto, type ParteDelProyecto } from "./modulos/ajustes/AjustesProyecto";
import { Aprendizaje } from "./modulos/aprendizaje/Aprendizaje";
import { useAprendido } from "./modulos/aprendizaje/useAprendido";
import { Consumo } from "./modulos/consumo/Consumo";
import { Credenciales } from "./modulos/credenciales/Credenciales";
import { Entrar } from "./modulos/credenciales/Entrar";
import { Comparar } from "./modulos/comparaciones/Comparar";
import { Ensayar } from "./modulos/comparaciones/Ensayar";
import { Bases } from "./modulos/bases/Bases";
import { Docker } from "./modulos/docker/Docker";
import { Extensiones, ICONOS } from "./modulos/extensiones/Extensiones";
import { Contexto } from "./modulos/contexto/Contexto";
import { useRecuerdos } from "./modulos/contexto/useRecuerdos";
import { Integraciones } from "./modulos/capacidades/Integraciones";
import { Oficios } from "./modulos/agentes/Oficios";
import { useAgentes } from "./modulos/agentes/useAgentes";
import { Agentes } from "./modulos/delegacion/Agentes";
import { GitHub, type Elegido, type Encargo } from "./modulos/github/GitHub";
import { Publicar } from "./modulos/github/Publicar";
import { Nube } from "./modulos/nube/Nube";
import { esPrincipal, nombreCopia, nombreHilo, Trabajo } from "./modulos/git/Trabajo";
import { AbrirHilo } from "./modulos/hilos/AbrirHilo";
import { Acciones } from "./modulos/hilos/Acciones";
import { Conversacion } from "./modulos/hilos/Conversacion";
import { otroCamino } from "./modulos/hilos/otroCamino";
import { EnMarcha } from "./modulos/hilos/EnMarcha";
import { Encadenados, useEncadenados } from "./modulos/hilos/Encadenados";
import { enMarcha, marcaDe, ordenar } from "./ui/estados";
import { Entregar } from "./modulos/hilos/Entregar";
import { Librerias } from "./modulos/hilos/Librerias";
import { RamaDelHilo } from "./modulos/hilos/RamaDelHilo";
import { detenido, Necesita } from "./modulos/hilos/Necesita";
import { Buscar } from "./modulos/hilos/Buscar";
import { AvisoListo } from "./modulos/hilos/AvisoListo";
import { PanelHilo, PESTANAS_PANEL, type PestanaPanel } from "./PanelHilo";
import { Traer } from "./modulos/hilos/Traer";
import { Resguardo } from "./modulos/hilos/Resguardo";
import { Trato } from "./modulos/hilos/trato";
import { Controles } from "./modulos/motores/Controles";
import { GuiaCli } from "./modulos/motores/GuiaCli";
import { ListaMotores } from "./modulos/motores/ListaMotores";
import { sinCuota } from "./modulos/motores/cuotas";
import { useGastos } from "./modulos/motores/gasto";
import { Motores } from "./modulos/motores/Motores";
import { eleccionValida, nombreModelo, puede, usable, type Eleccion } from "./modulos/motores/eleccion";
import { Relevo } from "./modulos/motores/Relevo";
import { Suelta } from "./modulos/motores/Suelta";
import { comoVa, pide, sigue } from "./modulos/pipelines/palabras";
import { ElegirVentana } from "./modulos/escritorio/ElegirVentana";
import { EscritorioIa } from "./modulos/escritorio/EscritorioIa";
import { PaginaIa } from "./modulos/navegador/PaginaIa";
import { VerCorrida } from "./modulos/pipelines/VerCorrida";
import { Pipelines } from "./modulos/pipelines/Pipelines";
import { useCorridas } from "./modulos/pipelines/useCorridas";
import { LineaPermiso, Permisos } from "./modulos/permisos/Permisos";
import { Reglas } from "./modulos/permisos/Reglas";
import { AgregarProyecto, SinProyectos } from "./modulos/proyectos/AgregarProyecto";
import { ArchivosDeIa } from "./modulos/instrucciones/ArchivosDeIa";
import { useArchivosDeIa } from "./modulos/instrucciones/useArchivosDeIa";
import { Corregir } from "./modulos/reparto/Corregir";
import { Reparto } from "./modulos/reparto/Reparto";
import { Respuesta } from "./modulos/reparto/Respuesta";
import { sugerirNivel, sugerirTarea } from "./modulos/reparto/sugerir";
import { Repositorios } from "./modulos/proyectos/Repositorios";
import { BarraProyectos } from "./modulos/proyectos/BarraProyectos";
import type { Motor, Puente } from "./puente";
import { Activity, ArrowLeft, Blocks, Calendar, ChartColumn, CloudUpload, Download, GitBranchPlus, GitPullRequestArrow, Inbox, PanelRight, Plug, Search, Settings } from "lucide-react";
import { explicar, textos } from "./textos/es";
import { visible } from "./ui/BloqueGrana";
import { Boton } from "./ui/Boton";
import { Menu } from "./ui/Menu";
import { Pestanas } from "./ui/Pestanas";
import { recordado, recordar } from "./ui/recordar";
import { Simbolo } from "./ui/Simbolo";
import { useAhora } from "./ui/useAhora";
import "./ui/Campo.css";
import "./App.css";

const ANCHO_CON_PANEL = 1280;

type Datos = { proyectos: Proyecto[]; hilos: Hilo[] };
type Cuotas = Partial<Record<Ia, CuotaDeIa>>;
export const VISTAS = ["hilo", "trabajo", "contexto", "github", "publicar", "nube", "reparto", "agentes", "integraciones", "instrucciones", "aprendizaje", "pipelines", "nuevo", "comparar", "ensayar", "necesita", "marcha", "agenda", "extensiones", "docker", "bases", "motores", "consumo", "proyecto", "ajustes"] as const;
export type Vista = (typeof VISTAS)[number];
/** Las partes del proyecto elegido. */
const PESTANAS = (["hilo", "trabajo", "contexto", "github", "equipo", "pipelines", "proyecto"] as const).map((id) => ({ id, nombre: textos.pestanas[id] }));

const VISTA_DE: Record<Extension, Vista> = { Docker: "docker", Bases: "bases" };

const PARTES_EQUIPO = (["reparto", "agentes", "integraciones", "instrucciones", "aprendizaje"] as const).map((id) => ({ id, nombre: textos.equipo[id] }));
const MODOS = ["Plan", "Preguntar", "Auto", "SinFreno"] as const;

const porIa = (lista: CuotaDeIa[]): Cuotas => Object.fromEntries(lista.map((c) => [c.ia, c]));

const agregarA = <T extends { id: number }>(lista: T[], uno: T) =>
  lista.some((x) => x.id === uno.id) ? lista.map((x) => (x.id === uno.id ? uno : x)) : [...lista, uno];

/** El aviso de una pregunta sin responder, también para quien no ve el punto. */
const ConPregunta = ({ nombre, que }: { nombre: string; que: string }) => (
  <>
    {nombre}
    <span className="app-pregunta" aria-hidden="true" />
    <span className="solo-lectores">{que}</span>
  </>
);

/** Los que trae hechos cada CLI. */
const REVISORES: Record<Ia, Revisor[]> = { Claude: ["Codigo", "Seguridad"], Codex: ["Codigo"], Antigravity: [], OpenCode: [], Copilot: [] };

/** `agregando` y `vista` eligen qué se abre primero; solo los usa el modo de navegador. */
export function App({ puente, agregando = false, vista: inicial = "hilo" }: { puente: Puente; agregando?: boolean; vista?: Vista }) {
  const [datos, setDatos] = useState<Datos | null>(null);
  // Revisar las IAs tarda segundos: lo demás no las espera. `null` mientras se revisan.
  const [motores, setMotores] = useState<Motor[] | null>(null);
  const [fallo, setFallo] = useState<string | null>(null);
  // Lo que dicen los avisos manda sobre lo que se pidió antes.
  const [estados, setEstados] = useState<Record<number, Estado>>({});
  const [pendientes, setPendientes] = useState<Solicitud[]>([]);
  const resueltos = useRef(new Set<number>());
  const conocidos = useRef<Solicitud[]>([]);
  conocidos.current = pendientes;
  const [elegido, setElegido] = useState<number | null>(null);
  // Por proyecto, el hilo abierto. Sin nada, el principal.
  const [abiertos, setAbiertos] = useState<Record<number, number>>({});
  const [formulario, setFormulario] = useState(agregando);
  const [elecciones, setElecciones] = useState<Record<number, Partial<Eleccion>>>({});
  const [vista, setVista] = useState<Vista>(inicial);
  const [proteccion, setProteccion] = useState<{ proyecto: number; es: Proteccion } | null>(null);
  const [parteDelProyecto, setParteDelProyecto] = useState<ParteDelProyecto>("permisos");
  /** Los ajustes generales abren en la guía para instalar las IAs. */
  const [aGuia, setAGuia] = useState(false);
  const [cuotas, setCuotas] = useState<Cuotas>({});
  const { gastos, ponerTope } = useGastos(puente);
  // En una ventana angosta taparía la conversación.
  const [panel, setPanel] = useState(() => window.innerWidth >= ANCHO_CON_PANEL);
  const [ampliado, setAmpliado] = useState(false);
  // La última pestaña del panel de cada proyecto.
  const [pestanas, setPestanas] = useState<Record<number, PestanaPanel>>({});
  const [fondo, setFondo] = useState<Fondo>("Liso");
  const [conGitHub, setConGitHub] = useState(true);
  const [conVista, setConVista] = useState(true);
  const [conComparar, setConComparar] = useState(true);
  const [conPipelines, setConPipelines] = useState(true);
  const [conCapacidades, setConCapacidades] = useState(true);
  const [conTerminal, setConTerminal] = useState(true);
  const [conNube, setConNube] = useState(false);
  const [conAgenda, setConAgenda] = useState(true);
  const [extensiones, setExtensiones] = useState<EstadoExtension[]>([]);
  const [corridaAbierta, setCorridaAbierta] = useState<number | null>(null);
  // Las que faltan por elegir, de todos los proyectos.
  const [comparaciones, setComparaciones] = useState<Comparacion[]>([]);
  // La que se ve. Recién elegida ya no está en la lista y trae quién era quién.
  const [comparada, setComparada] = useState<number | null>(null);
  const [resuelta, setResuelta] = useState<Comparacion | null>(null);
  const [repaso, setRepaso] = useState(false);
  const [ensayo, setEnsayo] = useState<Ensayo | null>(null);
  const lecturas = useRef(new Map<number, number>());
  // Por proyecto, el pull request o issue abierto.
  const [enGitHub, setEnGitHub] = useState<Record<number, Elegido>>({});
  const [repoGitHub, setRepoGitHub] = useState<Record<number, string | null>>({});
  const [encargo, setEncargo] = useState<Encargo | null>(null);
  const [conAgente, setConAgente] = useState<number | null>(null);
  // Uno que acabó mientras la persona veía otra cosa.
  const [listo, setListo] = useState<number | null>(null);
  const avisados = useRef(new Set<number>());
  const ahora = useAhora();
  const vigias = useVigias(puente);
  // Hilos cuya copia nació sin sus archivos grandes.
  const [conLfs, setConLfs] = useState<number[]>([]);
  /** El hilo que se está por terminar o juntar con el proyecto. */
  const [entregando, setEntregando] = useState<number | null>(null);
  // El hilo con el que se abre Consumo; sin él, el proyecto elegido entero.
  const [consumoHilo, setConsumoHilo] = useState<number | null>(null);
  const borradores = useRef(new Map<number, string>());
  const [buscaSola, setBuscaSola] = useState(false);
  const [versionNueva, setVersionNueva] = useState<VersionNueva | null>(null);
  const [viendoVersion, setViendoVersion] = useState(false);

  const releerPendientes = useCallback(async () => {
    const antes = new Set(conocidos.current.map((s) => s.id));
    const lista = await puente.permisosPendientes();
    setPendientes((ahora) =>
      // Se conservan las que llegaron por aviso mientras se pedía la lista.
      ahora.filter((s) => !antes.has(s.id)).reduce(agregarA, lista.filter((s) => !resueltos.current.has(s.id))),
    );
  }, [puente]);

  const revisarIas = useCallback(
    () => void puente.motores().then(setMotores, (e) => setFallo(explicar(e))),
    [puente],
  );

  const alAjustar = useCallback((a: DatosAjustes) => {
    setFondo(a.fondo);
    setConGitHub(a.github);
    setConVista(a.vista);
    setConComparar(a.comparar);
    setConPipelines(a.pipelines);
    setConCapacidades(a.capacidades);
    setConTerminal(a.terminal);
    setConNube(a.nube);
    setConAgenda(a.agenda);
    setBuscaSola(a.buscar_versiones && a.github);
  }, []);

  // Sin red o sin sesión no se molesta: eso solo lo cuenta «Buscar ahora».
  useEffect(() => {
    if (!buscaSola) return;
    let vivo = true;
    const buscar = () => {
      puente.buscarVersion().then((v) => vivo && setVersionNueva(v), () => {});
      puente.actualizarBalanceador().catch(() => {});
    };
    buscar();
    const reloj = setInterval(buscar, 6 * 3_600_000);
    return () => {
      vivo = false;
      clearInterval(reloj);
    };
  }, [puente, buscaSola]);

  const releerComparaciones = useCallback(
    async (proyecto: number) => {
      const esta = (lecturas.current.get(proyecto) ?? 0) + 1;
      lecturas.current.set(proyecto, esta);
      const suyas = await puente.comparaciones(proyecto);
      // Otra lectura posterior ya dice lo mismo o más.
      if (esta === lecturas.current.get(proyecto)) setComparaciones((c) => [...c.filter((x) => x.proyecto !== proyecto), ...suyas]);
    },
    [puente],
  );

  const cargar = useCallback(async () => {
    setFallo(null);
    revisarIas();
    // Lo que ya llegó por aviso es más nuevo. Sin cuotas, lo demás sigue funcionando.
    void puente.ajustes().then(alAjustar, () => {});
    void puente.extensiones().then(setExtensiones, () => {});
    void puente.cuotas().then((lista) => setCuotas((c) => ({ ...porIa(lista), ...c })), () => {});
    try {
      const [proyectos] = await Promise.all([puente.proyectos(), releerPendientes()]);
      const hilos = await Promise.all(proyectos.map((p) => puente.hiloPrincipal(p.id).then(() => puente.hilos(p.id))));
      hilos.flat().forEach((h) => h.sin_ver && avisados.current.add(h.id));
      setDatos({ proyectos, hilos: hilos.flat() });
      for (const p of proyectos) void releerComparaciones(p.id).catch(() => {});
    } catch (e) {
      setFallo(explicar(e));
    }
  }, [puente, releerPendientes, releerComparaciones, revisarIas, alAjustar]);

  const conHilo = useCallback(
    async (proyecto: Proyecto) => {
      const hilo = await puente.hiloPrincipal(proyecto.id);
      setDatos((d) => d && { ...d, proyectos: agregarA(d.proyectos, proyecto), hilos: agregarA(d.hilos, hilo) });
    },
    [puente],
  );

  useEffect(() => {
    // Primero escuchar, después pedir.
    const dejar = puente.escuchar((aviso) => {
      if (aviso.tipo === "HiloEstado") setEstados((e) => ({ ...e, [aviso.dato.hilo]: aviso.dato.estado }));
      else if (aviso.tipo === "Comparacion") void releerComparaciones(aviso.dato.proyecto).catch(() => {});
      else if (aviso.tipo === "Hilo") {
        const nuevo = aviso.dato;
        setEstados((e) => ({ ...e, [nuevo.id]: nuevo.estado }));
        if (!nuevo.sin_ver) avisados.current.delete(nuevo.id);
        else if (nuevo.padre === null && !avisados.current.has(nuevo.id)) {
          avisados.current.add(nuevo.id);
          setListo(nuevo.id);
        }
        setDatos((d) => d && { ...d, hilos: nuevo.situacion === "Vaciado" ? d.hilos.filter((h) => h.id !== nuevo.id) : agregarA(d.hilos, nuevo) });
      } else if (aviso.tipo === "Cuota") setCuotas((c) => ({ ...c, [aviso.dato.ia]: aviso.dato }));
      else if (aviso.tipo === "HiloEvento") {
        const { hilo, evento } = aviso.dato;
        const { contenido } = evento;
        const ia = contenido.tipo === "Inicio" ? contenido.dato.ia : null;
        // Con cada pedazo de respuesta no: se dibujaría todo otra vez.
        if (ia || contenido.tipo === "Mensaje" || contenido.tipo === "Agregado" || contenido.tipo === "Encargo" || contenido.tipo === "Fin" || contenido.tipo === "Interrumpido")
          setDatos(
            (d) =>
              d && {
                ...d,
                hilos: d.hilos.map((h) => (h.id === hilo ? { ...h, movido: evento.cuando, ...(ia && { ia, antes: h.ia && h.ia !== ia ? h.ia : h.antes }) } : h)),
              },
          );
        // Un relevo que no pidió la persona olvida lo que había elegido; el modo se queda.
        if (evento.contenido.tipo === "Relevo" && evento.contenido.dato.por_que !== "APeticion")
          setElecciones((es) => ({ ...es, [hilo]: { modo: es[hilo]?.modo } }));
      } else if (aviso.tipo === "Permiso") setPendientes((p) => agregarA(p, aviso.dato));
      else if (aviso.tipo === "PermisoResuelto") {
        resueltos.current.add(aviso.dato.id);
        setPendientes((p) => p.filter((s) => s.id !== aviso.dato.id));
      } else if (aviso.tipo === "Proyecto") void conHilo(aviso.dato).catch((e) => setFallo(explicar(e)));
    });
    void cargar();
    return dejar;
  }, [puente, cargar, conHilo, releerComparaciones]);

  const proyecto = datos?.proyectos.find((p) => p.id === elegido) ?? datos?.proyectos[0];
  const hilosDe = (p: Proyecto) =>
    (datos?.hilos ?? []).filter((h) => h.proyecto === p.id).map((h) => ({ ...h, estado: estados[h.id] ?? h.estado }));
  const hilos = proyecto ? hilosDe(proyecto) : [];
  const hilo = hilos.find((h) => h.id === abiertos[proyecto!.id] && h.situacion !== "EnPapelera") ?? hilos.find(esPrincipal);
  /** Todavía no tiene carpeta: no hay cambios, terminal ni nada que publicar. */
  const traido = hilo?.situacion === "Traido";

  const deProyecto = proyecto?.id;
  useEffect(() => {
    if (deProyecto === undefined) return;
    let vivo = true;
    puente.aislamiento(deProyecto).then((es) => vivo && setProteccion({ proyecto: deProyecto, es }), () => undefined);
    return () => void (vivo = false);
  }, [puente, deProyecto]);

  // Lo que la persona tiene delante ya no está «sin ver».
  const sinVer = vista === "hilo" && !formulario && hilo?.sin_ver ? hilo.id : null;
  useEffect(() => {
    if (sinVer === null) return;
    setListo((l) => (l === sinVer ? null : l));
    const ver = () => {
      if (document.visibilityState === "visible") void puente.visto(sinVer).catch(() => {});
    };
    ver();
    document.addEventListener("visibilitychange", ver);
    return () => document.removeEventListener("visibilitychange", ver);
  }, [puente, sinVer]);

  const modeloDe = useCallback((ia: Ia, id: string | null) => nombreModelo(motores ?? [], ia, id), [motores]);

  const avisoFallo = fallo && (
    <div className="app-fallo" role="alert">
      <p>
        {textos.fallo.cargar} {fallo}
      </p>
      <Boton onClick={() => void cargar()}>{textos.fallo.reintentar}</Boton>
    </div>
  );

  const enBarra = (h: Hilo) => h.copia !== null && h.padre === null && (h.situacion === "Abierto" || h.situacion === "Terminado" || h.situacion === "Traido");
  const nombreDe = (h: Hilo): string => {
    if (h.padre === null) return h.copia === null ? textos.necesita.chat : nombreHilo(h);
    const padre = datos?.hilos.find((x) => x.id === h.padre);
    return textos.equipo.ayudanteDe(padre ? nombreDe(padre) : textos.necesita.chat, nombreHilo(h));
  };
  const encadenados = useEncadenados(puente, (datos?.proyectos ?? []).map((p) => p.id));
  const nombreTras = (tras: Tras): string => {
    if (tras.tipo === "Parte") return `«${visible(tras.dato)}»`;
    const hilo = tras.tipo === "Hilo" && datos?.hilos.find((h) => h.id === tras.dato);
    const otro = tras.tipo === "Encadenado" && encadenados.find((e) => e.id === tras.dato);
    return hilo ? `«${nombreDe(hilo)}»` : otro ? `«${visible(otro.titulo)}»` : textos.encadenados.otro;
  };
  const enEspera = (lista: Encadenado[]) => lista.length > 0 && <Encadenados puente={puente} lista={lista} nombreDe={nombreTras} alAbierto={(a) => alAbiertos([a])} />;
  const deHilo = (id: number) => pendientes.filter((s) => s.hilo === id);
  const enPanel = () => ordenar(hilos.filter(enBarra).map((h) => ({ hilo: h, nombre: nombreHilo(h), ...marcaDe(h, deHilo(h.id)[0]) })));
  const delPlan = (propuesta: number) => enPanel().filter((h) => h.hilo.propuesta === propuesta);
  const pedir = (solicitudes: Solicitud[]) => (
    <Permisos
      puente={puente}
      solicitudes={solicitudes}
      releer={releerPendientes}
      elegirVentana={(s, para, alNegar) => <ElegirVentana puente={puente} solicitud={s} para={para} alNegar={alNegar} releer={releerPendientes} />}
      entrar={(s, dato, alNegar) => <Entrar puente={puente} solicitud={s} {...dato} alNegar={alNegar} releer={releerPendientes} />}
    />
  );
  const esperan = (datos?.proyectos ?? []).flatMap((p) =>
    hilosDe(p)
      .filter((h) => deHilo(h.id).length > 0 || (detenido(h) && (esPrincipal(h) || h.situacion === "Abierto")))
      .map((h) => ({ hilo: h, nombre: nombreDe(h), proyecto: p.nombre, permisos: pedir(deHilo(h.id)) })),
  );
  const enLista = comparaciones.map((c) => {
    const piden = pendientes.filter((s) => c.piden.some((p) => p.id === s.id));
    return {
      id: c.id,
      clave: `comparar-${c.id}`,
      donde: textos.comparar.donde(datos?.proyectos.find((p) => p.id === c.proyecto)?.nombre ?? ""),
      nombre: visible(c.titulo),
      deProyecto: c.proyecto,
      proyecto: datos?.proyectos.find((p) => p.id === c.proyecto)?.nombre ?? "",
      piden: piden.length,
      permisos: pedir(piden),
      marca: piden.length ? ("teNecesita" as const) : c.en_marcha ? ("trabajando" as const) : ("sinVer" as const),
      texto: piden.length ? textos.comparar.pide : c.en_marcha ? textos.estados.trabajando : textos.comparar.lista,
      alAbrir: () => verComparacion(c.proyecto, c.id),
    };
  });
  const corridas = useCorridas(puente, (datos?.proyectos ?? []).map((p) => p.id));
  /** Lo que una corrida espera y con qué se resuelve, donde se vea. */
  const verCorrida = (c: Corrida) => (
    <VerCorrida
      key={`corrida-${c.id}`}
      puente={puente}
      corrida={c}
      hilo={datos?.hilos.find((h) => h.id === c.hilo)}
      permisos={(id) => pedir(deHilo(id))}
      alVerCambios={(id) => {
        verHiloDe(id);
        verPestana(c.proyecto, "cambios");
        setAmpliado(true);
      }}
      alPublicar={(id) => {
        verHiloDe(id);
        setVista("publicar");
      }}
      alCambiar={() => corridas.releer(c.proyecto)}
    />
  );
  const corridasQuePiden = corridas.lista.filter(pide).map((c) => {
    const suyo = datos?.proyectos.find((p) => p.id === c.proyecto)?.nombre ?? "";
    return {
      clave: `corrida-${c.id}`,
      nombre: visible(c.titulo),
      proyecto: suyo,
      donde: textos.pipelines.donde(suyo),
      permisos: verCorrida(c),
      alAbrir: () => {
        setElegido(c.proyecto);
        setFormulario(false);
        setCorridaAbierta(c.id);
        setVista("pipelines");
      },
    };
  });
  const vigiasQuePiden = vigias.flatMap((v) => {
    const suyo = datos?.hilos.find((h) => h.id === v.hilo);
    if (v.estado === "Mirando" || !suyo) return [];
    return {
      clave: `vigia-${v.hilo}`,
      nombre: nombreHilo(suyo),
      proyecto: datos?.proyectos.find((p) => p.id === v.proyecto)?.nombre ?? "",
      donde: textos.vigia.numero(v.numero),
      texto: textos.vigia.estado[v.estado](v.veces),
      permisos: <Boton onClick={() => void puente.soltarPull(v.hilo).catch((e) => setFallo(explicar(e)))}>{textos.vigia.dejar}</Boton>,
      alAbrir: () => verHilo(suyo),
    };
  });
  const cuantos = vigiasQuePiden.length + corridasQuePiden.length + enLista.reduce((n, c) => n + c.piden, 0) + esperan.reduce((n, { hilo }) => n + Math.max(1, deHilo(hilo.id).length), 0);
  const marchando = ordenar(
    (datos?.proyectos ?? []).flatMap((p) =>
      hilosDe(p)
        .filter(enMarcha)
        .map((h) => ({ hilo: h, nombre: nombreDe(h), proyecto: p.nombre, ...marcaDe(h, deHilo(h.id)[0]) })),
    ),
  );
  const marchanDos = enLista.filter((c) => c.marca !== "sinVer");
  const delHilo = pendientes.filter((s) => s.hilo === hilo?.id);
  const enEquipo = vista === "reparto" || vista === "agentes" || vista === "integraciones" || vista === "instrucciones" || vista === "aprendizaje";
  const aprendizaje = useAprendido(puente, proyecto?.id, vista === "aprendizaje" || vista === "nuevo");
  const { datos: aprendido, error: sinAprendido } = aprendizaje;
  const memoria = useRecuerdos(puente, proyecto?.id);
  const agentes = useAgentes(puente, proyecto?.id);
  const archivosDeIa = useArchivosDeIa(puente, proyecto?.id, vista === "instrucciones");
  const porInterpretar = !!archivosDeIa.datos?.por_interpretar.length && !archivosDeIa.datos.dijo_no;
  const hayPregunta = !!aprendido?.ajustes.some((a) => a.situacion === "Pregunta");
  /** Lo que espera respuesta en cada parte. «Equipo» las reúne. */
  const espera: Record<string, string | false> = { aprendizaje: hayPregunta && textos.aprendizaje.hayPregunta, instrucciones: porInterpretar && textos.instrucciones.hay };
  espera.equipo = espera.aprendizaje || espera.instrucciones!;
  const marcada = <T extends string>(opciones: readonly { id: T; nombre: string }[]) =>
    opciones.map((o) => {
      const que = espera[o.id];
      return que ? { id: o.id, nombre: <ConPregunta nombre={o.nombre} que={que} /> } : o;
    });
  // Lo que la persona siempre elige, para el formulario de un hilo nuevo.
  const preferida =
    !aprendido || aprendido.pausa || sinAprendido
      ? undefined
      : aprendido.ajustes.flatMap((a) => (a.situacion === "Activo" && a.que.tipo === "Prefiere" ? [a.que.dato] : []))[0];

  const elegir = (id: number, cambio: Partial<Eleccion>) => setElecciones((es) => ({ ...es, [id]: { ...es[id], ...cambio } }));

  /** Por qué esa IA no puede trabajar en ese proyecto, aunque esté lista. */
  const porQueNo = (proyecto: number, ia: Ia) => (proteccion?.proyecto === proyecto && proteccion.es.no_abren.find(([cual]) => cual === ia)?.[1]) || null;

  /** Las IAs como están en ese proyecto: la que ahí no puede trabajar no ofrece nada. */
  const motoresEn = (proyecto: number) => motores?.map((m) => (porQueNo(proyecto, m.ia) ? { ...m, modos: [] } : m)) ?? null;

  function caja(proyecto: Proyecto, hilo: Hilo, ultima: Ia | null, sugerida?: Partial<Eleccion> & { ia: Ia }) {
    const { ias, modo } = proyecto.reglas;
    const motores = motoresEn(proyecto.id);
    const suya = elecciones[hilo.id];
    // La sugerida vale hasta que la persona elige IA, modelo o esfuerzo.
    const puesto = !!sugerida && suya?.ia === undefined && ias.includes(sugerida.ia) && puede(motores?.find((m) => m.ia === sugerida.ia), suya?.modo ?? modo);
    const elegida = puesto ? { ...sugerida, ...suya } : suya;
    // Mientras se revisan las IAs ya se puede escribir: elige el reparto.
    if (!motores) return { ia: ultima ?? ias[0]!, eleccion: { ia: null, modelo: null, esfuerzo: null, modo: elegida?.modo ?? modo }, controles: null, puesto, aquiNo: null };
    // Acceso completo solo se ofrece donde la persona lo encendió, en Ajustes.
    const ofrecidos = modo === "SinFreno" ? motores : motores.map((m) => ({ ...m, modos: m.modos.filter((x) => x !== "SinFreno") }));
    const { ia, motor, eleccion } = eleccionValida(ofrecidos, ias, ultima, modo, elegida);
    const es = proteccion?.proyecto === proyecto.id ? proteccion.es : null;
    // Sin ningún bloqueo en el equipo, Copilot está como las demás, y eso ya se dice aparte.
    const deEstas = ia === "Antigravity" || (ia === "Copilot" && es?.soporte.tipo === "Real");
    const suelta = deEstas && es?.nivel === "Abierto" && es.sin_ellas.some(([cual]) => cual === ia);
    const controles = motor && eleccion && (
      <>
        {suelta && <Suelta key={`${proyecto.id}.${ia}`} proyecto={proyecto.id} ia={ia} />}
        <Controles
          motores={ofrecidos}
          ias={ias}
          motor={motor}
          eleccion={eleccion}
          alElegir={(cambio) => elegir(hilo.id, "ia" in cambio ? { ...elegida, ...cambio } : cambio)}
        />
      </>
    );
    return { ia, eleccion, controles, puesto, aquiNo: motor?.version ? porQueNo(proyecto.id, ia) : null };
  }

  /** Las que pueden seguir si la actual se detiene; las que tienen cuota, primero. */
  const relevos = (proyecto: Proyecto) =>
    proyecto.reglas.ias
      .filter((ia) => motoresEn(proyecto.id)?.some((m) => m.ia === ia && usable(m)))
      .map((ia) => ({ ia, conCuota: !sinCuota(cuotas[ia], ahora) }))
      .sort((a, b) => Number(b.conCuota) - Number(a.conCuota));

  /** Las que pueden trabajar sin cambiar nada. */
  const paraLeer = (proyecto: Proyecto) =>
    relevos(proyecto)
      .map(({ ia }) => ia)
      .filter((ia) => motores?.some((m) => m.ia === ia && m.modos.includes("Plan")));

  /** Los que traen las CLI que se pueden usar. Solo miran: van en Plan. */
  const revisores = (proyecto: Proyecto) =>
    paraLeer(proyecto)
      .flatMap((ia) => REVISORES[ia].map((cual) => ({ ia, cual })));

  /** Lo que la tarjeta de una propuesta puede ofrecer. */
  function paraPropuesta({ id, reglas: { ias, modo } }: Proyecto) {
    const motores = motoresEn(id);
    // Acceso completo solo se ofrece donde la persona lo encendió.
    const ofrecidos = (motores ?? []).map((m) => ({ ...m, modos: m.modos.filter((x) => x !== "SinFreno" || modo === "SinFreno") }));
    const usables = ias.filter((ia) => ofrecidos.some((m) => m.ia === ia && usable(m)));
    return {
      modo,
      ias: usables,
      modos: (ia: Ia | null) => MODOS.filter((x) => ofrecidos.some((m) => (ia ? m.ia === ia : usables.includes(m.ia)) && m.modos.includes(x))),
      // Mientras se revisan las IAs ya se puede abrir: elige el reparto.
      eleccion: (ia: Ia | null, pedido: (typeof MODOS)[number]) =>
        motores ? eleccionValida(ofrecidos, ias, null, modo, { ia, modo: pedido }).eleccion : { ia, modelo: null, esfuerzo: null, modo: pedido },
    };
  }

  async function actualizarCuotas() {
    await puente.actualizarCuotas();
    const lista = await puente.cuotas();
    setCuotas((c) => ({ ...c, ...porIa(lista) }));
  }

  const [buscando, setBuscando] = useState(false);
  const [salto, setSalto] = useState<{ hilo: number; turno: number } | null>(null);
  const alHilo = () => setVista("hilo");
  const verGuia = () => {
    setAGuia(true);
    setVista("ajustes");
  };

  /** Lo que ya avisó el motor es más nuevo que la respuesta: no se pisa. */
  const siFalta = (todos: Hilo[], nuevo: Hilo) => (todos.some((h) => h.id === nuevo.id) ? todos : [...todos, nuevo]);

  function abrirHilo(nuevo: Hilo, estrena: boolean) {
    setDatos((d) => d && { ...d, hilos: siFalta(d.hilos, nuevo) });
    setAbiertos((a) => ({ ...a, [nuevo.proyecto]: nuevo.id }));
    if (estrena) borradores.current.set(nuevo.id, textos.trabajo.borrador);
    alHilo();
  }

  const nuevoHilo = (agente: number | null = null) => {
    setEncargo(null);
    setConAgente(agente);
    setVista("nuevo");
  };

  function verComparacion(proyecto: number, id: number) {
    setElegido(proyecto);
    setFormulario(false);
    setResuelta(null);
    setRepaso(false);
    setComparada(id);
    setVista("comparar");
  }

  const alPrincipal = (id: number) => setAbiertos(({ [id]: _, ...resto }) => resto);

  function verHilo(h: Hilo) {
    setAmpliado(false);
    setElegido(h.proyecto);
    setFormulario(false);
    setAbiertos(({ [h.proyecto]: _, ...resto }) => (esPrincipal(h) ? resto : { ...resto, [h.proyecto]: h.id }));
    alHilo();
  }

  function alAbierto({ hilo, con_lfs }: Abierto, puesta?: Partial<Eleccion>) {
    // El modo y la IA que eligió siguen en el hilo.
    setElecciones(({ [-hilo.proyecto]: elegida, ...es }) => (puesta || elegida ? { ...es, [hilo.id]: puesta ?? elegida! } : es));
    if (con_lfs) setConLfs((l) => [...l, hilo.id]);
    abrirHilo(hilo, false);
  }

  function alAbiertos(nuevos: Abierto[]) {
    setDatos((d) => d && { ...d, hilos: nuevos.reduce((todos, a) => siFalta(todos, a.hilo), d.hilos) });
    setConLfs((l) => [...l, ...nuevos.filter((a) => a.con_lfs).map((a) => a.hilo.id)]);
  }

  const pestanaDe = (id: number) => pestanas[id] ?? PESTANAS_PANEL.find((x) => x === recordado(`pestana.${id}`)) ?? "detalles";

  function verPestana(id: number, cual: PestanaPanel) {
    setPanel(true);
    setPestanas((p) => ({ ...p, [id]: cual }));
    recordar(`pestana.${id}`, cual);
  }

  const deRama = (rama: string | null) => hilos.find((h) => h.padre === null && h.situacion === "Abierto" && h.copia && rama === `hilo/${h.copia.split(/[\\/]/).at(-1)}`);

  /** Lo que se pidió en GitHub llega a la caja del hilo que ya trabaja en esa rama, o al formulario de uno nuevo. */
  function pasar(pedido: Encargo) {
    const suyo = deRama(pedido.rama);
    if (!suyo) {
      setEncargo(pedido);
      setConAgente(null);
      setVista("nuevo");
      return;
    }
    const antes = borradores.current.get(suyo.id);
    borradores.current.set(suyo.id, antes?.trim() ? `${antes}\n\n${pedido.texto}` : pedido.texto);
    verHilo(suyo);
  }

  const nombreDelProyecto = (h: Hilo) => datos?.proyectos.find((p) => p.id === h.proyecto)?.nombre ?? "";

  function irAProyecto(id: number) {
    setElegido(id);
    setFormulario(false);
    alPrincipal(id);
    alHilo();
  }

  const verHiloDe = (id: number) => {
    const suyo = datos?.hilos.find((h) => h.id === id);
    if (suyo) verHilo(suyo);
  };

  /** Lo que la agenda dice de un hilo que abrió, esté en el proyecto que esté. */
  function deAgenda(id: number): Suyo | undefined {
    const suyo = datos?.hilos.find((h) => h.id === id);
    if (!suyo || suyo.situacion === "EnPapelera") return undefined;
    const hilo = { ...suyo, estado: estados[id] ?? suyo.estado };
    const corrida = corridas.lista.find((c) => c.hilo === id && sigue(c));
    return { ...(corrida ? comoVa(corrida, hilo) : marcaDe(hilo, deHilo(id)[0])), ia: hilo.ia, alVer: () => verHilo(hilo) };
  }

  /** Si publicar era el paso que le faltaba a una corrida, con esto acaba. */
  async function acabarCorrida(deProyecto: number, hilo: number) {
    for (const { id, hilo: suyo, estado } of await puente.corridas(deProyecto))
      if (suyo === hilo && estado.tipo === "Espera" && estado.dato.que === "Publicar") await puente.aprobarCorrida(id, estado.dato.huella);
    await corridas.releer(deProyecto);
  }

  const alGuardado = (p: Proyecto) => setDatos((d) => d && { ...d, proyectos: agregarA(d.proyectos, p) });

  function principal() {
    if (vista === "ajustes")
      return (
        <Ajustes
          puente={puente}
          alVolver={alHilo}
          alCambiar={alAjustar}
          alEncontrar={setVersionNueva}
          alVerVersion={() => setViendoVersion(true)}
          key={String(aGuia)}
          empieza={aGuia ? "ias" : "hilos"}
          proyecto={proyecto && visible(proyecto.nombre)}
          alVerProyecto={() => {
            setFormulario(false);
            setVista("proyecto");
          }}
          contrasenas={<Credenciales puente={puente} />}
          ias={<GuiaCli motores={motores} alRevisar={revisarIas} />}
        />
      );
    if (vista === "extensiones") return <Extensiones puente={puente} lista={extensiones} alCambiar={setExtensiones} alAjustar={alAjustar} alAbrir={(cual) => setVista(VISTA_DE[cual])} />;
    if (vista === "docker") return <Docker puente={puente} />;
    if (vista === "bases") return <Bases puente={puente} />;
    if (vista === "motores")
      return (
        <Motores
          motores={motores}
          cuotas={cuotas}
          gastos={gastos}
          alPonerTope={ponerTope}
          actualizar={actualizarCuotas}
          alVolver={alHilo}
          alVerGuia={verGuia}
          panel={
            proyecto && (
              <Relevo
                key={proyecto.id}
                puente={puente}
                proyecto={proyecto}
                motores={motores}
                alGuardado={alGuardado}
              />
            )
          }
        />
      );
    if (datos && vista === "necesita") return <Necesita hilos={esperan} alAbrir={verHilo} aparte={[...enLista.filter((c) => c.piden > 0).map((c) => ({ ...c, texto: undefined })), ...corridasQuePiden, ...vigiasQuePiden]} />;
    if (datos && vista === "marcha") return <EnMarcha hilos={marchando} alAbrir={verHilo} aparte={marchanDos} despues={enEspera(encadenados)} />;
    if (!datos) return avisoFallo || <p className="app-cargando">{textos.hilo.cargando}</p>;
    if (formulario)
      return (
        <AgregarProyecto
          puente={puente}
          ias={motores && motores.filter(usable).map((m) => m.ia)}
          alRevisar={revisarIas}
          alVerGuia={verGuia}
          alCancelar={() => setFormulario(false)}
          alAgregado={(nuevo) =>
            void conHilo(nuevo).then(
              () => {
                setElegido(nuevo.id);
                setFormulario(false);
                // Si trae archivos para las IAs, es lo primero que se le enseña.
                void puente.archivosDeIa(nuevo.id).then((d) => setVista(d.archivos.length ? "instrucciones" : "hilo"), alHilo);
              },
              (e) => {
                setFormulario(false);
                setFallo(explicar(e));
              },
            )
          }
        />
      );
    if (vista === "agenda")
      return (
        <Agenda
          puente={puente}
          proyectos={datos.proyectos}
          proyecto={proyecto?.id ?? null}
          modosDe={(p) => paraPropuesta(p).modos(null)}
          hiloDe={deAgenda}
          conPipelines={conPipelines}
          encendida={conAgenda}
          ahora={ahora}
        />
      );
    if (vista === "consumo")
      return (
        <Consumo
          key={`${proyecto?.id} ${consumoHilo}`}
          puente={puente}
          proyectos={datos.proyectos}
          hilos={datos.hilos}
          proyecto={proyecto?.id ?? null}
          hilo={consumoHilo}
          nombreDe={nombreDe}
          nombreModelo={(id) => (motores ?? []).flatMap((m) => m.modelos).find((m) => m.id === id)?.nombre ?? id}
          alIr={(id) => {
            setElegido(id);
            setVista("hilo");
          }}
        />
      );
    if (!proyecto || !hilo) return avisoFallo || <SinProyectos alAgregar={() => setFormulario(true)} />;
    if (vista === "nuevo") {
      const principal = hilos.find(esPrincipal) ?? hilo;
      // Todavía no existe: sus elecciones se guardan aparte.
      const { eleccion, controles, puesto } = caja(proyecto, { ...principal, id: -proyecto.id }, null, preferida);
      return (
        <AbrirHilo
          key={`${proyecto.id} ${encargo?.titulo} ${conAgente}`}
          agentes={agentes.lista.filter((a) => a.encendido)}
          conAgente={conAgente}
          puente={puente}
          proyecto={proyecto}
          inicial={encargo && { titulo: encargo.titulo, objetivo: encargo.texto, repositorio: encargo.repositorio, pull: encargo.pull }}
          principal={principal.id}
          eleccion={eleccion}
          controles={controles}
          proponer={sugerirTarea}
          pesar={sugerirNivel}
          quienLoHaria={(suya) => <Respuesta eleccion={suya} nombreModelo={modeloDe} />}
          puesto={puesto}
          rivales={conComparar && eleccion ? paraPropuesta(proyecto).ias.filter((ia) => puede(motores?.find((m) => m.ia === ia), eleccion.modo)) : []}
          anteriores={[
            ...hilos.filter((h) => h.copia && h.padre === null && h.situacion === "Abierto").map((h) => ({ tras: { tipo: "Hilo" as const, dato: h.id }, nombre: nombreDe(h) })),
            ...encadenados.filter((e) => e.proyecto === proyecto.id).map((e) => ({ tras: { tipo: "Encadenado" as const, dato: e.id }, nombre: visible(e.titulo) })),
          ]}
          alEncadenado={() => {
            verHilo(principal);
            verPestana(proyecto.id, "detalles");
          }}
          alComparar={(c) => {
            setEncargo(null);
            setComparaciones((todas) => agregarA(todas, c));
            verComparacion(c.proyecto, c.id);
          }}
          // Lo que se veía puesto sigue en el hilo.
          alAbierto={(abierto) => alAbierto(abierto, puesto && eleccion ? eleccion : undefined)}
          alCancelar={() => {
            setEncargo(null);
            alHilo();
          }}
        />
      );
    }
    if (vista === "ensayar" && ensayo) {
      const { modo, ias } = paraPropuesta(proyecto);
      return (
        <Ensayar
          puente={puente}
          proyecto={proyecto.id}
          ensayo={ensayo}
          ias={ias.filter((ia) => puede(motores?.find((m) => m.ia === ia), modo))}
          modo={modo}
          alComparar={(c) => {
            setComparaciones((todas) => agregarA(todas, c));
            verComparacion(c.proyecto, c.id);
          }}
          alCancelar={() => setVista("contexto")}
        />
      );
    }
    if (vista === "comparar") {
      const cual = resuelta ?? comparaciones.find((c) => c.id === comparada);
      if (!cual)
        return (
          <div className="proyectos-centro">
            <p>{textos.comparar.noEsta}</p>
            <Boton onClick={alHilo}>{textos.comparar.volver}</Boton>
          </div>
        );
      return (
        <Comparar
          key={cual.id}
          puente={puente}
          comparacion={cual}
          proyecto={datos.proyectos.find((p) => p.id === cual.proyecto)?.nombre ?? ""}
          permisos={enLista.find((c) => c.id === cual.id)?.permisos}
          repaso={repaso}
          alElegido={(c) => {
            setResuelta(c);
            setComparaciones((todas) => todas.filter((x) => x.id !== c.id));
          }}
          alVolver={alHilo}
          alVerHilo={verHiloDe}
        />
      );
    }
    if (vista === "publicar" && hilo.copia)
      return (
        <Publicar
          key={hilo.id}
          puente={puente}
          hilo={hilo.id}
          nombre={nombreHilo(hilo)}
          alVolver={alHilo}
          alPublicado={(numero, repositorio) => {
            void acabarCorrida(proyecto.id, hilo.id).catch(() => {});
            setRepoGitHub((r) => ({ ...r, [proyecto.id]: repositorio }));
            if (numero) setEnGitHub((g) => ({ ...g, [proyecto.id]: { tipo: "pull", numero } }));
            setVista("github");
          }}
        />
      );
    if (vista === "nube" && conNube && hilo.copia)
      return (
        <Nube
          key={hilo.id}
          puente={puente}
          proyecto={proyecto.id}
          hilo={hilo.id}
          nombre={nombreHilo(hilo)}
          alVolver={alHilo}
          alMandado={() => {
            alHilo();
            verPestana(proyecto.id, "terminal");
          }}
        />
      );
    const cabecera = (
      <header className="app-cabecera">
        <h1 title={visible(proyecto.nombre)}>{proyecto.nombre}</h1>
        <Pestanas
          etiqueta={textos.pestanas.etiqueta}
          opciones={marcada(PESTANAS.filter((p) => (conGitHub || p.id !== "github") && (p.id !== "pipelines" || conPipelines || corridas.lista.some((c) => c.proyecto === proyecto.id && sigue(c))))).map((p) => (p.id === "contexto" && memoria.recuerdos.length ? { id: p.id, nombre: <ConPregunta nombre={textos.pestanas.contexto} que={textos.memoria.hay} /> } : p))}
          valor={enEquipo ? "equipo" : (vista as (typeof PESTANAS)[number]["id"])}
          alElegir={(v) => {
            // «Conversación» es la del proyecto, aunque hubiera un hilo abierto.
            if (v === "hilo") alPrincipal(proyecto.id);
            setVista(v === "equipo" ? "reparto" : v);
          }}
        />
        {proteccion?.proyecto === proyecto.id && (
          <Escudo
            proteccion={proteccion.es}
            alAbrir={() => {
              setParteDelProyecto("aislamiento");
              setVista("proyecto");
            }}
          />
        )}
        <Boton className="app-nuevo" onClick={() => nuevoHilo()}>
          <GitBranchPlus size={16} aria-hidden="true" /> {textos.abrirHilo.abrir}
        </Boton>
        {vista === "hilo" && !panel && !traido && (
          <Boton className="app-entorno" aria-label={textos.panel.ver} title={textos.panel.ver} onClick={() => setPanel(true)}>
            <PanelRight size={16} aria-hidden="true" />
          </Boton>
        )}
      </header>
    );
    if (vista === "proyecto")
      return (
        <>
          {cabecera}
          <AjustesProyecto
            nombre={visible(proyecto.nombre)}
            parte={parteDelProyecto}
            alElegir={setParteDelProyecto}
            permisos={<Reglas key={proyecto.id} puente={puente} proyecto={proyecto} abierto={proteccion?.proyecto === proyecto.id && proteccion.es.nivel === "Abierto"} alGuardado={alGuardado} />}
            aislamiento={<Aislamiento key={proyecto.id} puente={puente} proyecto={proyecto} alCambiar={(es) => setProteccion({ proyecto: proyecto.id, es })} />}
          />
        </>
      );
    if (vista === "contexto")
      return (
        <>
          {cabecera}
          <Contexto
            key={proyecto.id}
            puente={puente}
            proyecto={proyecto}
            {...memoria}
            nombreDe={(id) => {
              const suyo = datos.hilos.find((h) => h.id === id);
              return suyo ? nombreDe(suyo) : null;
            }}
            alEnsayar={
              conComparar
                ? (cual) => {
                    setEnsayo(cual);
                    setVista("ensayar");
                  }
                : null
            }
            alVerComparacion={(id) => void puente.unaComparacion(id).then((c) => {
              setRepaso(true);
              setComparada(id);
              setResuelta(c);
              setVista("comparar");
            }, (e) => setFallo(explicar(e)))}
          />
        </>
      );
    if (vista === "github" && conGitHub) {
      const cual = repoGitHub[proyecto.id] ?? null;
      const repositorio = cual && proyecto.otros.includes(cual) ? cual : null;
      return (
        <>
          {cabecera}
          <GitHub
            key={`${proyecto.id} ${repositorio}`}
            puente={puente}
            proyecto={proyecto.id}
            repositorio={repositorio}
            otros={
              proyecto.otros.length > 0 && (
                <Menu
                  etiqueta={textos.repositorios.cual}
                  valor={repositorio ?? ""}
                  opciones={[proyecto.carpeta, ...proyecto.otros].map((c, i) => ({ id: i ? c : "", nombre: c.split(/[\\/]/).at(-1)! }))}
                  alElegir={(c) => {
                    setRepoGitHub((r) => ({ ...r, [proyecto.id]: c || null }));
                    setEnGitHub(({ [proyecto.id]: _, ...resto }) => resto);
                  }}
                />
              )
            }
            elegido={enGitHub[proyecto.id] ?? null}
            alElegir={(cual) => setEnGitHub((g) => ({ ...g, [proyecto.id]: cual }))}
            alPasar={pasar}
            vigilar={(pull) => {
              const suyo = conAgenda && deRama(pull.rama);
              return suyo && <Vigilar puente={puente} hilo={suyo} nombre={nombreHilo(suyo)} numero={pull.numero} vigia={vigias.find((v) => v.hilo === suyo.id)} />;
            }}
          />
        </>
      );
    }
    if (vista === "pipelines")
      return (
        <>
          {cabecera}
          <Pipelines
            key={`${proyecto.id} ${corridaAbierta}`}
            puente={puente}
            proyecto={proyecto}
            corridas={corridas.lista.filter((c) => c.proyecto === proyecto.id)}
            releer={corridas.releer}
            hilos={hilos}
            modos={paraPropuesta(proyecto).modos(null)}
            ahora={ahora}
            encendido={conPipelines}
            abierta={corridaAbierta}
            permisos={(id) => pedir(deHilo(id))}
            alVerHilo={verHiloDe}
            alVerCambios={(id) => {
              verHiloDe(id);
              verPestana(proyecto.id, "cambios");
              setAmpliado(true);
            }}
            alPublicar={(id) => {
              verHiloDe(id);
              setVista("publicar");
            }}
          />
        </>
      );
    if (enEquipo)
      return (
        <>
          {cabecera}
          <Pestanas juntas etiqueta={textos.equipo.etiqueta} opciones={marcada(PARTES_EQUIPO)} valor={vista} alElegir={setVista} />
          {vista === "reparto" ? (
            <Reparto key={proyecto.id} puente={puente} proyecto={proyecto} motores={motores} nombreModelo={modeloDe} alGuardado={alGuardado} />
          ) : vista === "integraciones" ? (
            <Integraciones key={proyecto.id} puente={puente} proyecto={proyecto.id} ias={proyecto.reglas.ias} instaladas={motores?.filter((m) => m.version).map((m) => m.ia) ?? []} apagadas={!conCapacidades} alVerGuia={verGuia} />
          ) : vista === "instrucciones" ? (
            <ArchivosDeIa
              key={proyecto.id}
              puente={puente}
              proyecto={proyecto}
              leido={archivosDeIa}
              ias={paraLeer(proyecto)}
              ahora={ahora}
              alCambiarAgentes={() => void agentes.releer()}
            />
          ) : vista === "aprendizaje" ? (
            <Aprendizaje key={proyecto.id} puente={puente} proyecto={proyecto} leido={aprendizaje} nombreModelo={modeloDe} />
          ) : (
            <Fragment key={proyecto.id}>
              <Oficios
                puente={puente}
                proyecto={proyecto.id}
                ias={proyecto.reglas.ias}
                agentes={agentes}
                hilos={hilos}
                nombreDe={nombreDe}
                pideDe={(id) => deHilo(id)[0]}
                alPedir={(a) => nuevoHilo(a.id)}
                alVer={verHilo}
              />
              <Agentes puente={puente} usables={paraPropuesta(proyecto).ias} hilos={hilos} nombreDe={nombreDe} nombreModelo={modeloDe} alVer={verHilo} />
            </Fragment>
          )}
        </>
      );
    if (vista === "trabajo")
      return (
        <>
          {cabecera}
          <Trabajo
            key={proyecto.id}
            puente={puente}
            proyecto={proyecto}
            hilos={hilos}
            alAbrir={abrirHilo}
            alCrear={() => nuevoHilo()}
            nombreDe={nombreDe}
            alVer={verHilo}
            alVerCambios={(h) => {
              verHilo(h);
              verPestana(h.proyecto, "cambios");
              setAmpliado(true);
            }}
            pideDe={(id) => deHilo(id)[0]}
            ahora={ahora}
            traer={<Traer key={proyecto.id} puente={puente} proyecto={proyecto} ahora={ahora} />}
            repositorios={<Repositorios key={proyecto.id} puente={puente} proyecto={proyecto} alGuardado={alGuardado} />}
            acciones={(h, nombre, alHecho) => <Acciones puente={puente} hilo={h} nombre={nombre} alHecho={alHecho} />}
          />
        </>
      );
    return (
      <>
        {cabecera}
        {!esPrincipal(hilo) && (
          <div className="app-copia">
            <Boton
              aria-label={hilo.padre === null ? textos.trabajo.volver : textos.equipo.volver}
              title={hilo.padre === null ? textos.trabajo.volver : textos.equipo.volver}
              onClick={() => verHilo(hilos.find((h) => h.id === hilo.padre) ?? hilos.find(esPrincipal)!)}
            >
              <ArrowLeft size={16} aria-hidden="true" />
            </Boton>
            <div>
              <strong>{hilo.padre !== null ? nombreDe(hilo) : hilo.titulo ? nombreHilo(hilo) : nombreCopia({ carpeta: hilo.copia! })}</strong>
              <small>
                {traido ? textos.traer.cabecera : <>{textos.trabajo.hilo(proyecto.nombre)} <RamaDelHilo key={hilo.id} puente={puente} hilo={hilo} /></>}
              </small>
              {(hilo.situacion === "Terminado" || hilo.situacion === "Archivado") && (
                <small>{hilo.situacion === "Terminado" ? textos.abrirHilo.entregado : textos.abrirHilo.archivado}</small>
              )}
              {conLfs.includes(hilo.id) && <small>{textos.abrirHilo.conLfs}</small>}
            </div>
            <span className="app-entregar">
              {traido && (
                <Boton title={textos.traer.quitarDetalle} onClick={() => void puente.borrarHilo(hilo.id).then(() => verHilo(hilos.find(esPrincipal)!), (e) => setFallo(explicar(e)))}>
                  {textos.traer.quitar}
                </Boton>
              )}
              {conGitHub && hilo.padre === null && !traido && hilo.situacion !== "Archivado" && hilo.estado.tipo === "Listo" && (
                <Boton title={textos.publicar.botonDetalle} onClick={() => setVista("publicar")}>
                  <GitPullRequestArrow size={16} aria-hidden="true" /> {textos.publicar.boton}
                </Boton>
              )}
              {conNube && conGitHub && conTerminal && hilo.padre === null && !traido && hilo.situacion !== "Archivado" && hilo.estado.tipo === "Listo" && (
                <Boton title={textos.nube.botonDetalle} onClick={() => setVista("nube")}>
                  <CloudUpload size={16} aria-hidden="true" /> {textos.nube.boton}
                </Boton>
              )}
              {hilo.padre === null && hilo.situacion === "Abierto" && hilo.ia && hilo.estado.tipo === "Listo" && (
                <Boton title={textos.abrirHilo.entregarDetalle} onClick={() => setEntregando(hilo.id)}>
                  {textos.abrirHilo.entregar}
                </Boton>
              )}
              {hilo.padre === null && (hilo.situacion === "Terminado" || hilo.situacion === "Archivado") && hilo.estado.tipo === "Listo" && (
                <Boton title={textos.juntar.botonDetalle} onClick={() => setEntregando(hilo.id)}>
                  {textos.juntar.boton}
                </Boton>
              )}
            </span>
          </div>
        )}
        {entregando === hilo.id && <Entregar key={hilo.id} puente={puente} hilo={hilo} alCerrar={() => setEntregando(null)} />}
        {hilo.copia && !traido && <Librerias key={`librerias-${hilo.id}`} puente={puente} hilo={hilo} conTerminal={conTerminal} alVerTerminal={() => verPestana(proyecto.id, "terminal")} />}
        {avisoFallo}
        <div className="app-hilo">
          <Resguardo key={hilo.id}>
            <Trato.Provider value={{ puente, hilo: hilo.id, ...paraPropuesta(proyecto), alAbiertos, alVer: verHiloDe, delPlan, esperan: encadenados.filter((e) => e.proyecto === proyecto.id), nombreTras, abriendo: proyecto.reglas.hilos === "Solo" && hilo.estado.tipo === "Trabajando" }}>
            <Conversacion
              puente={puente}
              hilo={hilo}
              caja={(ultima) => caja(proyecto, hilo, ultima)}
              relevos={relevos(proyecto)}
              permisos={
                <>
                  <PaginaIa key={hilo.id} puente={puente} hilo={hilo.id} trabaja={hilo.estado.tipo === "Trabajando" || hilo.estado.tipo === "EsperaPermiso"} />
                  <EscritorioIa key={`e${hilo.id}`} puente={puente} hilo={hilo.id} trabaja={hilo.estado.tipo === "Trabajando" || hilo.estado.tipo === "EsperaPermiso"} />
                  {pedir(delHilo)}
                  {corridas.lista.filter((c) => c.hilo === hilo.id && pide(c)).map(verCorrida)}
                </>
              }
              hayPermiso={delHilo.length > 0}
              nombreModelo={modeloDe}
              LineaPermiso={LineaPermiso}
              alRevisarIas={revisarIas}
              corregir={({ turno, ...hecho }) => (
                <Corregir
                  key={turno}
                  puente={puente}
                  proyecto={proyecto}
                  {...hecho}
                  otras={relevos(proyecto).map((r) => r.ia).filter((ia) => ia !== hecho.ia)}
                  nombreModelo={modeloDe}
                  alElegir={(cambio) => elegir(hilo.id, cambio)}
                  alGuardado={alGuardado}
                />
              )}
              alBifurcar={async (turno) => {
                const nombres = hilos.filter((h) => h.proyecto === hilo.proyecto).map((h) => h.titulo ?? "");
                alAbierto(await puente.bifurcar(hilo.id, turno, otroCamino(hilo.titulo ?? textos.bifurcar.principal, nombres)));
              }}
              donde={{ proyecto: visible(proyecto.nombre), hilo: esPrincipal(hilo) ? null : nombreDe(hilo) }}
              borrador={borradores.current.get(hilo.id) ?? ""}
              alEscribir={(texto) => borradores.current.set(hilo.id, texto)}
              salto={salto?.hilo === hilo.id ? salto.turno : null}
              alLlegar={() => setSalto(null)}
            />
            </Trato.Provider>
          </Resguardo>
          {panel && !traido && (
            <PanelHilo
              key={`panel-${hilo.id}`}
              puente={puente}
              proyecto={proyecto}
              hilo={hilo}
              pestana={pestanaDe(proyecto.id)}
              esperan={enEspera(encadenados.filter((e) => e.proyecto === proyecto.id))}
              cuantosEsperan={encadenados.filter((e) => e.proyecto === proyecto.id).length}
              conVista={conVista}
              conTerminal={conTerminal}
              alElegir={(cual) => verPestana(proyecto.id, cual)}
              ampliado={ampliado}
              alAmpliar={() => setAmpliado(!ampliado)}
              alCerrar={() => {
                setPanel(false);
                setAmpliado(false);
              }}
              envio={caja(proyecto, hilo, hilo.ia).eleccion}
              relevos={relevos(proyecto)}
              revisores={revisores(proyecto)}
              hilos={enPanel()}
              alVerHilo={verHilo}
              alVerConsumo={() => {
                setConsumoHilo(hilo.id);
                setVista("consumo");
              }}
            />
          )}
        </div>
      </>
    );
  }

  // Alt+1 a Alt+5: las pestañas del panel. `code`, porque en Mac esas teclas escriben otra cosa.
  const alPanel = vista === "hilo" && !formulario && proyecto ? proyecto.id : null;
  const elegirPestana = useRef(verPestana);
  elegirPestana.current = verPestana;
  useEffect(() => {
    if (alPanel === null) return;
    const tecla = (e: KeyboardEvent) => {
      const cual = e.altKey && !e.ctrlKey && !e.metaKey && PESTANAS_PANEL[Number(/^Digit([1-9])$/.exec(e.code)?.[1]) - 1];
      if (!cual || (cual === "navegador" && !conVista)) return;
      e.preventDefault();
      elegirPestana.current(alPanel, cual);
    };
    window.addEventListener("keydown", tecla);
    return () => window.removeEventListener("keydown", tecla);
  }, [alPanel, conVista]);

  useEffect(() => {
    const tecla = (e: KeyboardEvent) => {
      // En una terminal, Ctrl+K es suyo.
      if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey || e.key.toLowerCase() !== "k" || (e.target as Element).closest?.(".xterm")) return;
      e.preventDefault();
      setBuscando(true);
    };
    window.addEventListener("keydown", tecla);
    return () => window.removeEventListener("keydown", tecla);
  }, []);

  const abribles = (datos?.hilos ?? []).filter((h) => h.situacion !== "EnPapelera" && h.situacion !== "Vaciado");

  // El de una corrida acaba en cada paso: de eso avisa la corrida.
  const hiloListo = datos?.hilos.find((h) => h.id === listo && !corridas.lista.some((c) => c.hilo === h.id && sigue(c)));
  return (
    <div className="app" data-fondo={fondo}>
      <aside className="app-barra">
        <div className="app-marca">
          <Simbolo />
          {textos.app}
        </div>
        <nav className="app-accesos" aria-label={textos.barra.accesos}>
          <button type="button" aria-haspopup="dialog" aria-keyshortcuts="Control+K" onClick={() => setBuscando(true)}>
            <Search size={16} aria-hidden="true" />
            {textos.buscar.boton}
            <kbd>{textos.buscar.tecla}</kbd>
          </button>
          <button type="button" className={cuantos > 0 ? "urge" : undefined} aria-current={vista === "necesita" ? "page" : undefined} onClick={() => setVista("necesita")}>
            <Inbox size={16} aria-hidden="true" />
            {textos.necesita.titulo}
            {cuantos > 0 && <span aria-label={textos.necesita.cuantos(cuantos)}>{cuantos}</span>}
          </button>
          <button type="button" aria-current={vista === "marcha" ? "page" : undefined} onClick={() => setVista("marcha")}>
            <Activity size={16} aria-hidden="true" />
            {textos.enMarcha.titulo}
            {marchando.length + marchanDos.length > 0 && <span aria-label={textos.enMarcha.cuantos(marchando.length + marchanDos.length)}>{marchando.length + marchanDos.length}</span>}
          </button>
          <button
            type="button"
            aria-current={vista === "agenda" ? "page" : undefined}
            onClick={() => {
              setFormulario(false);
              setVista("agenda");
            }}
          >
            <Calendar size={16} aria-hidden="true" />
            {textos.agenda.titulo}
          </button>
          <button
            type="button"
            aria-current={vista === "integraciones" ? "page" : undefined}
            onClick={() => {
              setFormulario(false);
              setVista("integraciones");
            }}
          >
            <Plug size={16} aria-hidden="true" />
            {textos.equipo.integraciones}
          </button>
          <button type="button" aria-current={vista === "extensiones" ? "page" : undefined} onClick={() => setVista("extensiones")}>
            <Blocks size={16} aria-hidden="true" />
            {textos.extensiones.titulo}
          </button>
          {extensiones
            .filter((e) => e.encendida)
            .map(({ cual }) => {
              const Icono = ICONOS[cual];
              return (
                <button key={cual} type="button" className="app-extension" aria-current={vista === VISTA_DE[cual] ? "page" : undefined} onClick={() => setVista(VISTA_DE[cual])}>
                  <Icono size={16} aria-hidden="true" />
                  {textos.extensiones.nombres[cual]}
                </button>
              );
            })}
        </nav>
        <BarraProyectos
          proyectos={(datos?.proyectos ?? []).map((p) => {
            const suyos = hilosDe(p).map((h) => ({ hilo: h, nombre: esPrincipal(h) ? "" : nombreHilo(h), pide: deHilo(h.id)[0] }));
            return {
              proyecto: p,
              propios: suyos.filter(({ hilo: h }) => esPrincipal(h) || (h.padre !== null && h.situacion === "Abierto")),
              hilos: suyos.filter(({ hilo: h }) => enBarra(h)),
              comparaciones: enLista.filter((c) => c.deProyecto === p.id),
            };
          })}
          ahora={ahora}
          elegido={formulario ? null : (proyecto?.id ?? null)}
          hiloElegido={vista === "hilo" && hilo?.copia && hilo.padre === null ? hilo.id : null}
          alElegirHilo={verHilo}
          comparacionElegida={vista === "comparar" && !resuelta ? comparada : null}
          alElegirComparacion={verComparacion}
          alElegir={irAProyecto}
          alAgregar={() => {
            setFormulario(true);
            setVista("hilo");
          }}
        />
        <ListaMotores motores={motores} cuotas={cuotas} gastos={gastos} alAbrir={() => setVista("motores")} />
        {versionNueva && (
          <button type="button" className="app-ajustes app-version" aria-haspopup="dialog" onClick={() => setViendoVersion(true)}>
            <Download size={16} aria-hidden="true" />
            {textos.actualizaciones.aviso} <small>{versionNueva.version}</small>
          </button>
        )}
        <button
          type="button"
          className="app-ajustes app-consumo"
          aria-current={vista === "consumo" ? "page" : undefined}
          onClick={() => {
            setConsumoHilo(null);
            setFormulario(false);
            setVista("consumo");
          }}
        >
          <ChartColumn size={16} aria-hidden="true" />
          {textos.consumo.titulo}
        </button>
        <button type="button" className="app-ajustes" aria-current={vista === "ajustes" ? "page" : undefined} onClick={() => {
            setAGuia(false);
            setVista("ajustes");
          }}>
          <Settings size={16} aria-hidden="true" />
          {textos.ajustes.titulo}
        </button>
      </aside>
      <main className="app-hoja">{principal()}</main>
      {buscando && datos && (
        <Buscar
          puente={puente}
          ahora={ahora}
          lugares={[
            ...datos.proyectos.map((p) => ({ clave: `p${p.id}`, nombre: p.nombre, detalle: p.carpeta, alVer: () => irAProyecto(p.id) })),
            ...abribles.filter((h) => !esPrincipal(h)).map((h) => ({ clave: `h${h.id}`, nombre: nombreDe(h), detalle: nombreDelProyecto(h), alVer: () => verHilo(h) })),
          ]}
          nombreDe={(id) => {
            const suyo = abribles.find((h) => h.id === id);
            return !suyo ? null : esPrincipal(suyo) ? nombreDelProyecto(suyo) : `${nombreDe(suyo)} · ${nombreDelProyecto(suyo)}`;
          }}
          alVer={(id, turno) => {
            verHiloDe(id);
            setSalto({ hilo: id, turno });
          }}
          alCerrar={() => setBuscando(false)}
        />
      )}
      {viendoVersion && versionNueva && (
        <Actualizacion
          puente={puente}
          version={versionNueva}
          alCerrar={() => setViendoVersion(false)}
          alInstalar={() => {
            setViendoVersion(false);
            setVersionNueva(null);
          }}
        />
      )}
      {hiloListo && !(vista === "hilo" && hilo?.id === listo) && (
        <AvisoListo
          key={hiloListo.id}
          hilo={hiloListo}
          nombre={esPrincipal(hiloListo) ? (datos!.proyectos.find((p) => p.id === hiloListo.proyecto)?.nombre ?? "") : nombreHilo(hiloListo)}
          alAbrir={() => {
            setListo(null);
            verHilo(hiloListo);
          }}
          alCerrar={() => setListo(null)}
        />
      )}
    </div>
  );
}
