import { Gauge, ShieldCheck } from "lucide-react";
import type { Modo } from "../../contratos";
import type { Motor } from "../../puente";
import { textos } from "../../textos/es";
import { Menu } from "../../ui/Menu";
import type { Eleccion } from "./motores";

const t = textos.menus;
const nombres: Record<string, string> = textos.esfuerzos.nombres;

export function Controles({ motor, eleccion, alElegir }: { motor: Motor; eleccion: Eleccion; alElegir: (e: Eleccion) => void }) {
  const esfuerzos = motor.modelos.find((m) => m.id === eleccion.modelo)?.esfuerzos ?? [];
  const ia = motor.ia;
  return (
    <>
      <Menu
        etiqueta={t.modelo}
        haciaArriba
        valor={eleccion.modelo ?? ""}
        opciones={[
          { id: "", nombre: t.deSiempre(textos.ias[ia]), ia },
          ...motor.modelos.map((m) => ({ id: m.id, nombre: `${textos.ias[ia]}, ${m.nombre}`, ia })),
        ]}
        alElegir={(id) => alElegir({ ...eleccion, modelo: id || null })}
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
          alElegir={(id) => alElegir({ ...eleccion, esfuerzo: id || null })}
        />
      )}
      <Menu
        etiqueta={t.modo}
        haciaArriba
        icono={<ShieldCheck size={15} aria-hidden="true" />}
        valor={eleccion.modo}
        opciones={motor.modos.map((id) => ({ id, ...textos.modos[id] }))}
        alElegir={(modo) => alElegir({ ...eleccion, modo: modo as Modo })}
      />
    </>
  );
}
