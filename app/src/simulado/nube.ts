import type { Ia, Mandado } from "../contratos";
import type { Puente } from "../puente";

type Suyo = { [K in keyof Puente as K extends `nube${string}` ? K : never]: Puente[K] };

/** Sin programas ni internet: guarda lo que se manda y nada más. */
export function nubeSimulada(): Suyo {
  const permitidas = new Set<Ia>();
  let mandados: Mandado[] = [];
  return {
    nubeRevisar: async () => ({ repositorio: "ejemplo/tienda-ceiba", publico: false, rama: "hilo/pago-con-tarjeta", commit: "c1", sin_guardar: 0, ias: ["Claude", "Codex"], permitidas: [...permitidas] }),
    nubePermitir: async (_, ia, si) => void (si ? permitidas.add(ia) : permitidas.delete(ia)),
    async nubeMandar(_, hilo, { ia, encargo }) {
      const uno: Mandado = { id: mandados.length + 1, hilo, ia, encargo, rama: "hilo/pago-con-tarjeta", enlace: null, cuando: Date.now() };
      mandados = [uno, ...mandados];
      return uno;
    },
    nubeMandados: async () => mandados,
    nubeOlvidar: async (id) => void (mandados = mandados.filter((m) => m.id !== id)),
    nubeVer: async () => {},
  };
}
