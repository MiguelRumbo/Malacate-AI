import { Plus } from "lucide-react";
import type { Estado, Proyecto } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import "./proyectos.css";

const t = textos.proyectos;

export type ProyectoEnBarra = { proyecto: Proyecto; estado: Estado | undefined; teNecesita: boolean };

function estadoDe({ estado, teNecesita }: ProyectoEnBarra) {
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
  alAgregar: () => void;
};

export function BarraProyectos({ proyectos, elegido, alElegir, alAgregar }: Props) {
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
              <button type="button" aria-current={p.proyecto.id === elegido ? "page" : undefined} onClick={() => alElegir(p.proyecto.id)}>
                <span className="proyectos-nombre">{p.proyecto.nombre}</span>
                <span className={`proyectos-estado ${estado}`}>{t.estado[estado]}</span>
              </button>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
