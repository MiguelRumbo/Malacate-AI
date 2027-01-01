import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import type { Abierto, Ajustes as DatosAjustes, Comparacion, Corrida, CuotaDeIa, Ensayo, Estado, EstadoExtension, Extension, Hilo, Ia, Proteccion, Proyecto, Revisor, Solicitud, VersionNueva, Encadenado, Tras } from "./contratos";
import { Barra } from "./Barra";
import { Contexto } from "./Contexto";
import { Entregar } from "./Entregar";
import { PermisosDelProyecto } from "./PermisosDelProyecto";
import { TusIas } from "./TusIas";
import { PARTES_HILO, VistaHilo, type ParteHilo } from "./VistaHilo";
import { useVigias } from "./modulos/agenda/useVigias";
import { Vigilar } from "./modulos/agenda/Vigilar";
import { Agenda, type Suyo } from "./modulos/agenda/Agenda";
import { Proxima } from "./modulos/agenda/Proxima";
import { Actualizacion } from "./modulos/ajustes/Actualizacion";
import { AvisoNube, useNube } from "./modulos/ajustes/AvisoNube";
import { Ajustes, type ParteDeAjustes } from "./modulos/ajustes/Ajustes";
import { Aprendizaje, LoAprendido } from "./modulos/aprendizaje/Aprendizaje";
import { useAprendido } from "./modulos/aprendizaje/useAprendido";
import { Consumo } from "./modulos/consumo/Consumo";
import { Credenciales } from "./modulos/credenciales/Credenciales";
import { Entrar } from "./modulos/credenciales/Entrar";
import { Comparar } from "./modulos/comparaciones/Comparar";
import { Ensayar } from "./modulos/comparaciones/Ensayar";
import { Bases } from "./modulos/bases/Bases";
import { Docker } from "./modulos/docker/Docker";
import { useRecuerdos } from "./modulos/contexto/useRecuerdos";
import { Integraciones } from "./modulos/capacidades/Integraciones";
import { Oficios } from "./modulos/agentes/Oficios";
import { useAgentes } from "./modulos/agentes/useAgentes";
import { Agentes } from "./modulos/delegacion/Agentes";
import { Escudo } from "./modulos/aislamiento/Aislamiento";
import { EnGitHub, type Elegido } from "./modulos/github/EnGitHub";
import { EnDetalle, type Encargo } from "./modulos/github/PullRequest";
import { esPrincipal, nombreHilo, Trabajo } from "./modulos/git/Trabajo";
import { AbrirHilo } from "./modulos/hilos/AbrirHilo";
import { Acciones } from "./modulos/hilos/Acciones";
import { otroCamino } from "./modulos/hilos/otroCamino";
import { EmpiezanDespues, Encadenados, useEncadenados } from "./modulos/hilos/Encadenados";
import { Escribir } from "./modulos/hilos/Escribir";
import { enMarcha, marcaDe, ordenar, type Marca } from "./ui/estados";
import { detenido, partes } from "./modulos/hilos/Interrumpido";
import { Buscar } from "./modulos/hilos/Buscar";
import { AvisosListos } from "./modulos/hilos/AvisoListo";
import { Traer } from "./modulos/hilos/Traer";
import { Resguardo } from "./modulos/hilos/Resguardo";
import { Trato } from "./modulos/hilos/trato";
import { Inicio, type Pide, type PorVer, type Solo } from "./modulos/inicio/Inicio";
import { Controles } from "./modulos/motores/Controles";
import { GuiaCli } from "./modulos/motores/GuiaCli";
import { MiniIas } from "./modulos/motores/MiniIas";
import { lleva, sinCuota } from "./modulos/motores/cuotas";
import { hora } from "./ui/hora";
import { useGastos } from "./modulos/motores/gasto";
import { TopeDelMes } from "./modulos/motores/TopeDelMes";
import { eleccionValida, nombreModelo, puede, usable, type Eleccion } from "./modulos/motores/eleccion";
import { Relevo } from "./modulos/motores/Relevo";
import { Suelta } from "./modulos/motores/Suelta";
import { comoVa, pide, sigue } from "./modulos/pipelines/palabras";
import { ElegirVentana } from "./modulos/escritorio/ElegirVentana";
import { EscritorioIa } from "./modulos/escritorio/EscritorioIa";
import { PaginaIa } from "./modulos/navegador/PaginaIa";
import { FranjaPasos } from "./modulos/pipelines/FranjaPasos";
import { VerCorrida } from "./modulos/pipelines/VerCorrida";
import { ResumenPipelines } from "./modulos/pipelines/ResumenPipelines";
import { Pipelines } from "./modulos/pipelines/Pipelines";
import { useCorridas } from "./modulos/pipelines/useCorridas";
import { usePipelines } from "./modulos/pipelines/usePipelines";
import { LineaPermiso, Permisos } from "./modulos/permisos/Permisos";
import { AgregarProyecto } from "./modulos/proyectos/AgregarProyecto";
import { useArchivosDeIa } from "./modulos/instrucciones/useArchivosDeIa";
import { Corregir } from "./modulos/reparto/Corregir";
import { Reparto } from "./modulos/reparto/Reparto";
import { Preparar } from "./modulos/reparto/Preparar";
import { sugerirNivel, sugerirTarea } from "./modulos/reparto/sugerir";
import { Repositorios } from "./modulos/proyectos/Repositorios";
import { BarraProyectos } from "./modulos/proyectos/BarraProyectos";
import type { Motor, Puente } from "./puente";
import { ChevronRight, GitBranchPlus, SlidersHorizontal, Split, Users } from "lucide-react";
import { explicar, textos } from "./textos/es";
import { QuienPide, visible } from "./ui/BloqueGrana";
import { Boton } from "./ui/Boton";
import { FiguraAgente, FiguraIa } from "./ui/FiguraAgente";
import { Fondo, type Apariencia } from "./ui/Fondo";
import { Menu } from "./ui/Menu";
import { Pantalla, type Marco } from "./ui/Pantalla";
import { Pestanas } from "./ui/Pestanas";
import { Tarjeta } from "./ui/Tarjeta";
import { useAhora } from "./ui/useAhora";
import "./ui/Campo.css";
import "./App.css";

