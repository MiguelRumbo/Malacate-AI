import type { ReactNode } from "react";
import { textos } from "../../textos/es";
import { Pestanas } from "../../ui/Pestanas";
import "./ajustes.css";

const t = textos.ajustes;
const PARTES = (["permisos", "aislamiento"] as const).map((id) => ({ id, nombre: t.partesDelProyecto[id] }));
export type ParteDelProyecto = (typeof PARTES)[number]["id"];

type Props = { nombre: string; parte: ParteDelProyecto; alElegir: (parte: ParteDelProyecto) => void; permisos: ReactNode; aislamiento: ReactNode };

/** Los de un solo proyecto. Los de toda la app están en `Ajustes`. */
export function AjustesProyecto({ nombre, parte, alElegir, permisos, aislamiento }: Props) {
  return (
    <div className="ajustes">
      <h2>{t.delProyecto(nombre)}</h2>
      <p>{t.delProyectoDetalle}</p>
      <Pestanas juntas etiqueta={t.delProyecto(nombre)} opciones={PARTES} valor={parte} alElegir={alElegir} />
      {parte === "permisos" ? permisos : aislamiento}
    </div>
  );
}
