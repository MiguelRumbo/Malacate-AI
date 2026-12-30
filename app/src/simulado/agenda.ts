import type { Aviso, Cita, Programa, Vigia } from "../contratos";
import type { Puente } from "../puente";
import { textos } from "../textos/es";

type Suyo = Pick<Puente, "agenda" | "crearCita" | "cambiarCita" | "encenderCita" | "quitarCita" | "empezarCita" | "vigias" | "encargarPull" | "soltarPull">;

/** Una agenda en memoria. No empieza nada sola ni abre hilos. */
export function agendaSimulada(avisar: (aviso: Aviso) => void): Suyo {
  let ultimo = 0;
  const nueva = (proyecto: number, programa: Programa): Cita => ({ id: ++ultimo, proyecto, programa: structuredClone(programa), encendida: true, sigue: null, veces: [] });
  const citas = textos.simulado.agenda.map(({ titulo, objetivo, dias, hora, agente }) =>
    nueva(1, { titulo, objetivo, quien: agente === null ? { tipo: "Reparto" } : { tipo: "Agente", dato: agente + 1 }, modo: "Plan", repositorio: null, cuando: { tipo: "Dias", dato: dias }, hora }),
  );
  const una = (id: number) => {
    const cita = citas.find((c) => c.id === id);
    if (!cita) throw { tipo: "NoExiste" };
    return cita;
  };
  const cambio = (cita: Cita) => {
    avisar({ tipo: "Agenda" });
    return structuredClone(cita);
  };
  let vigias: Vigia[] = [];
  return {
    vigias: async () => structuredClone(vigias),
    async encargarPull(proyecto, hilo, numero) {
      const vigia: Vigia = { hilo, proyecto, numero, veces: 0, estado: "Mirando", problema: null };
      vigias = [...vigias.filter((v) => v.hilo !== hilo), vigia];
      avisar({ tipo: "Agenda" });
      return vigia;
    },
    async soltarPull(hilo) {
      vigias = vigias.filter((v) => v.hilo !== hilo);
      avisar({ tipo: "Agenda" });
    },
    agenda: async () => structuredClone(citas),
    async crearCita(proyecto, programa) {
      const cita = nueva(proyecto, programa);
      citas.push(cita);
      return cambio(cita);
    },
    cambiarCita: async (id, programa) => cambio(Object.assign(una(id), { programa: structuredClone(programa) })),
    encenderCita: async (id, encendida) => cambio(Object.assign(una(id), { encendida })),
    async quitarCita(id) {
      citas.splice(citas.indexOf(una(id)), 1);
      avisar({ tipo: "Agenda" });
    },
    async empezarCita(id) {
      const cita = una(id);
      cita.veces.unshift({ cuando: Date.now(), como: { tipo: "Empezo" }, hilo: null });
      return cambio(cita);
    },
  };
}
