import { Gauge, ShieldCheck } from "lucide-react";
import type { Ia, Modo } from "../../contratos";
import type { Motor } from "../../puente";
import { textos } from "../../textos/es";
import { Menu } from "../../ui/Menu";
import { puede, type Eleccion } from "./eleccion";

const t = textos.menus;
const nombres: Record<string, string> = textos.esfuerzos.nombres;

/** Solo OpenCode tiene de los dos: las demás siempre salen a internet. */
const donde = (ia: Ia, local: boolean) => (ia !== "OpenCode" ? undefined : local ? t.enEsteEquipo : t.porInternet);

type Props = {
  motores: Motor[];
  /** Las del proyecto. */
  ias: Ia[];
  /** La que se enseña. */
  motor: Motor;
  eleccion: Eleccion;
  /** Solo lo que la persona cambió. */
  alElegir: (cambio: Partial<Eleccion>) => void;
};

export function Controles({ motores, ias, motor, eleccion, alElegir }: Props) {
  const esfuerzos = motor.modelos.find((m) => m.id === eleccion.modelo)?.esfuerzos ?? [];
  const varias = ias.length > 1;
  const opciones = ias.flatMap((ia) => {
    const suyo = motores.find((m) => m.ia === ia);
    if (!puede(suyo, eleccion.modo)) return [];
    const grupo = varias ? textos.ias[ia] : undefined;
    return [
      { id: `${ia}:`, nombre: t.deSiempre(textos.ias[ia]), ia, grupo },
      ...suyo.modelos.map((m) => ({ id: `${ia}:${m.id}`, nombre: `${textos.ias[ia]}, ${m.nombre}`, detalle: donde(ia, m.local), ia, grupo })),
    ];
  });
  return (
    <>
      <Menu
        etiqueta={t.modelo}
        haciaArriba
        valor={varias && !eleccion.ia ? "" : `${motor.ia}:${eleccion.modelo ?? ""}`}
        opciones={varias ? [{ id: "", ...t.automatico }, ...opciones] : opciones}
        alElegir={(id) => {
          if (!id) return alElegir({ ia: null, modelo: null, esfuerzo: null });
          const corte = id.indexOf(":");
          const ia = id.slice(0, corte) as Ia;
          alElegir({ ia, modelo: id.slice(corte + 1) || null, ...(ia !== motor.ia && { esfuerzo: null }) });
        }}
      />
      {esfuerzos.length > 0 && (
        <Menu
          etiqueta={t.esfuerzo}
          haciaArriba
          icono={<Gauge size={15} aria-hidden="true" />}
          valor={eleccion.esfuerzo ?? ""}
          opciones={[
            { id: "", nombre: textos.esfuerzos.deSiempre },
            ...esfuerzos.map((id) => ({ id, nombre: nombres[id] ?? id })),
          ]}
          alElegir={(id) => alElegir({ ia: motor.ia, esfuerzo: id || null })}
        />
      )}
      <Menu
        etiqueta={t.modo}
        haciaArriba
        icono={<ShieldCheck size={15} aria-hidden="true" />}
        valor={eleccion.modo}
        opciones={motor.modos.map((id) => {
          const suyo = textos.modosPropios[motor.ia]?.[id];
          const { nombre, detalle } = textos.modos[id];
          return { id, nombre, detalle: suyo ? `${detalle}. ${textos.enSuIa(textos.ias[motor.ia], suyo)}` : detalle };
        })}
        alElegir={(modo) => alElegir({ modo: modo as Modo })}
      />
    </>
  );
}
