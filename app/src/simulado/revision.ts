import type { Cambio, Cambios, Copia, Detalle, EnMapa, EnCola, Envio, Hilo, Linea, Mapa, Nota, Periodo, Sobre } from "../contratos";
import { textos } from "../textos/es";

const t = textos.simulado.revision;
const DIA = 86_400_000;

/** `+`, `-` o espacio al principio, como en un parche. */
function lineas(texto: readonly string[], antes = 20, ahora = 20): Linea[] {
  return texto.map((l) => {
    const clase = l[0] === "+" ? "Mas" : l[0] === "-" ? "Menos" : "Igual";
    return { clase, antes: clase === "Mas" ? null : antes++, ahora: clase === "Menos" ? null : ahora++, texto: l.slice(1) };
  });
}

/** Cambios, mapa y notas inventados. */
export function revisionSimulada(copias: Copia[], hilos: Map<number, Hilo>, enviar: (hilo: number, envio: Envio) => Promise<EnCola>) {
  const uno = (ruta: string, clase: Cambio["clase"], mas: number | null, menos: number | null, antes: string | null = null): Cambio => ({ ruta, antes, clase, mas, menos });
  const contenido = new Map<string, Detalle>([
    [t.confirmar, { tipo: "Texto", dato: [lineas(t.confirmarLineas)] }],
    [t.pagar, { tipo: "Texto", dato: [lineas(t.pagarLineas, 8, 8), lineas(t.pagarOtras, 61, 63)] }],
    [t.logotipo, { tipo: "Binario" }],
  ]);
  const todos = [uno(t.confirmar, "Cambiado", 3, 1), uno(t.pagar, "Cambiado", 4, 1), uno(t.logotipo, "Nuevo", null, null), uno(t.prueba, "Nuevo", 2, 0), uno(t.movido, "Movido", 0, 0, t.movidoAntes), uno(t.quitado, "Borrado", 0, 2)];
  let notas: Nota[] = [];
  let numero = 0;

  return {
    async cambios(_hilo: number, periodo: Periodo): Promise<Cambios> {
      const archivos = periodo === "TodoElHilo" ? todos : todos.slice(0, 3);
      return { archivos: structuredClone(archivos), total: archivos.length };
    },
    async detalle(_hilo: number, _periodo: Periodo, ruta: string): Promise<Detalle> {
      const suyo = contenido.get(ruta);
      if (suyo) return structuredClone(suyo);
      if (ruta === t.prueba) return { tipo: "Texto", dato: [lineas(t.pruebaLineas, 0, 1)] };
      return { tipo: "Texto", dato: ruta === t.quitado ? [lineas(t.quitadoLineas, 1, 0)] : [] };
    },
    archivos: async () => [...t.archivos, ...todos.filter((c) => c.clase !== "Borrado").map((c) => c.ruta)].sort(),
    async archivo(_hilo: number, ruta: string): Promise<Detalle> {
      if (ruta === t.logotipo) return { tipo: "Binario" };
      return { tipo: "Texto", dato: [lineas(ruta === t.confirmar ? t.confirmarLineas.filter((l) => l[0] !== "-").map((l) => ` ${l.slice(1)}`) : t.cualquiera, 1, 1)] };
    },
    async mapa(proyecto: number): Promise<Mapa[]> {
      const ahora = Date.now();
      if (proyecto !== 1) return [{ repositorio: "", publicado: null, trabajos: [] }];
      const trabajos = copias.map((c, i): EnMapa => {
        const hilo = [...hilos.values()].find((h) => h.copia === c.carpeta);
        const hasta = c.movida ?? ahora;
        const desde = hasta - (i + 1) * 1.4 * DIA;
        const sana = c.estado.tipo === "Sana";
        return {
          carpeta: c.carpeta,
          rama: c.rama,
          hilo: hilo?.id ?? null,
          copia: c.estado,
          desde,
          hasta,
          tramos: hilo?.ia ? [{ ia: hilo.antes ?? hilo.ia, desde }, ...(hilo.antes ? [{ ia: hilo.ia, desde: desde + 0.5 * (hasta - desde) }] : [])] : i === 1 ? [{ ia: "Claude", desde }, { ia: "Codex", desde: desde + 0.6 * (hasta - desde) }] : [{ ia: i ? "Codex" : "Claude", desde }],
          union: sana ? { adelante: i + 1, unida: false, choca: i === 1 ? [t.pagar] : [] } : null,
        };
      });
      return [{
        repositorio: "",
        publicado: { rama: "origin/main", commit: "7ad7f6c", fechas: [0.2, 1.5, 3.1, 5.8].map((d) => ahora - d * DIA), remoto: true },
        trabajos: trabajos.sort((a, b) => a.desde - b.desde),
      }];
    },
    notas: async (hilo: number) => structuredClone(notas.filter((n) => n.hilo === hilo)),
    async anotar(hilo: number, sobre: Sobre, texto: string): Promise<Nota> {
      if (!texto.trim()) throw { tipo: "TextoVacio" };
      const nota = { id: ++numero, hilo, sobre, texto: texto.trim(), creada: Date.now() };
      notas.push(nota);
      return structuredClone(nota);
    },
    async cambiarNota(id: number, texto: string): Promise<Nota> {
      const nota = notas.find((n) => n.id === id);
      if (!nota) throw { tipo: "NoExiste" };
      if (!texto.trim()) throw { tipo: "TextoVacio" };
      nota.texto = texto.trim();
      return structuredClone(nota);
    },
    quitarNota: async (id: number) => void (notas = notas.filter((n) => n.id !== id)),
    async enviarNotas(hilo: number, envio: Envio): Promise<EnCola> {
      const suyas = notas.filter((n) => n.hilo === hilo);
      if (!suyas.length) throw { tipo: "TextoVacio" };
      const texto = [envio.texto, t.mensaje, ...suyas.map((n, i) => `${i + 1}. ${n.sobre.tipo === "Linea" ? `${n.sobre.dato.ruta}, línea ${n.sobre.dato.numero}` : n.sobre.dato.nombre}: ${n.texto}`)];
      const enCola = await enviar(hilo, { ...envio, texto: texto.filter(Boolean).join("\n\n") });
      notas = notas.filter((n) => n.hilo !== hilo);
      return enCola;
    },
  };
}