type Datos = { proyectos: Proyecto[]; hilos: Hilo[] };
type Cuotas = Partial<Record<Ia, CuotaDeIa>>;
export const VISTAS = ["inicio", "agenda", "hilo", "trabajo", "pull", "contexto", "equipo", "ayudantes", "reparto", "aprendido", "pipelines", "nuevo", "comparar", "ensayar", "entregar", "traer", "docker", "bases", "ias", "instalar", "consumo", "proyecto", "conectores", "ajustes"] as const;
export type Vista = (typeof VISTAS)[number];
/** Las partes del proyecto elegido. Las demás pantallas suyas salen de una de estas. */
const PARTES = (["hilo", "trabajo", "contexto", "equipo"] as const).map((id) => ({ id, nombre: textos.pestanas[id] }));
const VISTA_DE: Record<Extension, Vista> = { Docker: "docker", Bases: "bases" };
/** Las que no son de un proyecto: la barra no marca ninguno. */
const SUELTAS: readonly Vista[] = ["inicio", "agenda", "docker", "bases", "ias", "instalar", "consumo", "ajustes"];

const MODOS = ["Plan", "Preguntar", "Auto", "SinFreno"] as const;

const porIa = (lista: CuotaDeIa[]): Cuotas => Object.fromEntries(lista.map((c) => [c.ia, c]));

const agregarA = <T extends { id: number }>(lista: T[], uno: T) =>
  lista.some((x) => x.id === uno.id) ? lista.map((x) => (x.id === uno.id ? uno : x)) : [...lista, uno];

