import { useCallback, useEffect, useRef, useState } from "react";
import type { CuotaDeIa, Estado, Hilo, Ia, Proyecto, Solicitud } from "./contratos";
import { Ajustes } from "./modulos/ajustes/Ajustes";
import { Contexto } from "./modulos/contexto/Contexto";
import { nombreCopia, Trabajo } from "./modulos/git/Trabajo";
import { Conversacion } from "./modulos/hilos/Conversacion";
import { Entorno } from "./modulos/hilos/Entorno";
import { Resguardo } from "./modulos/hilos/Resguardo";
import { Controles } from "./modulos/motores/Controles";
import { ListaMotores } from "./modulos/motores/ListaMotores";
import { sinCuota } from "./modulos/motores/cuotas";
import { Motores } from "./modulos/motores/Motores";
import { eleccionValida, nombreModelo, usable, type Eleccion } from "./modulos/motores/motores";
import { Relevo } from "./modulos/motores/Relevo";
import { LineaPermiso, Permisos } from "./modulos/permisos/Permisos";
import { Reglas } from "./modulos/permisos/Reglas";
import { AgregarProyecto, SinProyectos } from "./modulos/proyectos/AgregarProyecto";
import { BarraProyectos } from "./modulos/proyectos/BarraProyectos";
import type { Motor, Puente } from "./puente";
import { ArrowLeft, PanelRight, Settings } from "lucide-react";
import { explicar, textos } from "./textos/es";
import { Boton } from "./ui/Boton";
import { Pestanas } from "./ui/Pestanas";
import { Simbolo } from "./ui/Simbolo";
import { useAhora } from "./ui/useAhora";
import "./App.css";

const ANCHO_CON_ENTORNO = 1280;

type Datos = { proyectos: Proyecto[]; hilos: Hilo[] };
type Cuotas = Partial<Record<Ia, CuotaDeIa>>;
export const VISTAS = ["hilo", "trabajo", "contexto", "motores", "ajustes"] as const;
export type Vista = (typeof VISTAS)[number];
/** Las partes del proyecto elegido. */
const PESTANAS = (["hilo", "trabajo", "contexto"] as const).map((id) => ({ id, nombre: textos.pestanas[id] }));

/** Lo que más urge de varios hilos, para la barra. */
const URGENCIA: Estado["tipo"][] = ["EsperaPermiso", "Trabajando", "EsperaCuota", "EsperaLugar", "Interrumpido", "Listo"];
const urgente = (hilos: Hilo[]) => [...hilos].sort((a, b) => URGENCIA.indexOf(a.estado.tipo) - URGENCIA.indexOf(b.estado.tipo))[0]?.estado;

const porIa = (lista: CuotaDeIa[]): Cuotas => Object.fromEntries(lista.map((c) => [c.ia, c]));

