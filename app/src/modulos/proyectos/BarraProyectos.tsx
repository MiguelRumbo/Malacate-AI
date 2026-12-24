import { Plus } from "lucide-react";
import type { Estado, Ia, Proyecto } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import "./proyectos.css";

const t = textos.proyectos;

type HiloEnBarra = { id: number; nombre: string; ia: Ia | null; estado: Estado };
export type ProyectoEnBarra = {
  proyecto: Proyecto;
  estado: Estado | undefined;
  teNecesita: boolean;
  /** Los que están abiertos, sin el chat del proyecto. */
  hilos: HiloEnBarra[];
};

function estadoDe({ estado, teNecesita }: Pick<ProyectoEnBarra, "estado"> & { teNecesita?: boolean }) {
  if (teNecesita || estado?.tipo === "EsperaPermiso") return "teNecesita";
  if (estado?.tipo === "Trabajando") return "trabajando";
  if (estado?.tipo === "EsperaCuota") return "espera";
  if (estado?.tipo === "EsperaLugar") return "enFila";
  return estado?.tipo === "Interrumpido" ? "interrumpido" : "quieto";
}

type Props = {
  proyectos: ProyectoEnBarra[];
  elegido: number | null;
  alElegir: (id: number) => void;
  /** El que se ve ahora; `null`, el chat del proyecto. */
  hiloElegido: number | null;
  alElegirHilo: (hilo: number) => void;
  alAbrirHilo: () => void;
  alAgregar: () => void;
};

export function BarraProyectos({ proyectos, elegido, alElegir, hiloElegido, alElegirHilo, alAbrirHilo, alAgregar }: Props) {
  return (
    <nav className="proyectos" aria-label={textos.barra.proyectos}>
      <div className="barra-titulo">
        {textos.barra.proyectos}
        <Boton className="proyectos-mas" aria-label={t.agregar} title={t.agregar} onClick={alAgregar}>
          <Plus size={16} aria-hidden="true" />
        </Boton>
      </div>
      <ul>
        {proyectos.map((p) => {
          const estado = estadoDe(p);
          return (
            <li key={p.proyecto.id}>
              <button type="button" aria-current={p.proyecto.id === elegido ? (hiloElegido === null ? "page" : "true") : undefined} onClick={() => alElegir(p.proyecto.id)}>
                <span className="proyectos-nombre">{p.proyecto.nombre}</span>
                <span className={`proyectos-estado ${estado}`}>{t.estado[estado]}</span>
              </button>
              {p.proyecto.id === elegido && (
                <ul className="proyectos-hilos" aria-label={t.hilos(p.proyecto.nombre)}>
                  {p.hilos.map((h) => {
                    const suyo = estadoDe(h);
                    return (
                      <li key={h.id}>
                        <button type="button" className={h.ia ? `ia-${h.ia}` : undefined} aria-current={h.id === hiloElegido ? "page" : undefined} onClick={() => alElegirHilo(h.id)}>
                          <span className="proyectos-nombre">{h.nombre}</span>
                          <span className={`proyectos-estado ${suyo}`}>
                            {h.ia && (
                              <>
                                <span className="punto" aria-hidden="true" /> {textos.ias[h.ia]}
                                {" · "}
                              </>
                            )}
                            {t.estado[suyo]}
                          </span>
                        </button>
                      </li>
                    );
                  })}
                  <li>
                    <button type="button" className="proyectos-abrir" onClick={alAbrirHilo}>
                      <Plus size={14} aria-hidden="true" /> {textos.abrirHilo.abrir}
                    </button>
                  </li>
                </ul>
              )}
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
