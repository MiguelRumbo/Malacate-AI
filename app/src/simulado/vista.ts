import type { Vista } from "../contratos";
import type { Puente } from "../puente";
import { textos } from "../textos/es";

/** Sin ventana: al pedir señalar, contesta con un botón inventado. */
export function vistaSimulada(): { [K in keyof Puente as K extends `vista${string}` | `${string}Pagina` | "paginaDeIa" ? K : never]: Puente[K] } {
  const cerrada: Vista = { pagina: null, senalando: false, senalado: null, detenida: null };
  let vista = cerrada;
  return {
    vistaFoto: async () => null,
    vistaServidores: async () => [3000, 5173],
    async vistaAbrir(direccion) {
      const pagina = /^\d+$/.test(direccion) ? `http://localhost:${direccion}/` : direccion;
      if (!/^http:\/\/localhost\b/.test(pagina)) throw { tipo: "Afuera" };
      return (vista = { ...cerrada, pagina });
    },
    vistaSenalar: async (senalar) => void (vista = { ...vista, senalando: senalar }),
    async vistaLeer() {
      const { senalando, pagina } = vista;
      vista = { ...vista, senalando: false };
      return { ...vista, senalado: senalando && pagina ? { pagina, ...textos.simulado.vista } : null };
    },
    vistaRecargar: async () => {},
    vistaCerrar: async () => void (vista = cerrada),
    paginaDeIa: async () => null,
    tomarPagina: async () => {},
    cerrarPagina: async () => {},
  };
}
