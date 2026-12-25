import type { Aviso, Corrida, EstadoCorrida, FaltaEnCorrida, Ia, PasoDePipeline, Pipeline, Receta, Tarea } from "../contratos";
import type { Puente } from "../puente";
import { textos } from "../textos/es";

const t = textos.simulado.pipelines;
type Suyas = "pipelines" | "crearPipeline" | "cambiarPipeline" | "quitarPipeline" | "corridas" | "iniciarCorrida" | "aprobarCorrida" | "corregirCorrida" | "repetirCorrida" | "saltarPaso" | "detenerCorrida" | "dejarCorrida";

const deFabrica = (): Receta[] =>
  t.recetas.map(({ nombre, detalle, pasos }) => ({
    nombre,
    detalle,
    pasos: pasos.map((p): PasoDePipeline =>
      typeof p === "string" ? { tipo: p as "Aprobar" | "Publicar" } : { tipo: "Ia", dato: { titulo: p.titulo, instrucciones: p.instrucciones, tarea: p.tarea as Tarea, solo_lectura: p.soloLectura, ia: null } },
    ),
  }));

/** Sin contar las vueltas de una revisión, que aquí nunca pide corregir. */
function sinParar({ pasos }: Receta) {
  const para = pasos.findIndex((p) => p.tipo === "Aprobar" || p.tipo === "Publicar");
  return (para < 0 ? pasos : pasos.slice(0, para)).filter((p) => p.tipo === "Ia").length;
}

/** Pipelines en memoria: cada paso «termina» al segundo y medio. No abre hilos. */
export function pipelinesSimulados(avisar: (aviso: Aviso) => void): Pick<Puente, Suyas> {
  let ultimo = 0;
  const lista: Pipeline[] = [];
  const corridas: Corrida[] = [];
  const estrenados = new Set<number>();
  const buscar = <T extends { id: number }>(todas: T[], id: number) => {
    const una = todas.find((x) => x.id === id);
    if (!una) throw { tipo: "NoExiste" };
    return una;
  };
  const guardar = (c: Corrida, estado: EstadoCorrida) => {
    Object.assign(c, { estado, movida: Date.now() });
    avisar({ tipo: "Corrida", dato: { proyecto: c.proyecto } });
    return structuredClone(c);
  };
  const espera = (que: FaltaEnCorrida): EstadoCorrida => ({ tipo: "Espera", dato: { que, huella: `${++ultimo}`, resumen: t.resumen, cambios: null } });
  const seguir = (c: Corrida, va = c.va + 1) => {
    c.va = va;
    const paso = c.pasos[va];
    if (!paso) return guardar(c, { tipo: "Terminada" });
    if (paso.tipo === "Aprobar") return guardar(c, espera("VistoBueno"));
    if (paso.tipo === "Publicar") return guardar(c, espera("Publicar"));
    const ia: Ia | null = paso.tipo === "Ia" ? (paso.dato.ia ?? (paso.dato.tarea === "Revisar" ? "Codex" : "Claude")) : null;
    setTimeout(() => {
      if (c.va !== va || c.estado.tipo !== "EnMarcha") return;
      c.hechos.push({ paso: va, ia, como: "Bien" });
      seguir(c);
    }, 1500);
    return guardar(c, { tipo: "EnMarcha" });
  };
  const pasar = (id: number, como: "Bien" | "Saltado") => {
    const c = buscar(corridas, id);
    c.hechos.push({ paso: c.va, ia: null, como });
    return seguir(c);
  };
  return {
    async pipelines(proyecto) {
      if (!estrenados.has(proyecto)) {
        estrenados.add(proyecto);
        for (const receta of deFabrica()) lista.push({ id: ++ultimo, proyecto, receta, sin_parar: sinParar(receta) });
      }
      return structuredClone(lista.filter((p) => p.proyecto === proyecto));
    },
    async crearPipeline(proyecto, receta) {
      const nuevo = { id: ++ultimo, proyecto, receta: structuredClone(receta), sin_parar: sinParar(receta) };
      lista.push(nuevo);
      return structuredClone(nuevo);
    },
    async cambiarPipeline(id, receta) {
      Object.assign(buscar(lista, id), { receta: structuredClone(receta), sin_parar: sinParar(receta) });
      return structuredClone(buscar(lista, id));
    },
    async quitarPipeline(id) {
      lista.splice(lista.indexOf(buscar(lista, id)), 1);
    },
    corridas: async (proyecto) => structuredClone(corridas.filter((c) => c.proyecto === proyecto)).reverse(),
    async iniciarCorrida(id, { titulo, objetivo }) {
      const { proyecto, receta } = buscar(lista, id);
      const c: Corrida = { id: ++ultimo, proyecto, pipeline: receta.nombre, titulo, objetivo, pasos: structuredClone(receta.pasos), va: 0, estado: { tipo: "EnMarcha" }, hilo: null, hechos: [], sin_guardar: 0, creada: Date.now(), movida: Date.now() };
      corridas.push(c);
      return seguir(c, 0);
    },
    aprobarCorrida: async (id) => pasar(id, "Bien"),
    async corregirCorrida(id) {
      const c = buscar(corridas, id);
      c.hechos.push({ paso: c.va, ia: null, como: "Corregir" });
      return seguir(c, c.pasos.flatMap((p, i) => (i < c.va && p.tipo === "Ia" && p.dato.tarea !== "Revisar" ? [i] : [])).at(-1) ?? 0);
    },
    repetirCorrida: async (id) => seguir(buscar(corridas, id), buscar(corridas, id).va),
    saltarPaso: async (id) => pasar(id, "Saltado"),
    async detenerCorrida(id) {
      guardar(buscar(corridas, id), { tipo: "Detenida", dato: { tipo: "Cortado" } });
    },
    dejarCorrida: async (id) => guardar(buscar(corridas, id), { tipo: "Dejada" }),
  };
}
