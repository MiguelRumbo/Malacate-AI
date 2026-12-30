import { ChevronDown, ChevronRight, Plus } from "lucide-react";
import { useRef, useState } from "react";
import type { Hilo, Proyecto, Solicitud } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hace } from "../../ui/hora";
import { MarcaEstado } from "../../ui/MarcaEstado";
import { marcaDe, masUrgente, ordenar, type Marca } from "../../ui/estados";
import "./proyectos.css";

const t = textos.proyectos;

export type HiloEnBarra = { hilo: Hilo; nombre: string; pide?: Solicitud };
export type ComparacionEnBarra = { id: number; nombre: string; marca: Marca; texto: string };
export type ProyectoEnBarra = {
  proyecto: Proyecto;
  /** Su chat principal y los ayudantes: cuentan para el estado del proyecto. */
  propios: HiloEnBarra[];
  /** Los que la persona abrió y no archivó. */
  hilos: HiloEnBarra[];
  /** Las que faltan por elegir. Van en tinta: su color diría quién es. */
  comparaciones: ComparacionEnBarra[];
};

const conMarca = (h: HiloEnBarra) => ({ ...h, ...marcaDe(h.hilo, h.pide) });

type Props = {
  proyectos: ProyectoEnBarra[];
  elegido: number | null;
  alElegir: (id: number) => void;
  /** El que se ve ahora; `null`, el chat del proyecto. */
  hiloElegido: number | null;
  alElegirHilo: (hilo: Hilo) => void;
  comparacionElegida: number | null;
  alElegirComparacion: (proyecto: number, id: number) => void;
  alAgregar: () => void;
  ahora: number;
};

export function BarraProyectos({ proyectos, elegido, alElegir, hiloElegido, alElegirHilo, comparacionElegida, alElegirComparacion, alAgregar, ahora }: Props) {
  // Lo que la persona abrió o cerró a mano. Los demás: solo el elegido está abierto.
  const [abiertos, setAbiertos] = useState<Record<number, boolean>>({});
  const [terminados, setTerminados] = useState<Record<number, boolean>>({});
  // Nada cambia de lugar mientras el cursor está encima.
  const [encima, setEncima] = useState(false);
  const orden = useRef(new Map<number, number>());

  function acomodar(hilos: HiloEnBarra[]) {
    const lista = ordenar(hilos.map(conMarca));
    if (encima) return lista.sort((a, b) => (orden.current.get(a.hilo.id) ?? Infinity) - (orden.current.get(b.hilo.id) ?? Infinity));
    lista.forEach((h, i) => orden.current.set(h.hilo.id, i));
    return lista;
  }

  const renglon = ({ hilo, nombre, marca, texto }: ReturnType<typeof conMarca>) => (
    <li key={hilo.id}>
      <button type="button" className={`barra-hilo ${hilo.ia ? `ia-${hilo.ia}` : ""}`} aria-current={hilo.id === hiloElegido ? "page" : undefined} onClick={() => alElegirHilo(hilo)}>
        <span className="barra-tramo" aria-hidden="true">
          {hilo.antes && <span className={`ia-${hilo.antes}`} />}
          <span />
        </span>
        <span className="proyectos-nombre" title={visible(nombre)}>{nombre}</span>
        {hilo.movido !== null && <span className="barra-hace">{hace(hilo.movido, ahora)}</span>}
        <span className={`proyectos-estado ${marca}`}>
          <MarcaEstado marca={marca} />
          <span>{texto}</span>
          {hilo.ia && <span className="solo-lectores">, {textos.ias[hilo.ia]}</span>}
        </span>
      </button>
    </li>
  );

  return (
    <nav className="proyectos" aria-label={textos.barra.proyectos} onPointerEnter={() => setEncima(true)} onPointerLeave={() => setEncima(false)}>
      <div className="barra-titulo">
        {textos.barra.proyectos}
        <Boton className="proyectos-mas" aria-label={t.agregar} title={t.agregar} onClick={alAgregar}>
          <Plus size={16} aria-hidden="true" />
        </Boton>
      </div>
      <ul>
        {proyectos.map(({ proyecto: p, propios, hilos, comparaciones }) => {
          const abierto = abiertos[p.id] ?? p.id === elegido;
          // Plegado, dice lo que más urge de todo el proyecto.
          const { marca, texto } = masUrgente([...(abierto ? propios : [...propios, ...hilos]).map(conMarca), ...(abierto ? [] : comparaciones)]) ?? { marca: "quieto" as const, texto: "" };
          // Uno que entregó solo y nadie ha visto no se esconde.
          const hecho = ({ hilo }: { hilo: Hilo }) => hilo.situacion === "Terminado" && !hilo.sin_ver;
          const vivos = acomodar(hilos.filter((h) => !hecho(h)));
          const hechos = acomodar(hilos.filter(hecho));
          const Flecha = abierto ? ChevronDown : ChevronRight;
          return (
            <li key={p.id}>
              <div className="barra-proyecto">
                <button type="button" className="barra-flecha" aria-expanded={abierto} aria-label={t.hilos(p.nombre)} onClick={() => setAbiertos({ ...abiertos, [p.id]: !abierto })}>
                  <Flecha size={14} aria-hidden="true" />
                </button>
                <button type="button" className="barra-nombre" aria-current={p.id === elegido ? (hiloElegido === null ? "page" : "true") : undefined} onClick={() => alElegir(p.id)}>
                  <span className="proyectos-nombre" title={visible(p.nombre)}>{p.nombre}</span>
                  {vivos.length + comparaciones.length > 0 && <span className="barra-hace">{t.cuantos(vivos.length + comparaciones.length)}</span>}
                  {marca !== "quieto" && (
                    <span className={`proyectos-estado ${marca}`}>
                      <MarcaEstado marca={marca} />
                      <span>{texto}</span>
                    </span>
                  )}
                </button>
              </div>
              {abierto && (
                <ul className="proyectos-hilos" aria-label={t.hilos(p.nombre)}>
                  {comparaciones.map((c) => (
                    <li key={`comparar-${c.id}`}>
                      <button type="button" className="barra-hilo" aria-current={c.id === comparacionElegida ? "page" : undefined} onClick={() => alElegirComparacion(p.id, c.id)}>
                        <span className="barra-tramo" aria-hidden="true">
                          <span />
                        </span>
                        <span className="proyectos-nombre" title={visible(c.nombre)}>{c.nombre}</span>
                        <span className={`proyectos-estado ${c.marca}`}>
                          <MarcaEstado marca={c.marca} />
                          <span>{c.texto}</span>
                        </span>
                      </button>
                    </li>
                  ))}
                  {vivos.map(renglon)}
                  {hechos.length > 0 && (
                    <li>
                      <button type="button" className="barra-terminados" aria-expanded={!!terminados[p.id]} onClick={() => setTerminados({ ...terminados, [p.id]: !terminados[p.id] })}>
                        {t.terminados} <span>{hechos.length}</span>
                        {terminados[p.id] ? <ChevronDown size={13} aria-hidden="true" /> : <ChevronRight size={13} aria-hidden="true" />}
                      </button>
                    </li>
                  )}
                  {terminados[p.id] && hechos.map(renglon)}
                </ul>
              )}
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
