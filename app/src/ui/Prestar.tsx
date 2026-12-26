import type { AccesoIa } from "../contratos";
import { textos } from "../textos/es";
import { Pestanas } from "./Pestanas";
import "./Prestar.css";

const t = textos.prestar;
const OPCIONES = (["Nada", "Leer", "Cambiar"] as const).map((id) => ({ id, nombre: t.opciones[id] }));

/** Qué puede hacer una IA con esto. */
export function Prestar({ valor, sinCambios = false, alElegir }: { valor: AccesoIa; sinCambios?: boolean; alElegir: (acceso: AccesoIa) => void }) {
  return (
    <section className="prestar">
      <h3>{t.titulo}</h3>
      <Pestanas juntas etiqueta={t.titulo} opciones={sinCambios ? OPCIONES.slice(0, 2) : OPCIONES} valor={valor} alElegir={alElegir} />
      <p>{t.detalle[valor]}</p>
    </section>
  );
}
