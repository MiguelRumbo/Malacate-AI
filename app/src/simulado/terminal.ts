import type { Puente } from "../puente";
import { textos } from "../textos/es";

const PIDE = "malacate $ ";

/** Una terminal inventada: repite lo que se escribe y no corre nada. */
export function terminalSimulada(): Pick<Puente, "abrirTerminal" | "leerTerminal" | "escribirTerminal" | "ajustarTerminal" | "cerrarTerminal"> {
  const salidas = new Map<number, string>();
  const de = (hilo: number) => {
    const suya = salidas.get(hilo);
    if (suya === undefined) throw { tipo: "NoExiste" };
    return suya;
  };
  return {
    abrirTerminal: async (hilo) => void (salidas.has(hilo) || salidas.set(hilo, PIDE)),
    async leerTerminal(hilo, desde) {
      while (de(hilo).length <= desde) await new Promise((r) => setTimeout(r, 60));
      return { texto: de(hilo).slice(desde), hasta: de(hilo).length, fin: false };
    },
    escribirTerminal: async (hilo, texto) => void salidas.set(hilo, de(hilo) + texto.replace(/\r/g, `\r\n${textos.simulado.terminal}\r\n${PIDE}`)),
    ajustarTerminal: async () => {},
    cerrarTerminal: async (hilo) => void salidas.delete(hilo),
  };
}