/** El punto de algo que espera respuesta, también para quien no lo ve. */
const conPunto = (nombre: string, que: string | false) =>
  que ? (
    <>
      {nombre}
      <span className="app-pregunta" aria-hidden="true" />
      <span className="solo-lectores">{que}</span>
    </>
  ) : (
    nombre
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
  const [cuotas, setCuotas] = useState<Cuotas>({});
  const { gastos, ponerTope } = useGastos(puente);
  const [parte, setParte] = useState<ParteHilo>("conversacion");
  const [parteDeAjustes, setParteDeAjustes] = useState<ParteDeAjustes>("general");
  const nube = useNube(puente);
  const [apariencia, setApariencia] = useState<Apariencia>({ fondo: "Sierra", hora: null, vidrio: "Translucido", vidrio_solo: true });
  const [conGitHub, setConGitHub] = useState(true);
  const [conVista, setConVista] = useState(true);
  const [conComparar, setConComparar] = useState(true);
  const [conPipelines, setConPipelines] = useState(true);
  const [conCapacidades, setConCapacidades] = useState(true);
  const [conTerminal, setConTerminal] = useState(true);
  const [conAgenda, setConAgenda] = useState(true);
  const [extensiones, setExtensiones] = useState<EstadoExtension[]>([]);
  // Las que faltan por elegir, de todos los proyectos.
  const [comparaciones, setComparaciones] = useState<Comparacion[]>([]);
  // La que se ve. Recién elegida ya no está en la lista y trae quién era quién.
  const [comparada, setComparada] = useState<number | null>(null);
  const [resuelta, setResuelta] = useState<Comparacion | null>(null);
  const [repaso, setRepaso] = useState(false);
  const [ensayo, setEnsayo] = useState<Ensayo | null>(null);
  const lecturas = useRef(new Map<number, number>());
  // El pull request o issue que se ve.
  const [enGitHub, setEnGitHub] = useState<{ proyecto: number; cual: Elegido } | null>(null);
  const [repoGitHub, setRepoGitHub] = useState<Record<number, string | null>>({});
  const [encargo, setEncargo] = useState<Encargo | null>(null);
  const [conAgente, setConAgente] = useState<number | null>(null);
  // Uno que acabó mientras la persona veía otra cosa.
  const [listos, setListos] = useState<number[]>([]);
  const avisados = useRef(new Set<number>());
  const ahora = useAhora();
  const vigias = useVigias(puente);
  // Hilos cuya copia nació sin sus archivos grandes.
  const [conLfs, setConLfs] = useState<number[]>([]);
  // Con qué se abre el detalle del consumo. Sin nada, todos los proyectos.
  const [consumoDe, setConsumoDe] = useState<{ proyecto: number | null; hilo: number | null }>({ proyecto: null, hilo: null });
  const [porInstalar, setPorInstalar] = useState<Ia | null>(null);
  /** A dónde vuelve la guía, si no es a «Tus IAs». */
  const [antesDeGuia, setAntesDeGuia] = useState<Vista | null>(null);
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
    setApariencia({ fondo: a.fondo, hora: a.hora, vidrio: a.vidrio, vidrio_solo: a.vidrio_solo });
    setConGitHub(a.github);
    setConVista(a.vista);
    setConComparar(a.comparar);
    setConPipelines(a.pipelines);
    setConCapacidades(a.capacidades);
    setConTerminal(a.terminal);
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
          setListos((l) => [...l.filter((id) => id !== nuevo.id), nuevo.id]);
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
    setListos((l) => l.filter((id) => id !== sinVer));
    const ver = () => {
      if (document.visibilityState === "visible") void puente.visto(sinVer).catch(() => {});
    };
    ver();
    document.addEventListener("visibilitychange", ver);
    return () => document.removeEventListener("visibilitychange", ver);
  }, [puente, sinVer]);

  const modeloDe = useCallback((ia: Ia, id: string | null) => nombreModelo(motores ?? [], ia, id), [motores]);

  const avisoFallo = fallo && (
    <div className="vidrio denso aviso-suelto" role="alert">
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
  const agentes = useAgentes(puente, datos?.proyectos.map((p) => p.id) ?? []);
  /** Lo que una corrida espera y con qué se resuelve, donde se vea. */
  const verCorrida = (c: Corrida) => (
    <VerCorrida
      key={`corrida-${c.id}`}
      puente={puente}
      corrida={c}
      hilo={datos?.hilos.find((h) => h.id === c.hilo)}
      permisos={(id) => pedir(deHilo(id))}
      alVerHilo={verHiloDe}
      alVerCambios={(id) => verHiloDe(id, "cambios")}
      alPublicar={(id) => {
        verHiloDe(id);
        setVista("entregar");
      }}
      alCambiar={() => corridas.releer(c.proyecto)}
    />
  );
  /** La cara de quien trabaja en un hilo: su agente, si lo tiene, o su IA. */
  const figuraDe = (h: Hilo, marca: Marca, lado?: number) => {
    const suyo = h.agente !== null && agentes.de(h.proyecto).find((a) => a.id === h.agente);
    if (suyo) return <span className={`figura-ia ${h.ia ? `ia-${h.ia}` : ""}`}><FiguraAgente figura={suyo.ficha.figura} marca={marca} lado={lado} /></span>;
    return h.ia ? <FiguraIa ia={h.ia} marca={marca} lado={lado} /> : <FiguraAgente figura="circulo" marca={marca} lado={lado} />;
  };
  const proyectoDe = (id: number) => datos?.proyectos.find((p) => p.id === id)?.nombre ?? "";
  const quienEs = (h: Hilo) => (
    <span className={h.ia ? `ia-${h.ia}` : undefined}>
      {h.ia && (
        <>
          <span className="punto" aria-hidden="true" /> <strong>{textos.ias[h.ia]}</strong>{" "}
        </>
      )}
      {textos.inicio.en(esPrincipal(h) ? visible(proyectoDe(h.proyecto)) : nombreDe(h))}
    </span>
  );
  const todos = (datos?.proyectos ?? []).flatMap(hilosDe);
  const abiertosYa = todos.filter((h) => esPrincipal(h) || h.situacion === "Abierto" || h.situacion === "Terminado");
  const enCorrida = (h: Hilo) => corridas.lista.find((c) => c.hilo === h.id && sigue(c));
  const conPermisos = todos.filter((h) => deHilo(h.id).length > 0);
  const detenidos = abiertosYa.filter((h) => detenido(h) && deHilo(h.id).length === 0);
  // Una corrida avisa por sí misma; los que dirige el chat principal entregan solos.
  const sinVerTodavia = abiertosYa.filter((h) => h.sin_ver && h.padre === null && !h.dirigido && !enCorrida(h) && !enMarcha(h) && !detenido(h));
  const comparacionesListas = enLista.filter((c) => c.marca === "sinVer");
  const corridasQuePiden = corridas.lista.filter(pide);
  const vigiasQuePiden = vigias.flatMap((v) => {
    const suyo = todos.find((h) => h.id === v.hilo);
    return v.estado === "Mirando" || !suyo ? [] : [{ v, suyo }];
  });
  const cuantos =
    conPermisos.reduce((n, h) => n + deHilo(h.id).length, 0) + detenidos.length + sinVerTodavia.length + enLista.reduce((n, c) => n + c.piden, 0) + comparacionesListas.length + corridasQuePiden.length + vigiasQuePiden.length;

  const aprendizaje = useAprendido(puente, proyecto?.id, ["reparto", "aprendido", "nuevo", "equipo"].includes(vista));
  const { datos: aprendido, error: sinAprendido } = aprendizaje;
  const suyosPipelines = usePipelines(puente, proyecto?.id, vista === "nuevo" || vista === "equipo");
  const memoria = useRecuerdos(puente, proyecto?.id);
  const archivosDeIa = useArchivosDeIa(puente, proyecto?.id, vista === "contexto");
  const porInterpretar = !!archivosDeIa.datos?.por_interpretar.length && !archivosDeIa.datos.dijo_no;
  /** Lo que espera respuesta en cada parte del proyecto. */
  const espera: Partial<Record<Vista, string | false>> = {
    equipo: !!aprendido?.ajustes.some((a) => a.situacion === "Pregunta") && textos.aprendizaje.hayPregunta,
    contexto: memoria.recuerdos.length ? textos.memoria.hay : porInterpretar && textos.instrucciones.hay,
  };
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
        {es && <Escudo proteccion={es} alAbrir={() => setVista("proyecto")} />}
        {suelta && <Suelta key={`${proyecto.id}.${ia}`} proyecto={proyecto.id} ia={ia} />}
        <Controles
          motores={ofrecidos}
          ias={ias}
          motor={motor}
          uso={(cual) => {
            const { usado, hasta } = lleva(cuotas[cual], ahora);
            return hasta !== null ? textos.motores.vuelve(hora(hasta)) : usado !== null ? textos.menus.vaEn(Math.floor(usado)) : undefined;
          }}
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
  const verGuia = (ia: Ia | null = null) => {
    setPorInstalar(ia);
    setAntesDeGuia(vista === "conectores" ? vista : null);
    setFormulario(false);
    setVista("instalar");
  };

  /** Lo que ya avisó el motor es más nuevo que la respuesta: no se pisa. */
  const siFalta = (todos: Hilo[], nuevo: Hilo) => (todos.some((h) => h.id === nuevo.id) ? todos : [...todos, nuevo]);

  function abrirHilo(nuevo: Hilo, estrena: boolean) {
    setDatos((d) => d && { ...d, hilos: siFalta(d.hilos, nuevo) });
    setAbiertos((a) => ({ ...a, [nuevo.proyecto]: nuevo.id }));
    if (estrena) borradores.current.set(nuevo.id, textos.trabajo.borrador);
    setParte("conversacion");
    alHilo();
  }

  const nuevoHilo = (agente: number | null = null) => {
    setFormulario(false);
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

  function verHilo(h: Hilo, cual: ParteHilo = "conversacion") {
    setParte(cual);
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

  function irAProyecto(id: number) {
    setElegido(id);
    setFormulario(false);
    alPrincipal(id);
    setParte("conversacion");
    alHilo();
  }

  const verHiloDe = (id: number, cual?: ParteHilo) => {
    const suyo = datos?.hilos.find((h) => h.id === id);
    if (suyo) verHilo(suyo, cual);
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

  /** Dónde vive cada pantalla del proyecto: su nombre arriba y sus cuatro partes. */
  const marco = (valor: (typeof PARTES)[number]["id"] | null): Marco => ({
    sobre: visible(proyecto!.nombre),
    pestanas: (
      <div className="app-partes">
        <Pestanas
          etiqueta={textos.pestanas.etiqueta}
          opciones={PARTES.map((p) => ({ id: p.id, nombre: conPunto(p.nombre, espera[p.id] ?? false) }))}
          valor={valor}
          alElegir={(v) => {
            // «Conversación» es la del proyecto, aunque hubiera un hilo abierto.
            if (v === "hilo") irAProyecto(proyecto!.id);
            else setVista(v);
          }}
        />
        <Boton className="boton-icono" aria-label={textos.ajustes.delProyecto} title={textos.ajustes.delProyecto} aria-current={vista === "proyecto" || vista === "conectores" ? "page" : undefined} onClick={() => setVista("proyecto")}>
          <SlidersHorizontal size={16} aria-hidden="true" />
        </Boton>
      </div>
    ),
  });
  const abrirOtro = (
    <Boton variante="principal" onClick={() => nuevoHilo()}>
      <GitBranchPlus size={16} aria-hidden="true" /> {textos.abrirHilo.abrir}
    </Boton>
  );

  function inicio() {
    const quien = (h: Hilo, marca: Marca, que: ReactNode) => <QuienPide.Provider value={{ figura: figuraDe(h, marca), quien: quienEs(h) }}>{que}</QuienPide.Provider>;
    const piden: Pide[] = [
      ...conPermisos.map((h) => ({ clave: `hilo-${h.id}`, nombre: `${proyectoDe(h.proyecto)}: ${nombreDe(h)}`, tarjetas: quien(h, "teNecesita", pedir(deHilo(h.id))) })),
      ...enLista.filter((c) => c.piden > 0).map((c) => ({ clave: c.clave, nombre: `${c.proyecto}: ${c.nombre}`, tarjetas: <QuienPide.Provider value={{ quien: c.donde }}>{c.permisos}</QuienPide.Provider> })),
      ...corridasQuePiden.map((c) => {
        const suyo = todos.find((h) => h.id === c.hilo);
        return { clave: `corrida-${c.id}`, nombre: `${proyectoDe(c.proyecto)}: ${visible(c.titulo)}`, tarjetas: suyo ? quien(suyo, "teNecesita", verCorrida(c)) : verCorrida(c) };
      }),
    ];
    const porVer: PorVer[] = [
      ...detenidos.map((h) => ({
        clave: `hilo-${h.id}`,
        nombre: nombreDe(h),
        texto: h.estado.tipo === "Interrumpido" ? partes(h.estado.dato, h.ia ?? "Claude").titulo : "",
        figura: figuraDe(h, "detenido"),
        boton: textos.inicio.abrir,
        alVer: () => verHilo(h),
      })),
      ...vigiasQuePiden.map(({ v, suyo }) => ({
        clave: `vigia-${v.hilo}`,
        nombre: nombreHilo(suyo),
        texto: `${textos.vigia.numero(v.numero)}. ${textos.vigia.estado[v.estado](v.veces)}`,
        figura: figuraDe(suyo, "detenido"),
        boton: textos.inicio.abrir,
        otra: <Boton onClick={() => void puente.soltarPull(v.hilo).catch((e) => setFallo(explicar(e)))}>{textos.vigia.dejar}</Boton>,
        alVer: () => verHilo(suyo),
      })),
      ...comparacionesListas.map((c) => ({ clave: c.clave, nombre: c.nombre, texto: c.texto, figura: <FiguraAgente figura="circulo" marca="sinVer" />, boton: textos.inicio.comparar, alVer: c.alAbrir })),
      ...sinVerTodavia.map((h) => ({ clave: `hilo-${h.id}`, nombre: nombreDe(h), texto: textos.estados.listo, hilo: h, figura: figuraDe(h, "sinVer"), boton: textos.inicio.revisar, alVer: () => verHilo(h) })),
    ];
    const solos: Solo[] = [
      ...ordenar(todos.filter((h) => enMarcha(h) && !deHilo(h.id).length).map((h) => ({ hilo: h, ...marcaDe(h) }))).map(({ hilo: h, marca, texto }) => {
        const c = enCorrida(h);
        return {
          clave: `hilo-${h.id}`,
          nombre: esPrincipal(h) ? visible(proyectoDe(h.proyecto)) : nombreDe(h),
          ia: h.ia,
          obra: marca === "trabajando",
          texto: c ? comoVa(c, h).texto : (datos?.proyectos.length ?? 0) > 1 && !esPrincipal(h) ? `${texto}, ${textos.inicio.en(visible(proyectoDe(h.proyecto)))}` : texto,
          figura: figuraDe(h, marca),
          ...(c && { avance: { van: c.va, de: c.pasos.length } }),
          alVer: () => verHilo(h),
        };
      }),
      ...enLista.filter((c) => c.marca === "trabajando").map((c) => ({ clave: c.clave, nombre: c.nombre, ia: null, obra: true, texto: textos.comparar.entreDos, figura: <FiguraAgente figura="circulo" marca="trabajando" />, alVer: c.alAbrir })),
    ];
    const chat = proyecto && hilosDe(proyecto).find(esPrincipal);
    const puesta = proyecto && chat ? caja(proyecto, chat, chat.ia) : null;
    return (
      <Inicio
        puente={puente}
        cuantas={cuantos}
        piden={piden}
        porVer={porVer}
        solos={solos}
        despues={enEspera(encadenados)}
        agenda={<Proxima puente={puente} proyectos={datos?.proyectos ?? []} ahora={ahora} alVer={() => setVista("agenda")} />}
        aviso={
          (fallo || nube.dato) && (
            <>
              {avisoFallo}
              {nube.dato && <AvisoNube puente={puente} dato={nube.dato} alLeer={nube.olvidar} />}
            </>
          )
        }
        acciones={abrirOtro}
        caja={
          proyecto &&
          chat &&
          puesta?.eleccion && (
            <Escribir
              key={chat.id}
              puente={puente}
              hilo={chat}
              eleccion={puesta.eleccion}
              controles={puesta.controles}
              marcador={textos.caja.pedirEn(visible(proyecto.nombre))}
              // Desde aquí se empieza algo; lo que ya corre se detiene en su conversación.
              trabajando={false}
              borrador={borradores.current.get(chat.id) ?? ""}
              alEscribir={(texto) => borradores.current.set(chat.id, texto)}
              alDetener={() => {}}
              alEnviado={() => irAProyecto(proyecto.id)}
            />
          )
        }
      />
    );
  }

  function principal() {
    if (vista === "ajustes")
      return (
        <Ajustes
          puente={puente}
          parte={parteDeAjustes}
          alElegir={setParteDeAjustes}
          alCambiar={alAjustar}
          extensiones={extensiones}
          alCambiarExtensiones={setExtensiones}
          alAbrirExtension={(cual) => setVista(VISTA_DE[cual])}
          contrasenas={(suyo) => <Credenciales puente={puente} marco={suyo} />}
          tope={<TopeDelMes gastos={gastos} alPoner={ponerTope} />}
          version={versionNueva}
          alEncontrar={setVersionNueva}
          alVerVersion={() => setViendoVersion(true)}
        />
      );
    if (vista === "docker") return <Docker puente={puente} />;
    if (vista === "bases") return <Bases puente={puente} />;
    if (vista === "instalar") return <GuiaCli key={porInstalar} motores={motores} empieza={porInstalar} alRevisar={revisarIas} alVolver={() => setVista(antesDeGuia ?? (datos?.proyectos.length ? "ias" : "inicio"))} />;
    if (!datos) return avisoFallo || <p className="app-cargando">{textos.hilo.cargando}</p>;
    if (vista === "ias" && !formulario) {
      return (
        <TusIas
          puente={puente}
          motores={motores}
          cuotas={cuotas}
          gastos={gastos}
          sigue={(ia) => (proyecto ? (relevos(proyecto).find((otra) => otra.ia !== ia && otra.conCuota)?.ia ?? null) : null)}
          actualizar={async () => {
            revisarIas();
            await actualizarCuotas();
          }}
          alInstalar={(ia) => verGuia(ia)}
          nombreHilo={(id) => {
            const suyo = datos.hilos.find((h) => h.id === id);
            return suyo ? (esPrincipal(suyo) ? visible(proyectoDe(suyo.proyecto)) : nombreDe(suyo)) : id === 0 ? textos.instrucciones.enConsumo : textos.consumo.numerado(textos.consumo.hilo, String(id));
          }}
          alVerTodo={() => {
            setConsumoDe({ proyecto: null, hilo: null });
            setVista("consumo");
          }}
        />
      );
    }
    if (vista === "consumo" && !formulario)
      return (
        <Consumo
          key={`${consumoDe.proyecto} ${consumoDe.hilo}`}
          puente={puente}
          proyectos={datos.proyectos}
          hilos={datos.hilos}
          {...consumoDe}
          nombreDe={nombreDe}
          nombreModelo={(id) => (motores ?? []).flatMap((m) => m.modelos).find((m) => m.id === id)?.nombre ?? id}
          iaDe={(modelo) => motores?.find((m) => m.modelos.some((x) => x.id === modelo))?.ia ?? null}
          alVerHilo={verHilo}
          alVolver={() => (consumoDe.hilo === null ? setVista("ias") : alHilo())}
          alIr={irAProyecto}
        />
      );
    if (formulario || !proyecto || !hilo)
      return (
        avisoFallo || (
          <AgregarProyecto
            puente={puente}
            motores={motores}
            ias={motores?.filter(usable).map((m) => m.ia) ?? []}
            alRevisar={revisarIas}
            alVerGuia={() => verGuia()}
            alCancelar={datos.proyectos.length ? () => setFormulario(false) : null}
            alAgregado={(nuevo) =>
              void conHilo(nuevo).then(
                () => {
                  setFormulario(false);
                  irAProyecto(nuevo.id);
                },
                (e) => {
                  setFormulario(false);
                  setFallo(explicar(e));
                },
              )
            }
          />
        )
      );
    if (vista === "inicio") return inicio();
    if (vista === "agenda")
      return <Agenda marco={{ sobre: textos.inicio.titulo, pestanas: <Pestanas etiqueta={textos.inicio.titulo} opciones={[{ id: "inicio", nombre: textos.agenda.ahoraPestana }, { id: "agenda", nombre: textos.agenda.titulo }]} valor="agenda" alElegir={(v) => setVista(v as Vista)} /> }} puente={puente} proyectos={datos.proyectos} proyecto={proyecto.id} modosDe={(p) => paraPropuesta(p).modos(null)} hiloDe={deAgenda} conPipelines={conPipelines} encendida={conAgenda} ahora={ahora} />;
    const agentesSuyos = agentes.enProyecto(proyecto.id);
    if (vista === "nuevo") {
      const principal = hilos.find(esPrincipal) ?? hilo;
      // Todavía no existe: sus elecciones se guardan aparte.
      const { eleccion, controles, puesto } = caja(proyecto, { ...principal, id: -proyecto.id }, null, preferida);
      return (
        <AbrirHilo
          key={`${proyecto.id} ${encargo?.titulo} ${conAgente}`}
          agentes={agentesSuyos.lista.filter((a) => a.encendido)}
          conAgente={conAgente}
          puente={puente}
          proyecto={proyecto}
          inicial={encargo && { titulo: encargo.titulo, objetivo: encargo.texto, repositorio: encargo.repositorio, pull: encargo.pull }}
          principal={principal.id}
          eleccion={eleccion}
          controles={controles}
          proponer={sugerirTarea}
          pesar={sugerirNivel}
          nombreModelo={modeloDe}
          pipelines={conPipelines ? suyosPipelines.map((p) => ({ id: p.id, nombre: visible(p.receta.nombre), detalle: textos.agenda.hasta(p.sin_parar) })) : []}
          alIniciado={(c) => {
            void corridas.releer(c.proyecto);
            if (c.hilo === null) return setVista("pipelines");
            setAbiertos((a) => ({ ...a, [c.proyecto]: c.hilo! }));
            setParte("conversacion");
            alHilo();
          }}
          preparar={<Preparar key={proyecto.id} puente={puente} proyecto={proyecto} alGuardado={alGuardado} />}
          puesto={puesto}
          rivales={conComparar && eleccion ? paraPropuesta(proyecto).ias.filter((ia) => puede(motores?.find((m) => m.ia === ia), eleccion.modo)) : []}
          anteriores={[
            ...hilos.filter((h) => h.copia && h.padre === null && h.situacion === "Abierto").map((h) => ({ tras: { tipo: "Hilo" as const, dato: h.id }, nombre: nombreDe(h) })),
            ...encadenados.filter((e) => e.proyecto === proyecto.id).map((e) => ({ tras: { tipo: "Encadenado" as const, dato: e.id }, nombre: visible(e.titulo) })),
          ]}
          alEncadenado={() => setVista("trabajo")}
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
      if (!cual) return <Pantalla sobre={visible(proyecto.nombre)} dato={textos.comparar.noEsta} acciones={<Boton onClick={alHilo}>{textos.comparar.volver}</Boton>} />;
      return (
        <Comparar
          key={cual.id}
          puente={puente}
          comparacion={cual}
          proyecto={proyectoDe(cual.proyecto)}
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
    if (vista === "entregar" && hilo.copia)
      return (
        <Entregar
          key={hilo.id}
          puente={puente}
          hilo={hilo}
          nombre={nombreHilo(hilo)}
          conGitHub={conGitHub}
          conAgenda={conAgenda}
          alVolver={alHilo}
          alPublicado={(numero, repositorio) => {
            void acabarCorrida(proyecto.id, hilo.id).catch(() => {});
            setRepoGitHub((r) => ({ ...r, [proyecto.id]: repositorio }));
            if (numero) setEnGitHub({ proyecto: proyecto.id, cual: { tipo: "pull", numero } });
            setVista(numero ? "pull" : "trabajo");
          }}
        />
      );
    if (vista === "proyecto" || vista === "conectores") {
      const suyo = { ...marco(null), sobre: textos.ajustes.partesProyecto.sobre(visible(proyecto.nombre)) };
      const aparte = (
        <Pestanas
          etiqueta={textos.ajustes.partesProyecto.etiqueta}
          opciones={[
            { id: "proyecto", nombre: textos.ajustes.partesProyecto.permisos },
            { id: "conectores", nombre: textos.ajustes.partesProyecto.conectores },
          ]}
          valor={vista}
          alElegir={setVista}
        />
      );
      return vista === "proyecto" ? (
        <PermisosDelProyecto key={proyecto.id} puente={puente} marco={suyo} aparte={aparte} proyecto={proyecto} alGuardado={alGuardado} alCambiar={(es) => setProteccion({ proyecto: proyecto.id, es })} />
      ) : (
        <Integraciones
          key={proyecto.id}
          marco={suyo}
          aparte={aparte}
          puente={puente}
          proyecto={proyecto.id}
          ias={proyecto.reglas.ias}
          instaladas={motores?.filter((m) => m.version).map((m) => m.ia) ?? []}
          apagadas={!conCapacidades}
          alVerGuia={verGuia}
        />
      );
    }
    if (vista === "contexto")
      return (
        <Contexto
          key={proyecto.id}
          marco={marco("contexto")}
          puente={puente}
          proyecto={proyecto}
          alGuardado={alGuardado}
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
          alVerComparacion={(id) =>
            void puente.unaComparacion(id).then(
              (c) => {
                setRepaso(true);
                setComparada(id);
                setResuelta(c);
                setVista("comparar");
              },
              (e) => setFallo(explicar(e)),
            )
          }
          leido={archivosDeIa}
          ias={paraLeer(proyecto)}
          ahora={ahora}
          alCambiarAgentes={() => void agentesSuyos.releer()}
        />
      );
    const enEquipo = { ...marco("equipo"), sobre: textos.equipo.deProyecto(visible(proyecto.nombre)) };
    if (vista === "pipelines")
      return (
        <Pipelines
          marco={enEquipo}
          alVolver={() => setVista("equipo")}
          key={proyecto.id}
          puente={puente}
          proyecto={proyecto}
          corridas={corridas.lista.filter((c) => c.proyecto === proyecto.id)}
          releer={corridas.releer}
          hilos={hilos}
          modos={paraPropuesta(proyecto).modos(null)}
          ahora={ahora}
          encendido={conPipelines}
          permisos={(id) => pedir(deHilo(id))}
          alVerHilo={verHiloDe}
          alVerCambios={(id) => verHiloDe(id, "cambios")}
          alPublicar={(id) => {
            verHiloDe(id);
            setVista("entregar");
          }}
        />
      );
    if (vista === "reparto")
      return (
        <Reparto
          key={proyecto.id}
          marco={enEquipo}
          puente={puente}
          proyecto={proyecto}
          motores={motores}
          nombreModelo={modeloDe}
          alGuardado={alGuardado}
          alVolver={() => setVista("equipo")}
          alVerAprendido={() => setVista("aprendido")}
        >
          <Relevo key={`r${proyecto.id}`} puente={puente} proyecto={proyecto} motores={motores} alGuardado={alGuardado} />
          <LoAprendido puente={puente} leido={aprendizaje} nombreModelo={modeloDe} alVerTodo={() => setVista("aprendido")} />
        </Reparto>
      );
    if (vista === "aprendido")
      return <Aprendizaje key={proyecto.id} marco={enEquipo} alVolver={() => setVista("reparto")} puente={puente} proyecto={proyecto} leido={aprendizaje} nombreModelo={modeloDe} />;
    if (vista === "ayudantes")
      return <Agentes key={proyecto.id} marco={enEquipo} alVolver={() => setVista("equipo")} puente={puente} usables={paraPropuesta(proyecto).ias} hilos={hilos} nombreDe={nombreDe} nombreModelo={modeloDe} alVer={verHilo} />;
    if (vista === "equipo") {
      const solo = proyecto.reglas.hilos === "Solo";
      const ayudantes = hilos.filter((h) => h.padre !== null && h.situacion === "Abierto" && enMarcha(h)).length;
      return (
        <Oficios
          key={proyecto.id}
          marco={marco("equipo")}
          puente={puente}
          proyecto={proyecto.id}
          ias={proyecto.reglas.ias}
          agentes={agentesSuyos}
          hilos={hilos}
          nombreDe={nombreDe}
          pideDe={(id) => deHilo(id)[0]}
          alPedir={(a) => nuevoHilo(a.id)}
          alVer={verHilo}
          solo={{
            encendido: solo,
            alCambiar: () => void puente.cambiarReglas(proyecto.id, { ...proyecto.reglas, hilos: solo ? "ConPermiso" : "Solo" }).then(alGuardado, (e) => setFallo(explicar(e))),
          }}
          mas={[
            { id: "reparto", nombre: textos.equipo.reparto, icono: Split, alElegir: () => setVista("reparto") },
            { id: "ayudantes", nombre: textos.equipo.menu(ayudantes), icono: Users, alElegir: () => setVista("ayudantes") },
          ]}
        >
          <Tarjeta
            titulo={textos.equipo.siSeAgota}
            pie={
              <button type="button" className="enlace" onClick={() => setVista("reparto")}>
                {textos.equipo.cambiarOrden}
              </button>
            }
          >
            <ol className="agentes-orden">
              {proyecto.reglas.ias.map((ia, i) => (
                <li key={ia} className={`ia-${ia}`}>
                  {i > 0 && <ChevronRight size={16} aria-hidden="true" />}
                  <span>
                    <span className="punto" aria-hidden="true" /> {textos.ias[ia]}
                  </span>
                </li>
              ))}
            </ol>
          </Tarjeta>
          <ResumenPipelines lista={suyosPipelines} alVer={() => setVista("pipelines")} />
        </Oficios>
      );
    }
    if (vista === "traer") return <Traer key={proyecto.id} marco={marco("trabajo")} puente={puente} proyecto={proyecto} ahora={ahora} alVolver={() => setVista("trabajo")} />;
    if (vista === "trabajo" || vista === "pull") {
      const cual = repoGitHub[proyecto.id] ?? null;
      const repositorio = cual && proyecto.otros.includes(cual) ? cual : null;
      if (vista === "pull" && conGitHub && enGitHub?.proyecto === proyecto.id)
        return (
          <EnDetalle
            key={`${proyecto.id} ${repositorio} ${enGitHub.cual.tipo} ${enGitHub.cual.numero}`}
            puente={puente}
            marco={marco("trabajo")}
            proyecto={proyecto.id}
            repositorio={repositorio}
            elegido={enGitHub.cual}
            alPasar={pasar}
            alVolver={() => setVista("trabajo")}
            vigilar={(pull) => {
              const suyo = conAgenda && deRama(pull.rama);
              return suyo && <Vigilar puente={puente} hilo={suyo} numero={pull.numero} vigia={vigias.find((v) => v.hilo === suyo.id)} />;
            }}
          />
        );
      return (
        <Trabajo
          key={proyecto.id}
          marco={marco("trabajo")}
          puente={puente}
          proyecto={proyecto}
          hilos={hilos}
          alAbrir={abrirHilo}
          abrir={abrirOtro}
          nombreDe={nombreDe}
          alVer={verHilo}
          alVerCambios={(h) => verHilo(h, "cambios")}
          pideDe={(id) => deHilo(id)[0]}
          ahora={ahora}
          alTraer={() => setVista("traer")}
          repositorios={<Repositorios puente={puente} proyecto={proyecto} alGuardado={alGuardado} />}
          acciones={(h, nombre, alHecho) => <Acciones puente={puente} hilo={h} nombre={nombre} alHecho={alHecho} />}
        >
          {conGitHub && (
            <EnGitHub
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
                    alElegir={(c) => setRepoGitHub((r) => ({ ...r, [proyecto.id]: c || null }))}
                  />
                )
              }
              alElegir={(cual) => {
                setEnGitHub({ proyecto: proyecto.id, cual });
                setVista("pull");
              }}
            />
          )}
          <EmpiezanDespues puente={puente} lista={encadenados.filter((e) => e.proyecto === proyecto.id)} nombreDe={nombreTras} alAbierto={(a) => alAbiertos([a])} />
        </Trabajo>
      );
    }
    return elHilo(proyecto, hilo);
  }

  /** El hilo elegido, o el chat del proyecto. */
  function elHilo(proyecto: Proyecto, hilo: Hilo) {
    const delHilo = deHilo(hilo.id);
    const trabaja = hilo.estado.tipo === "Trabajando" || hilo.estado.tipo === "EsperaPermiso";
    const corre = hilo.padre === null && corridas.lista.find((c) => c.hilo === hilo.id && sigue(c));
    const sin = hilo.antes ? sinCuota(cuotas[hilo.antes], ahora) : null;
    const padre = hilo.padre === null ? null : (hilos.find((h) => h.id === hilo.padre) ?? hilos.find(esPrincipal)!);
    return (
      <Resguardo key={hilo.id}>
        <Trato.Provider
          value={{
            puente,
            hilo: hilo.id,
            ...paraPropuesta(proyecto),
            alAbiertos,
            alVer: verHiloDe,
            delPlan,
            esperan: encadenados.filter((e) => e.proyecto === proyecto.id),
            nombreTras,
            abriendo: proyecto.reglas.hilos === "Solo" && hilo.estado.tipo === "Trabajando",
          }}
        >
          <VistaHilo
            puente={puente}
            proyecto={proyecto}
            alGuardado={alGuardado}
            hilo={hilo}
            nombre={nombreDe(hilo)}
            marco={marco("hilo")}
            parte={parte}
            alElegir={setParte}
            conVista={conVista}
            conTerminal={conTerminal}
            conLfs={conLfs.includes(hilo.id)}
            pide={delHilo[0]}
            envio={caja(proyecto, hilo, hilo.ia).eleccion}
            relevos={relevos(proyecto)}
            agotada={hilo.antes && sin ? { ia: hilo.antes, hasta: sin.hasta } : null}
            revisores={revisores(proyecto)}
            trabajan={hilos.filter((h) => !esPrincipal(h) && enMarcha(h)).map((h) => ({ clave: h.id, nombre: `${nombreDe(h)}: ${marcaDe(h, deHilo(h.id)[0]).texto}`, figura: figuraDe(h, marcaDe(h, deHilo(h.id)[0]).marca, 32), alVer: () => verHilo(h) }))}
            pasos={corre && <FranjaPasos corrida={corre} />}
            alVerConsumo={() => {
              setConsumoDe({ proyecto: proyecto.id, hilo: hilo.id });
              setVista("consumo");
            }}
            alEntregar={hilo.copia !== null && hilo.padre === null && !traido ? () => setVista("entregar") : null}
            alBifurcar={async (turno) => {
              const nombres = hilos.filter((h) => h.proyecto === hilo.proyecto).map((h) => h.titulo ?? "");
              alAbierto(await puente.bifurcar(hilo.id, turno, otroCamino(hilo.titulo ?? textos.bifurcar.principal, nombres)));
            }}
            alIrse={() => irAProyecto(proyecto.id)}
            alVolver={padre && (() => verHilo(padre))}
            conversacion={{
              caja: (ultima) => caja(proyecto, hilo, ultima),
              relevos: relevos(proyecto),
              permisos: (
                <QuienPide.Provider value={{ franja: true, figura: figuraDe(hilo, "teNecesita") }}>
                  {avisoFallo}
                  <PaginaIa key={hilo.id} puente={puente} hilo={hilo.id} trabaja={trabaja} />
                  <EscritorioIa key={`e${hilo.id}`} puente={puente} hilo={hilo.id} trabaja={trabaja} />
                  {pedir(delHilo)}
                  {corridas.lista.filter((c) => c.hilo === hilo.id && pide(c)).map(verCorrida)}
                </QuienPide.Provider>
              ),
              hayPermiso: delHilo.length > 0,
              nombreModelo: modeloDe,
              LineaPermiso,
              alRevisarIas: revisarIas,
              corregir: ({ turno, ...hecho }) => (
                <Corregir
                  key={turno}
                  puente={puente}
                  proyecto={proyecto}
                  {...hecho}
                  otras={relevos(proyecto)
                    .map((r) => r.ia)
                    .filter((ia) => ia !== hecho.ia)}
                  nombreModelo={modeloDe}
                  alElegir={(cambio) => elegir(hilo.id, cambio)}
                  alGuardado={alGuardado}
                />
              ),
              borrador: borradores.current.get(hilo.id) ?? "",
              alEscribir: (texto) => borradores.current.set(hilo.id, texto),
              salto: salto?.hilo === hilo.id ? salto.turno : null,
              alLlegar: () => setSalto(null),
            }}
          />
        </Trato.Provider>
      </Resguardo>
    );
  }

  // Alt+1 a Alt+4: las partes del hilo. `code`, porque en Mac esas teclas escriben otra cosa.
  const enHilo = vista === "hilo" && !formulario && !!proyecto;
  useEffect(() => {
    if (!enHilo) return;
    const tecla = (e: KeyboardEvent) => {
      const cual = e.altKey && !e.ctrlKey && !e.metaKey && PARTES_HILO[Number(/^Digit([1-9])$/.exec(e.code)?.[1]) - 1];
      if (!cual || (cual === "vista" && !conVista)) return;
      e.preventDefault();
      setParte(cual);
    };
    window.addEventListener("keydown", tecla);
    return () => window.removeEventListener("keydown", tecla);
  }, [enHilo, conVista]);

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
  const ir = (cual: Vista) => () => {
    setFormulario(false);
    setVista(cual);
  };
  const extensionVista = (Object.keys(VISTA_DE) as Extension[]).find((e) => VISTA_DE[e] === vista);

  // El de una corrida acaba en cada paso: de eso avisa la corrida.
  const porAvisar = vista === "inicio" ? [] : listos.flatMap((id) => datos?.hilos.filter((h) => h.id === id && !enCorrida(h) && !(vista === "hilo" && hilo?.id === id)) ?? []);
  return (
    <div className="app">
      <Fondo {...apariencia} />
      <Barra
        cuantos={cuantos}
        aqui={formulario ? null : vista === "inicio" || vista === "agenda" ? "inicio" : vista === "ajustes" ? "ajustes" : vista === "ias" || vista === "consumo" || vista === "instalar" ? "ias" : (extensionVista ?? null)}
        alBuscar={() => setBuscando(true)}
        alInicio={ir("inicio")}
        alAjustes={() => {
          setParteDeAjustes("general");
          ir("ajustes")();
        }}
        alIas={ir("ias")}
        extensiones={extensiones.filter((e) => e.encendida).map((e) => e.cual)}
        alAbrirExtension={(cual) => ir(VISTA_DE[cual])()}
        version={versionNueva?.version ?? null}
        alVersion={() => setViendoVersion(true)}
        ias={<MiniIas motores={motores} cuotas={cuotas} gastos={gastos} ahora={ahora} aqui={!formulario && (vista === "ias" || vista === "consumo" || vista === "instalar")} alAbrir={ir("ias")} />}
        proyectos={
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
            enProyecto={!SUELTAS.includes(vista)}
            elegido={formulario ? null : (proyecto?.id ?? null)}
            hiloElegido={(vista === "hilo" || vista === "entregar") && hilo?.copia && hilo.padre === null ? hilo.id : null}
            alElegirHilo={verHilo}
            comparacionElegida={vista === "comparar" && !resuelta ? comparada : null}
            alElegirComparacion={verComparacion}
            alElegir={irAProyecto}
            alAgregar={() => {
              setFormulario(true);
              setVista("hilo");
            }}
          />
        }
      />
      <main className="app-hoja">{principal()}</main>
      {buscando && datos && (
        <Buscar
          puente={puente}
          ahora={ahora}
          lugares={[
            ...datos.proyectos.map((p) => ({ clave: `p${p.id}`, que: "proyecto" as const, nombre: p.nombre, detalle: p.carpeta, alVer: () => irAProyecto(p.id) })),
            ...abribles.filter((h) => !esPrincipal(h)).map((h) => ({ clave: `h${h.id}`, que: "hilo" as const, nombre: nombreDe(h), detalle: proyectoDe(h.proyecto), alVer: () => verHilo(h) })),
            ...datos.proyectos.map((p) => ({
              clave: `a${p.id}`,
              que: "pantalla" as const,
              nombre: textos.ajustes.partesProyecto.sobre(p.nombre),
              detalle: `${textos.ajustes.partesProyecto.permisos}, ${textos.ajustes.partesProyecto.conectores.toLowerCase()}`,
              alVer: () => {
                irAProyecto(p.id);
                setVista("proyecto");
              },
            })),
            { clave: "ajustes", que: "pantalla" as const, nombre: textos.ajustes.corto, detalle: Object.values(textos.ajustes.partes).join(", "), alVer: () => ir("ajustes")() },
          ]}
          nombreDe={(id) => {
            const suyo = abribles.find((h) => h.id === id);
            return !suyo ? null : esPrincipal(suyo) ? proyectoDe(suyo.proyecto) : `${nombreDe(suyo)} · ${proyectoDe(suyo.proyecto)}`;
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
      <AvisosListos
        listos={porAvisar.map((h) => ({ hilo: h, figura: figuraDe(h, "sinVer"), nombre: esPrincipal(h) ? proyectoDe(h.proyecto) : nombreHilo(h) }))}
        alAbrir={(h) => {
          setListos((l) => l.filter((id) => id !== h.id));
          verHilo(h);
        }}
        alCerrar={(id) => setListos((l) => l.filter((x) => x !== id))}
      />
    </div>
  );
}
