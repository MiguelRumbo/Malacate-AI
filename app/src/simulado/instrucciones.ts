import type { ArchivoDeIa, DelProyecto, Ia, Lector, QueDice } from "../contratos";
import type { Puente } from "../puente";
import { textos } from "../textos/es";

const TARDA = 1500;

/** Un proyecto con sus archivos de IA, en memoria. */
export function instruccionesSimuladas(agentes: Pick<Puente, "crearAgente">): Pick<Puente, "archivosDeIa" | "interpretarArchivos" | "detenerInterpretar" | "noInterpretar" | "encenderPropuesta" | "mandarArchivos"> {
  let ultimo = 0;
  const todos = new Map<number, DelProyecto>();
  const t = textos.simulado.instrucciones;
  const lee = (ia: Ia, carga: Lector["carga"], solas: number | null, abiertas = 0): Lector => ({ ia, carga, solas, abiertas, entregadas: 0, ultima: solas || abiertas ? Date.now() - 3_600_000 : null });
  const archivo = (ruta: string, clase: ArchivoDeIa["clase"], lectores: Lector[] = []): ArchivoDeIa => ({ repositorio: "/simulado", ruta, clase, bytes: 900, estado: lectores.length ? "Nuevo" : "SinIa", lectores });
  const de = (proyecto: number) => {
    if (!todos.has(proyecto))
      todos.set(proyecto, {
        manda: "Archivos",
        archivos: [
          archivo("CLAUDE.md", "Instrucciones", [lee("Claude", "Sola", 12, 1), lee("Codex", "No", 0, 2), lee("Antigravity", "No", null)]),
          archivo("AGENTS.md", "Instrucciones", [lee("Claude", "No", 0), lee("Codex", "No", 0), lee("Antigravity", "Sola", null, 3)]),
          archivo(".claude/agents/traduce.md", "Agente"),
        ],
        propuestas: [propone(proyecto, ".claude/agents/traduce.md", { tipo: "Agente", dato: { nombre: t.agente[0], figura: "triangulo", instrucciones: t.agente[1], tarea: "Implementar", modo: "Auto", ia: null } }, "")],
        por_interpretar: ["AGENTS.md", "CLAUDE.md"],
        tokens: 450,
        dijo_no: false,
        en_marcha: null,
      });
    return todos.get(proyecto)!;
  };
  const propone = (proyecto: number, archivo: string, que: QueDice, cita: string) => ({ id: ++ultimo, proyecto, repositorio: "/simulado", archivo, que, cita, encendida: false, vieja: false });
  return {
    archivosDeIa: async (proyecto) => structuredClone(de(proyecto)),
    async interpretarArchivos(proyecto, ia) {
      const suyo = de(proyecto);
      suyo.en_marcha = ia;
      await new Promise((sigue) => setTimeout(sigue, TARDA));
      if (!suyo.en_marcha) throw { tipo: "Detenida" };
      suyo.en_marcha = null;
      suyo.dijo_no = false;
      suyo.por_interpretar = [];
      suyo.archivos.forEach((a) => a.lectores.length && (a.estado = "Interpretado"));
      suyo.propuestas.push(...t.dice.map(([archivo, que, cita]) => propone(proyecto, archivo, que, cita)));
    },
    async detenerInterpretar(proyecto) {
      de(proyecto).en_marcha = null;
    },
    async noInterpretar(proyecto, no) {
      de(proyecto).dijo_no = no;
    },
    async mandarArchivos(proyecto, manda) {
      const suyo = de(proyecto);
      suyo.manda = manda;
      const claude = suyo.archivos[0]?.lectores.find((l) => l.ia === "Claude");
      if (claude) claude.carga = manda === "Archivos" ? "Sola" : "No";
    },
    async encenderPropuesta(id, encendida) {
      const suya = [...todos.values()].flatMap((d) => d.propuestas).find((p) => p.id === id);
      if (!suya) throw { tipo: "NoExiste" };
      if (encendida && suya.que.tipo === "Agente") await agentes.crearAgente(suya.proyecto, suya.que.dato);
      suya.encendida = encendida;
    },
  };
}