const agregarA = <T extends { id: number }>(lista: T[], uno: T) =>
  lista.some((x) => x.id === uno.id) ? lista.map((x) => (x.id === uno.id ? uno : x)) : [...lista, uno];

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
  const [cuotas, setCuotas] = useState<Cuotas>({});
  // En una ventana angosta taparía la conversación.
  const [entorno, setEntorno] = useState(() => window.innerWidth >= ANCHO_CON_ENTORNO);
  const ahora = useAhora();
  const borradores = useRef(new Map<number, string>());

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

  const cargar = useCallback(async () => {
    setFallo(null);
    revisarIas();
    // Lo que ya llegó por aviso es más nuevo. Sin cuotas, lo demás sigue funcionando.
    void puente.cuotas().then((lista) => setCuotas((c) => ({ ...porIa(lista), ...c })), () => {});
    try {
      const [proyectos] = await Promise.all([puente.proyectos(), releerPendientes()]);
      const hilos = await Promise.all(proyectos.map((p) => puente.hiloPrincipal(p.id).then(() => puente.hilos(p.id))));
      setDatos({ proyectos, hilos: hilos.flat() });
    } catch (e) {
      setFallo(explicar(e));
    }
  }, [puente, releerPendientes, revisarIas]);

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
      else if (aviso.tipo === "Cuota") setCuotas((c) => ({ ...c, [aviso.dato.ia]: aviso.dato }));
      else if (aviso.tipo === "HiloEvento") {
        const { hilo, evento } = aviso.dato;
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
  }, [puente, cargar, conHilo]);

  const modeloDe = useCallback((ia: Ia, id: string | null) => nombreModelo(motores ?? [], ia, id), [motores]);

  const avisoFallo = fallo && (
    <div className="app-fallo" role="alert">
      <p>
        {textos.fallo.cargar} {fallo}
      </p>
      <Boton onClick={() => void cargar()}>{textos.fallo.reintentar}</Boton>
    </div>
  );

  const proyecto = datos?.proyectos.find((p) => p.id === elegido) ?? datos?.proyectos[0];
  const hilosDe = (p: Proyecto) =>
    (datos?.hilos ?? []).filter((h) => h.proyecto === p.id).map((h) => ({ ...h, estado: estados[h.id] ?? h.estado }));
  const hilos = proyecto ? hilosDe(proyecto) : [];
  const hilo = hilos.find((h) => h.id === abiertos[proyecto!.id]) ?? hilos.find((h) => h.copia === null);
  const delHilo = pendientes.filter((s) => s.hilo === hilo?.id);

  const elegir = (id: number, cambio: Partial<Eleccion>) => setElecciones((es) => ({ ...es, [id]: { ...es[id], ...cambio } }));

  function caja(proyecto: Proyecto, hilo: Hilo, ultima: Ia | null) {
    const { ias, modo } = proyecto.reglas;
    const elegida = elecciones[hilo.id];
    // Mientras se revisan las IAs ya se puede escribir: elige el reparto.
    if (!motores) return { ia: ultima ?? ias[0]!, eleccion: { ia: null, modelo: null, esfuerzo: null, modo: elegida?.modo ?? modo }, controles: null };
    // Sin freno solo se ofrece donde la persona lo encendió, en Ajustes.
    const ofrecidos = modo === "SinFreno" ? motores : motores.map((m) => ({ ...m, modos: m.modos.filter((x) => x !== "SinFreno") }));
    const { ia, motor, eleccion } = eleccionValida(ofrecidos, ias, ultima, modo, elegida);
    const controles = motor && eleccion && (
      <Controles motores={ofrecidos} ias={ias} motor={motor} eleccion={eleccion} alElegir={(cambio) => elegir(hilo.id, cambio)} />
    );
    return { ia, eleccion, controles };
  }

  /** Las que pueden seguir si la actual se detiene; las que tienen cuota, primero. */
  const relevos = (proyecto: Proyecto) =>
    proyecto.reglas.ias
      .filter((ia) => motores?.some((m) => m.ia === ia && usable(m)))
      .map((ia) => ({ ia, conCuota: !sinCuota(cuotas[ia], ahora) }))
      .sort((a, b) => Number(b.conCuota) - Number(a.conCuota));

  async function actualizarCuotas() {
    await puente.actualizarCuotas();
    const lista = await puente.cuotas();
    setCuotas((c) => ({ ...c, ...porIa(lista) }));
  }

  const alHilo = () => setVista("hilo");

  function abrirHilo(nuevo: Hilo, estrena: boolean) {
    setDatos((d) => d && { ...d, hilos: agregarA(d.hilos, nuevo) });
    setAbiertos((a) => ({ ...a, [nuevo.proyecto]: nuevo.id }));
    if (estrena) borradores.current.set(nuevo.id, textos.trabajo.borrador);
    alHilo();
  }

  const alGuardado = (p: Proyecto) => setDatos((d) => d && { ...d, proyectos: agregarA(d.proyectos, p) });

  function principal() {
    if (vista === "ajustes")
      return (
        <Ajustes
          puente={puente}
          alVolver={alHilo}
          permisos={proyecto && <Reglas key={proyecto.id} puente={puente} proyecto={proyecto} alGuardado={alGuardado} />}
        />
      );
    if (vista === "motores")
      return (
        <Motores
          motores={motores}
          cuotas={cuotas}
          actualizar={actualizarCuotas}
          alVolver={alHilo}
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
    if (!datos) return avisoFallo || <p className="app-cargando">{textos.hilo.cargando}</p>;
    if (formulario)
      return (
        <AgregarProyecto
          puente={puente}
          ias={motores && motores.filter(usable).map((m) => m.ia)}
          alRevisar={revisarIas}
          alCancelar={() => setFormulario(false)}
          alAgregado={(nuevo) =>
            void conHilo(nuevo).then(
              () => {
                setElegido(nuevo.id);
                setFormulario(false);
              },
              (e) => {
                setFormulario(false);
                setFallo(explicar(e));
              },
            )
          }
        />
      );
    if (!proyecto || !hilo) return avisoFallo || <SinProyectos alAgregar={() => setFormulario(true)} />;
    const cabecera = (
      <header className="app-cabecera">
        <h1>{proyecto.nombre}</h1>
        <Pestanas etiqueta={textos.pestanas.etiqueta} opciones={PESTANAS} valor={vista as (typeof PESTANAS)[number]["id"]} alElegir={setVista} />
        {vista === "hilo" && (
          <Boton className="app-entorno" aria-expanded={entorno} aria-label={entorno ? textos.entorno.ocultar : textos.entorno.ver} title={entorno ? textos.entorno.ocultar : textos.entorno.ver} onClick={() => setEntorno(!entorno)}>
            <PanelRight size={16} aria-hidden="true" />
          </Boton>
        )}
      </header>
    );
    if (vista === "contexto")
      return (
        <>
          {cabecera}
          <Contexto key={proyecto.id} puente={puente} proyecto={proyecto} />
        </>
      );
    if (vista === "trabajo")
      return (
        <>
          {cabecera}
          <Trabajo key={proyecto.id} puente={puente} proyecto={proyecto} hilos={hilos} alAbrir={(h, nuevo) => abrirHilo(h, nuevo)} />
        </>
      );
    return (
      <>
        {cabecera}
        {hilo.copia !== null && (
          <div className="app-copia">
            <Boton aria-label={textos.trabajo.volver} title={textos.trabajo.volver} onClick={() => setAbiertos(({ [proyecto.id]: _, ...resto }) => resto)}>
              <ArrowLeft size={16} aria-hidden="true" />
            </Boton>
            <div>
              <strong>{nombreCopia({ carpeta: hilo.copia })}</strong>
              <small>
                {textos.trabajo.hilo(proyecto.nombre)} <code>{hilo.copia}</code>
              </small>
            </div>
          </div>
        )}
        {avisoFallo}
        <div className="app-hilo">
          <Resguardo key={hilo.id}>
            <Conversacion
              puente={puente}
              hilo={hilo}
              caja={(ultima) => caja(proyecto, hilo, ultima)}
              relevos={relevos(proyecto)}
              permisos={<Permisos puente={puente} solicitudes={delHilo} releer={releerPendientes} />}
              hayPermiso={delHilo.length > 0}
              nombreModelo={modeloDe}
              LineaPermiso={LineaPermiso}
              alRevisarIas={revisarIas}
              borrador={borradores.current.get(hilo.id) ?? ""}
              alEscribir={(texto) => borradores.current.set(hilo.id, texto)}
            />
          </Resguardo>
          {entorno && <Entorno key={`entorno-${hilo.id}`} puente={puente} proyecto={proyecto} hilo={hilo} />}
        </div>
      </>
    );
  }

  return (
    <div className="app">
      <aside className="app-barra">
        <div className="app-marca">
          <Simbolo />
          {textos.app}
        </div>
        <BarraProyectos
          proyectos={(datos?.proyectos ?? []).map((p) => {
            const suyos = hilosDe(p);
            return { proyecto: p, estado: urgente(suyos), teNecesita: pendientes.some((s) => suyos.some((h) => h.id === s.hilo)) };
          })}
          elegido={formulario ? null : (proyecto?.id ?? null)}
          alElegir={(id) => {
            setElegido(id);
            setFormulario(false);
            // En Ajustes, elegir otro proyecto enseña sus permisos.
            setVista((v) => (v === "ajustes" ? v : "hilo"));
          }}
          alAgregar={() => {
            setFormulario(true);
            setVista("hilo");
          }}
        />
        <ListaMotores motores={motores} cuotas={cuotas} alAbrir={() => setVista("motores")} />
        <button type="button" className="app-ajustes" aria-current={vista === "ajustes" ? "page" : undefined} onClick={() => setVista("ajustes")}>
          <Settings size={16} aria-hidden="true" />
          {textos.ajustes.titulo}
        </button>
      </aside>
      <main className="app-hoja">{principal()}</main>
    </div>
  );
}
