import { useCallback, useEffect, useRef, useState } from "react";
import type { Estado, Hilo, Ia, Proyecto, Solicitud } from "./contratos";
import { Conversacion } from "./modulos/hilos/Conversacion";
import { Resguardo } from "./modulos/hilos/Resguardo";
import { Controles } from "./modulos/motores/Controles";
import { ListaMotores } from "./modulos/motores/ListaMotores";
import { eleccionValida, nombreModelo, usable, type Eleccion } from "./modulos/motores/motores";
import { LineaPermiso, Permisos } from "./modulos/permisos/Permisos";
import { AgregarProyecto, SinProyectos } from "./modulos/proyectos/AgregarProyecto";
import { BarraProyectos } from "./modulos/proyectos/BarraProyectos";
import type { Motor, Puente } from "./puente";
import { explicar, textos } from "./textos/es";
import { Boton } from "./ui/Boton";
import { Simbolo } from "./ui/Simbolo";
import "./App.css";

type Datos = { proyectos: Proyecto[]; hilos: Hilo[] };

const agregarA = <T extends { id: number }>(lista: T[], uno: T) =>
  lista.some((x) => x.id === uno.id) ? lista.map((x) => (x.id === uno.id ? uno : x)) : [...lista, uno];

/** `agregando` abre el formulario de entrada; solo lo usa el modo de navegador. */
export function App({ puente, agregando = false }: { puente: Puente; agregando?: boolean }) {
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
  const [formulario, setFormulario] = useState(agregando);
  const [elecciones, setElecciones] = useState<Record<number, Eleccion>>({});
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
    try {
      const [proyectos] = await Promise.all([puente.proyectos(), releerPendientes()]);
      const hilos = await Promise.all(proyectos.map((p) => puente.hiloPrincipal(p.id)));
      setDatos({ proyectos, hilos });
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
      else if (aviso.tipo === "Permiso") setPendientes((p) => agregarA(p, aviso.dato));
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
  const hiloDe = (p: Proyecto) => {
    const hilo = datos?.hilos.find((h) => h.proyecto === p.id);
    return hilo && { ...hilo, estado: estados[hilo.id] ?? hilo.estado };
  };
  const hilo = proyecto && hiloDe(proyecto);
  const ia = proyecto?.reglas.ias[0];
  const motor = motores?.find((m) => m.ia === ia);
  const eleccion =
    !proyecto || !hilo
      ? null
      : motores
        ? eleccionValida(motor, proyecto.reglas.modo, elecciones[hilo.id])
        : { modelo: null, esfuerzo: null, modo: proyecto.reglas.modo };
  const delHilo = pendientes.filter((s) => s.hilo === hilo?.id);

  function principal() {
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
    if (!proyecto || !hilo || !ia) return avisoFallo || <SinProyectos alAgregar={() => setFormulario(true)} />;
    return (
      <>
        <header className="app-cabecera">
          <h1>{proyecto.nombre}</h1>
          <code>{proyecto.carpeta}</code>
        </header>
        {avisoFallo}
        <Resguardo key={hilo.id}>
          <Conversacion
            puente={puente}
            hilo={hilo}
            ia={ia}
            eleccion={eleccion}
            controles={
              motor && eleccion && <Controles motor={motor} eleccion={eleccion} alElegir={(e) => setElecciones((es) => ({ ...es, [hilo.id]: e }))} />
            }
            permisos={<Permisos puente={puente} solicitudes={delHilo} releer={releerPendientes} />}
            hayPermiso={delHilo.length > 0}
            nombreModelo={modeloDe}
            LineaPermiso={LineaPermiso}
            alRevisarIas={revisarIas}
            borrador={borradores.current.get(hilo.id) ?? ""}
            alEscribir={(texto) => borradores.current.set(hilo.id, texto)}
          />
        </Resguardo>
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
            const h = hiloDe(p);
            return { proyecto: p, estado: h?.estado, teNecesita: pendientes.some((s) => s.hilo === h?.id) };
          })}
          elegido={formulario ? null : (proyecto?.id ?? null)}
          alElegir={(id) => {
            setElegido(id);
            setFormulario(false);
          }}
          alAgregar={() => setFormulario(true)}
        />
        <ListaMotores motores={motores} />
      </aside>
      <main className="app-hoja">{principal()}</main>
    </div>
  );
}
