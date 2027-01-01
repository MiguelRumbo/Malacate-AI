import { BookOpen, Hand, ShieldCheck, Sparkles, TriangleAlert } from "lucide-react";
import type { Ia, Modo } from "../../contratos";
import type { Motor } from "../../puente";
import { textos } from "../../textos/es";
import { Menu } from "../../ui/Menu";
import { nombreModelo, puede, type Eleccion } from "./eleccion";

const t = textos.menus;
const nombres: Record<string, string> = textos.esfuerzos.nombres;
const ICONOS = { Plan: BookOpen, Preguntar: Hand, Auto: ShieldCheck, SinFreno: TriangleAlert };

/** Solo OpenCode tiene de los dos: las demás siempre salen a internet. */
const donde = (ia: Ia, local: boolean) => (ia !== "OpenCode" ? undefined : local ? t.enEsteEquipo : t.porInternet);

type Props = {
  motores: Motor[];
  /** Las del proyecto. */
  ias: Ia[];
  /** La que se enseña. */
  motor: Motor;
  /** Cómo va cada una con su límite, si lo informa. */
  uso: (ia: Ia) => string | undefined;
  eleccion: Eleccion;
  /** Solo lo que la persona cambió. */
  alElegir: (cambio: Partial<Eleccion>) => void;
};

export function Controles({ motores, ias, motor, uso, eleccion, alElegir }: Props) {
  const varias = ias.length > 1;
  const aMano = !varias || eleccion.ia !== null;
  const quienes = ias.flatMap((ia) => {
    const suyo = motores.find((m) => m.ia === ia);
    return puede(suyo, eleccion.modo) ? [suyo] : [];
  });
  // Con «Que elija Malacate» el modelo lo pone el reparto; al elegir uno, también se elige su IA.
  const modelos = quienes.flatMap(({ ia, modelos }) => [
    { id: `${ia}:`, nombre: t.deSiempre, ia, grupo: textos.ias[ia] },
    ...modelos.map((m) => ({ id: `${ia}:${m.id}`, nombre: m.nombre, detalle: donde(ia, m.local), ia, grupo: textos.ias[ia] })),
  ]);
  const esfuerzos = motor.modelos.find((m) => m.id === eleccion.modelo)?.esfuerzos ?? [];
  const modelo = nombreModelo(motores, motor.ia, eleccion.modelo);
  const esfuerzo = eleccion.esfuerzo && (nombres[eleccion.esfuerzo] ?? eleccion.esfuerzo);

  function conModelo(id: string) {
    const corte = id.indexOf(":");
    const ia = id.slice(0, corte) as Ia;
    alElegir({ ia, modelo: id.slice(corte + 1) || null, ...(ia !== motor.ia && { esfuerzo: null }) });
  }

  return (
    <>
      <Menu
        etiqueta={t.quien}
        haciaArriba
        valor={aMano ? motor.ia : ""}
        muestra={aMano ? [textos.ias[motor.ia], modelo, esfuerzo].filter(Boolean).join(", ") : undefined}
        opciones={[
          ...(varias ? [{ id: "", nombre: t.automatico.nombre, detalle: eleccion.ia ? t.automatico.detalle : t.ahora(textos.ias[motor.ia]), icono: Sparkles }] : []),
          ...quienes.map(({ ia, modelos }) => ({ id: ia, nombre: textos.ias[ia], detalle: uso(ia) ?? (modelos.length > 0 && modelos.every((m) => m.local) ? donde(ia, true) : undefined), ia })),
        ]}
        alElegir={(ia) => alElegir(ia ? { ia: ia as Ia, ...(ia !== motor.ia && { modelo: null, esfuerzo: null }) } : { ia: null, modelo: null, esfuerzo: null })}
        otra={{
          nombre: t.modeloYEsfuerzo,
          valores: aMano ? [`${motor.ia}:${eleccion.modelo ?? ""}`, `=${eleccion.esfuerzo ?? ""}`] : [],
          opciones: [
            ...modelos,
            ...(esfuerzos.length ? [{ id: "=", nombre: textos.esfuerzos.deSiempre, grupo: t.esfuerzo }, ...esfuerzos.map((id) => ({ id: `=${id}`, nombre: nombres[id] ?? id, grupo: t.esfuerzo }))] : []),
          ],
          alElegir: (id) => (id.startsWith("=") ? alElegir({ ia: motor.ia, esfuerzo: id.slice(1) || null }) : conModelo(id)),
        }}
      />
      <Menu
        etiqueta={t.modo}
        haciaArriba
        icono={<ShieldCheck size={16} aria-hidden="true" />}
        valor={eleccion.modo}
        opciones={motor.modos.map((id) => ({ id, ...textos.modos[id], icono: ICONOS[id] }))}
        alElegir={(modo) => alElegir({ modo: modo as Modo })}
      />
    </>
  );
}
