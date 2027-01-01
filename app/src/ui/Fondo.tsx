import { useEffect, useLayoutEffect, useState } from "react";
import type { Fondo as Cual, Hora, Vidrio } from "../contratos";
import { horaDe, IMAGENES, type Imagen } from "./fondos";
import { useLento } from "./useLento";
import "./Fondo.css";
import "./Vidrio.css";

export type Apariencia = { fondo: Cual; hora: Hora | null; vidrio: Vidrio; vidrio_solo: boolean };

/** La hora de la imagen; si sigue al equipo, cambia sola. */
export function useHora(fija: Hora | null): Hora {
  const [del, setDel] = useState(() => horaDe(new Date()));
  useEffect(() => {
    if (fija) return;
    const mirar = () => setDel(horaDe(new Date()));
    mirar();
    const reloj = setInterval(mirar, 60_000);
    return () => clearInterval(reloj);
  }, [fija]);
  return fija ?? del;
}

const VARIABLES = ["--imagen", "--otra-vez", "--velo", "--detras-claro", "--detras-oscuro"];

function poner(imagen: Imagen | null) {
  const { style } = document.documentElement;
  if (!imagen) return VARIABLES.forEach((v) => style.removeProperty(v));
  const url = (ruta: string) => `url("${ruta}")`;
  style.setProperty("--imagen", url(imagen.grande));
  // Para el tema oscuro: cuánto se apaga, y si antes se multiplica por sí misma.
  style.setProperty("--otra-vez", imagen.doble ? url(imagen.grande) : "none");
  style.setProperty("--velo", `color-mix(in srgb, var(--negro) ${imagen.velo}%, transparent)`);
  style.setProperty("--detras-claro", url(imagen.vidrio));
  style.setProperty("--detras-oscuro", url(imagen.vidrioOscuro));
}

/** La imagen de atrás, su luz y qué tan denso es el vidrio. Nada más esto escribe en la raíz de la página. */
export function Fondo({ fondo, hora, vidrio, vidrio_solo }: Apariencia) {
  const suya = useHora(hora);
  const lento = useLento(vidrio_solo && vidrio !== "Apagado" && fondo !== "Ninguno");
  const apagado = vidrio === "Apagado" || fondo === "Ninguno" || lento;
  const imagen = apagado ? null : IMAGENES[fondo][suya];
  useLayoutEffect(() => {
    const { dataset } = document.documentElement;
    dataset.vidrio = apagado ? "Apagado" : vidrio;
    if (apagado) delete dataset.hora;
    else dataset.hora = suya;
    if (imagen?.oscura) dataset.oscura = "";
    else delete dataset.oscura;
    poner(imagen);
  }, [apagado, vidrio, suya, imagen]);
  return <div className="fondo" aria-hidden="true" />;
}
