import { ChartColumn, Container, Database, Download, Folder, House, Search, Settings, type LucideIcon } from "lucide-react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import type { Extension } from "./contratos";
import { textos } from "./textos/es";
import { Cifras } from "./ui/Cifras";
import { Simbolo } from "./ui/Simbolo";
import { useAngosta } from "./ui/useAngosta";

const t = textos.barra;
const ICONOS: Record<Extension, LucideIcon> = { Docker: Container, Bases: Database };

type Props = {
  /** Cuántas cosas esperan a la persona. */
  cuantos: number;
  aqui: "inicio" | "ajustes" | "ias" | Extension | null;
  alBuscar: () => void;
  alInicio: () => void;
  alAjustes: () => void;
  alIas: () => void;
  /** Docker y las bases, solo si están encendidas. */
  extensiones: Extension[];
  alAbrirExtension: (cual: Extension) => void;
  /** `null`: no hay otra versión. */
  version: string | null;
  alVersion: () => void;
  /** La lista de proyectos con sus hilos. */
  proyectos: ReactNode;
  /** Cuánto llevan las IAs, en chico. */
  ias: ReactNode;
};

/** Lo que siempre está a la mano. En una ventana angosta se queda en íconos y los proyectos salen al pedirlos. */
export function Barra({ cuantos, aqui, alBuscar, alInicio, alAjustes, alIas, extensiones, alAbrirExtension, version, alVersion, proyectos, ias }: Props) {
  const angosta = useAngosta();
  const [viendo, setViendo] = useState(false);
  const lista = useRef<HTMLDivElement>(null);
  const boton = useRef<HTMLButtonElement>(null);

  // La lista que flota se va al elegir algo, al pulsar fuera o con Escape.
  useEffect(() => {
    if (!angosta) return setViendo(false);
    if (!viendo) return;
    lista.current?.querySelector<HTMLElement>("button")?.focus();
    const fuera = (e: MouseEvent) => {
      if (!lista.current?.contains(e.target as Node) && !boton.current?.contains(e.target as Node)) setViendo(false);
    };
    const tecla = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      setViendo(false);
      boton.current?.focus();
    };
    document.addEventListener("mousedown", fuera);
    document.addEventListener("keydown", tecla);
    return () => {
      document.removeEventListener("mousedown", fuera);
      document.removeEventListener("keydown", tecla);
    };
  }, [angosta, viendo]);

  const acceso = (nombre: string, Icono: LucideIcon, alPulsar: () => void, mas: { actual?: boolean; clase?: string; extra?: ReactNode; atajo?: string } = {}) => (
    <button
      type="button"
      className={`barra-acceso ${mas.clase ?? ""}`}
      aria-current={mas.actual ? "page" : undefined}
      aria-keyshortcuts={mas.atajo}
      aria-haspopup={mas.atajo ? "dialog" : undefined}
      aria-label={angosta ? nombre : undefined}
      title={angosta ? nombre : undefined}
      onClick={alPulsar}
    >
      <Icono size={16} aria-hidden="true" />
      <span className="barra-nombre">{nombre}</span>
      {mas.extra}
    </button>
  );

  return (
    <aside className={`barra-lado vidrio fino ${angosta ? "angosta" : ""}`}>
      <div className="barra-marca">
        <Simbolo />
        <span className="barra-nombre">{textos.app}</span>
      </div>
      <nav aria-label={t.accesos}>
        {acceso(textos.buscar.boton, Search, alBuscar, { atajo: "Control+K", extra: <kbd>{textos.buscar.tecla}</kbd> })}
        {acceso(textos.inicio.titulo, House, alInicio, {
          actual: aqui === "inicio",
          extra: cuantos > 0 && (
            <span className="barra-cuenta" aria-label={textos.inicio.cuantas(cuantos)}>
              <Cifras texto={String(cuantos)} />
            </span>
          ),
        })}
        {extensiones.map((cual) => (
          <span key={cual}>{acceso(textos.extensiones.nombres[cual], ICONOS[cual], () => alAbrirExtension(cual), { actual: aqui === cual })}</span>
        ))}
      </nav>
      {angosta ? (
        <div className="barra-flotante">
          <button ref={boton} type="button" className="barra-acceso" aria-label={t.proyectos} title={t.proyectos} aria-expanded={viendo} onClick={() => setViendo(!viendo)}>
            <Folder size={16} aria-hidden="true" />
          </button>
          {viendo && (
            <div
              ref={lista}
              className="encima"
              onClick={(e) => {
                if ((e.target as Element).closest("[data-lleva]")) setViendo(false);
              }}
            >
              {proyectos}
            </div>
          )}
        </div>
      ) : (
        proyectos
      )}
      <div className="barra-pie">
        {version !== null && acceso(t.version(version), Download, alVersion, { clase: "barra-version" })}
        {angosta ? acceso(textos.motores.tusIas, ChartColumn, alIas, { actual: aqui === "ias" }) : ias}
        {acceso(textos.ajustes.corto, Settings, alAjustes, { actual: aqui === "ajustes" })}
      </div>
    </aside>
  );
}

