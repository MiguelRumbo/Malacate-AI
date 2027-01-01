import type { EstadoComprobacion, MotivoPull, Pull } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";

const t = textos.github;

const noDetiene = (m: MotivoPull) => m.tipo === "Omitidas" || m.tipo === "SinComprobaciones";

function motivo(m: MotivoPull): { titulo: string; corto: string; detalle: string } {
  if (m.tipo === "Fallo" || m.tipo === "NoArrancaron" || m.tipo === "Corren" || m.tipo === "Omitidas") {
    const { titulo, corto, detalle } = t.motivos[m.tipo];
    return { titulo: titulo(m.dato.length), corto: corto(m.dato.length), detalle: detalle(m.dato.map(visible).join(", ")) };
  }
  return t.motivos[m.tipo];
}

/** Lo primero que dice un pull request: si se puede unir y, si no, qué falta. */
export function veredicto(pull: Pull) {
  if (pull.estado !== "Abierto") return { ...t.cerrados[pull.estado], urge: false, listo: false };
  const { listo, motivos } = pull.veredicto;
  const [primero, ...resto] = listo ? [] : motivos.filter((m) => !noDetiene(m)).map(motivo);
  const aparte = motivos.filter(noDetiene).map((m) => motivo(m).detalle);
  const frases = primero ? [primero.detalle, ...resto.map((m) => m.detalle)] : [t.listo.detalle];
  const urge = !listo && motivos.some((m) => ["Fallo", "NoArrancaron", "Choca", "PidenCambios"].includes(m.tipo));
  return { titulo: primero?.titulo ?? t.listo.titulo, corto: primero?.corto ?? t.listo.corto, detalle: [...frases, ...aparte].join(" "), urge, listo };
}

export const comoVa = (estado: EstadoComprobacion) => t.comprobacion[estado];

export function explicarGitHub(error: unknown): string {
  const { tipo, dato } = (error ?? {}) as { tipo?: keyof typeof t.errores; dato?: string };
  const dicho = tipo && t.errores[tipo];
  if (!dicho) return textos.errores.otro;
  return typeof dicho === "function" ? dicho(visible(dato ?? "")) : dicho;
}

/** Lo que alguien escribió en GitHub, dentro de una cerca que su texto no puede cerrar. */
export function citar(pide: string, partes: string[]) {
  const texto = partes.join("\n\n");
  const larga = Math.max(3, ...[...texto.matchAll(/`+/g)].map((m) => m[0].length + 1));
  const cerca = "`".repeat(larga);
  return `${pide}\n\n${t.pasar.aviso}\n\n${cerca}\n${texto}\n${cerca}`;
}
