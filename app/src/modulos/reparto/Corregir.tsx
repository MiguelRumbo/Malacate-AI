import { useState } from "react";
import type { Envio, Ia, Proyecto, ReglaDeReparto, Tarea } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Menu } from "../../ui/Menu";
import "./reparto.css";

const t = textos.corregir;
const TAREAS = Object.keys(textos.tareas) as Tarea[];

type Props = {
  puente: Puente;
  proyecto: Proyecto;
  /** Quién hizo el último turno y con qué tipo de trabajo. */
  ia: Ia;
  tarea: Tarea;
  /** Las demás del proyecto que se pueden usar. */
  otras: Ia[];
  nombreModelo: (ia: Ia, id: string | null) => string | null;
  /** Lo que llevará el próximo mensaje. */
  alElegir: (cambio: Partial<Pick<Envio, "ia" | "modelo" | "esfuerzo" | "tarea">>) => void;
  alGuardado: (proyecto: Proyecto) => void;
};

/** Las reglas con una más: para esa tarea, primero esa IA y después las que ya estaban. */
export function conSiempre(reglas: ReglaDeReparto[], tarea: Tarea, ia: Ia): ReglaDeReparto[] {
  const valen = reglas.filter((r) => r.encendida && r.tareas.includes(tarea));
  const antes = [...valen].sort((a, b) => a.tareas.length - b.tareas.length)[0];
  const suya = antes?.usa.find((u) => u.ia === ia) ?? { ia, modelo: null, esfuerzo: null };
  const nueva: ReglaDeReparto = {
    id: Math.max(0, ...reglas.map((r) => r.id)) + 1,
    texto: t.regla(textos.tareas[tarea], textos.ias[ia]),
    encendida: true,
    tareas: [tarea],
    usa: [suya, ...(antes?.usa.filter((u) => u.ia !== ia) ?? [])],
    otra_empresa: antes?.otra_empresa ?? false,
    origen: "Persona",
  };
  // La que ya era solo para esto se reemplaza: dos iguales se contradirían.
  return [nueva, ...reglas.filter((r) => !(r.origen === "Persona" && r.tareas.length === 1 && r.tareas[0] === tarea))];
}

/** Se usa con `key` del turno. */
export function Corregir({ puente, proyecto, ia, tarea, otras, nombreModelo, alElegir, alGuardado }: Props) {
  const [sigue, setSigue] = useState<{ ia: Ia; modelo: string | null } | null>(null);
  const [otra, setOtra] = useState<Tarea | null>(null);
  const [guardada, setGuardada] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function corregir(id: string) {
    setError(null);
    setGuardada(false);
    const [clase, cual] = id.split(":") as [string, string];
    if (clase === "ia") {
      setOtra(null);
      setSigue({ ia: cual as Ia, modelo: null });
      return alElegir({ ia: cual as Ia, modelo: null, esfuerzo: null });
    }
    const nueva = cual as Tarea;
    setSigue(null);
    setOtra(nueva);
    alElegir({ tarea: nueva });
    // Dentro de un hilo sigue la que venía: para que la regla cuente hay que pedir a la que ella elige.
    const dicho = await puente.ensayarReparto(proyecto.id, nueva).catch((e) => void setError(explicar(e)));
    if (dicho?.tipo !== "Trabaja") return;
    const { ia, modelo, esfuerzo } = dicho.dato;
    setSigue({ ia, modelo });
    alElegir({ ia, modelo, esfuerzo, tarea: nueva });
  }

  async function siempre(cual: Ia) {
    setError(null);
    try {
      alGuardado(await puente.cambiarReglas(proyecto.id, { ...proyecto.reglas, reparto: conSiempre(proyecto.reglas.reparto, tarea, cual) }));
      setGuardada(true);
    } catch (e) {
      setError(explicar(e));
    }
  }

  return (
    <div className="corregir">
      <span>{t.como(textos.ias[ia], textos.tareas[tarea])}</span>
      <Menu
        etiqueta={t.etiqueta}
        rotulo={t.boton}
        haciaArriba
        valor=""
        opciones={[
          ...otras.map((una) => ({ id: `ia:${una}`, nombre: textos.ias[una], ia: una, grupo: t.otraIa })),
          ...TAREAS.filter((una) => una !== tarea).map((una) => ({ id: `tarea:${una}`, nombre: textos.tareas[una], grupo: t.otroTrabajo })),
        ]}
        alElegir={(id) => void corregir(id)}
      />
      <span role="status">
        {[otra && t.cuenta(textos.tareas[otra]), sigue && t.sigue(textos.ias[sigue.ia], nombreModelo(sigue.ia, sigue.modelo)), guardada && t.guardada].filter(Boolean).join(" ")}
      </span>
      {sigue && !otra && !guardada && <Boton onClick={() => void siempre(sigue.ia)}>{t.siempre(textos.tareas[tarea])}</Boton>}
      {error && <span role="alert">{error}</span>}
    </div>
  );
}
