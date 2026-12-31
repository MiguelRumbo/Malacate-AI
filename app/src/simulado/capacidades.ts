import type { Capacidad, Conector, ConectorDeCuenta, Ia, Skill } from "../contratos";
import type { Puente } from "../puente";
import { textos } from "../textos/es";

type Suyo = Pick<Puente, "conectores" | "crearConector" | "cambiarConector" | "encenderConector" | "apagarConector" | "skills" | "elegirSkill" | "sumarHallada" | "quitarCapacidad" | "repartirCapacidad" | "enTuEquipo" | "traerAgente" | "deCuenta" | "buscarDeCuenta" | "usarDeCuenta">;

/** Integraciones en memoria, para ver la app sin su motor. */
export function capacidadesSimuladas(): Suyo {
  let ultimo = 0;
  const conectores: Conector[] = [];
  const skills: Skill[] = [];
  const deCuenta: ConectorDeCuenta[] = [];
  const usan = new Map<string, Ia[]>();
  const llave = (proyecto: number, { tipo, dato }: Capacidad) => `${proyecto} ${tipo} ${dato}`;
  const de = (proyecto: number, tipo: Capacidad["tipo"], id: number) => usan.get(llave(proyecto, { tipo, dato: id })) ?? [];
  const suyo = (id: number) => {
    const conector = conectores.find((c) => c.id === id);
    if (!conector) throw { tipo: "NoExiste" };
    return conector;
  };
  const sumar = (proyecto: number, nombre: string, ias: Ia[]) => {
    if (skills.some((s) => s.nombre === nombre)) throw { tipo: "YaEsta" };
    const id = ++ultimo;
    skills.push({ id, nombre, detalle: textos.simulado.skill, programas: false, ias: [] });
    usan.set(llave(proyecto, { tipo: "Skill", dato: id }), ias);
    return id;
  };
  return {
    conectores: async (proyecto) => conectores.map((c) => ({ ...structuredClone(c), ias: de(proyecto, "Conector", c.id) })),
    async crearConector(proyecto, ficha, ias) {
      if (conectores.some((c) => c.ficha.nombre.toLowerCase() === ficha.nombre.trim().toLowerCase())) throw { tipo: "YaEsta" };
      const id = ++ultimo;
      conectores.push({ id, ficha: structuredClone(ficha), estado: { tipo: "Apagado" }, herramientas: [], ias: [] });
      usan.set(llave(proyecto, { tipo: "Conector", dato: id }), ias);
      return id;
    },
    async cambiarConector(id, ficha) {
      Object.assign(suyo(id), { ficha: structuredClone(ficha), estado: { tipo: "Apagado" } });
    },
    async encenderConector(_, id) {
      Object.assign(suyo(id), { estado: { tipo: "Listo" }, herramientas: textos.simulado.herramientas.map(([nombre, detalle]) => ({ nombre, detalle })) });
    },
    async apagarConector(id) {
      suyo(id).estado = { tipo: "Apagado" };
    },
    skills: async (proyecto) => skills.map((s) => ({ ...s, ias: de(proyecto, "Skill", s.id) })),
    elegirSkill: async (proyecto, ias) => sumar(proyecto, textos.simulado.nombreSkill, ias),
    sumarHallada: async (proyecto, _ia, nombre, ias) => sumar(proyecto, nombre, ias),
    async quitarCapacidad({ tipo, dato }) {
      const lista: { id: number }[] = tipo === "Skill" ? skills : conectores;
      const donde = lista.findIndex((x) => x.id === dato);
      if (donde < 0) throw { tipo: "NoExiste" };
      lista.splice(donde, 1);
    },
    async repartirCapacidad(proyecto, cual, ias) {
      usan.set(llave(proyecto, cual), ias);
    },
    enTuEquipo: async () => textos.simulado.trae.map(([ia, clase, nombre, detalle, plugin, llega, cuenta = false]) => ({ ia, clase, nombre, detalle, plugin, llega, ficha: null, cuenta })),
    traerAgente: async () => {},
    deCuenta: async () => structuredClone(deCuenta),
    async buscarDeCuenta() {
      if (!deCuenta.length) deCuenta.push(...textos.simulado.cuenta.map(([ia, nombre, listo]) => ({ ia, id: nombre, nombre, listo, usa: false })));
      return [];
    },
    async usarDeCuenta(_, ia, id, si) {
      const suyo = deCuenta.find((c) => c.ia === ia && c.id === id);
      if (!suyo) throw { tipo: "NoExiste" };
      suyo.usa = si;
    },
  };
}
