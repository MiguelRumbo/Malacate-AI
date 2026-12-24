import type { Aviso, Candidata, Comparacion, Letra, Preferencia } from "../contratos";
import type { Puente } from "../puente";
import { textos } from "../textos/es";

const t = textos.simulado.comparar;
type Suyas = "comparar" | "comparaciones" | "unaComparacion" | "detalleComparado" | "detenerComparacion" | "seguirComparacion" | "elegirComparada";

/** Comparaciones inventadas: las dos «terminan» a los pocos segundos. */
export function comparacionesSimuladas(avisar: (aviso: Aviso) => void): Pick<Puente, Suyas> {
  const todas = new Map<number, { datos: Comparacion; ias: Record<Letra, Preferencia>; conRegla: Letra }>();
  const partes = (): Candidata[] =>
    (["A", "B"] as const).map((letra) => ({
      letra,
      falla: null,
      resumen: t[letra].resumen,
      cambios: { archivos: t[letra].archivos.map(([ruta, mas, menos]) => ({ ruta, mas, menos, antes: null, clase: menos ? "Cambiado" : "Nuevo" })), total: t[letra].archivos.length },
      quien: null,
      hilo: null,
      con_regla: null,
    }));
  const de = (id: number) => {
    const suya = todas.get(id);
    if (!suya) throw { tipo: "NoExiste" };
    return suya;
  };
  const acabar = (id: number) => {
    const { datos } = de(id);
    Object.assign(datos, { en_marcha: false, partes: partes() });
    avisar({ tipo: "Comparacion", dato: { proyecto: datos.proyecto } });
  };
  return {
    async comparar(proyecto, { titulo, objetivo, ias, ensaya }) {
      const id = todas.size + 1;
      const primera = Math.random() < 0.5;
      const [a, b] = primera ? ias : [ias[1], ias[0]];
      const datos: Comparacion = { id, proyecto, titulo, objetivo, creada: Date.now(), sin_guardar: 0, en_marcha: true, piden: [], partes: [], eleccion: null, ensaya };
      todas.set(id, { datos, ias: { A: a, B: b }, conRegla: primera ? "A" : "B" });
      setTimeout(() => acabar(id), 2500);
      return structuredClone(datos);
    },
    comparaciones: async (proyecto) => structuredClone([...todas.values()].map((c) => c.datos).filter((c) => c.proyecto === proyecto && !c.eleccion)),
    unaComparacion: async (id) => structuredClone(de(id).datos),
    detalleComparado: async (_id, letra, archivo) => ({
      tipo: "Texto",
      dato: [t.lineas.map((texto, i) => ({ clase: "Mas", antes: null, ahora: i + 1, texto: `${texto} // ${letra}${archivo + 1}` }))],
    }),
    detenerComparacion: async (id) => acabar(id),
    seguirComparacion: async () => {},
    async elegirComparada(id, eleccion) {
      const { datos, ias, conRegla } = de(id);
      datos.eleccion = eleccion;
      datos.partes = datos.partes.map((p) => ({ ...p, quien: ias[p.letra], con_regla: datos.ensaya && p.letra === conRegla }));
      avisar({ tipo: "Comparacion", dato: { proyecto: datos.proyecto } });
      return structuredClone(datos);
    },
  };
}
