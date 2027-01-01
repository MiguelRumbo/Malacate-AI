import { BookOpen, GitPullRequestArrow, Hand, SquareTerminal, UserCheck, Wrench, type LucideIcon } from "lucide-react";
import type { Corrida, Hilo, PasoDePipeline } from "../../contratos";
import { explicar, textos } from "../../textos/es";
import type { Marca } from "../../ui/estados";

const t = textos.pipelines;

export const nombrePaso = (p: PasoDePipeline) => (p.tipo === "Ia" ? p.dato.titulo : t.pasos[p.tipo]);

/** Si falta la persona. Un hilo detenido ya lo dice él. */
export const pide = ({ estado: e }: Corrida) => e.tipo === "Espera" || (e.tipo === "Detenida" && e.dato.tipo !== "Hilo");

export const sigue = ({ estado: e }: Corrida) => e.tipo !== "Terminada" && e.tipo !== "Dejada";

/** Cómo va, en una marca y pocas palabras. */
export function comoVa(c: Corrida, hilo?: Hilo): { marca: Marca; texto: string } {
  const e = c.estado;
  const paso = c.pasos[c.va];
  const nombre = paso ? nombrePaso(paso) : "";
  if (e.tipo === "Espera") return { marca: "teNecesita", texto: t.falta[e.dato.que] };
  if (e.tipo === "Detenida") return { marca: "detenido", texto: t.detenida(nombre) };
  if (e.tipo === "Terminada") return { marca: "terminado", texto: c.hechos.some((h) => h.paso === c.pasos.length - 1 && c.pasos[h.paso]?.tipo === "Publicar" && h.como === "Bien") ? t.publicada : t.terminada };
  if (e.tipo === "Dejada") return { marca: "quieto", texto: t.dejada };
  if (hilo?.estado.tipo === "EsperaPermiso") return { marca: "teNecesita", texto: textos.estados.teNecesita };
  return { marca: "trabajando", texto: t.enPaso(nombre) };
}

export function explicarPipeline(error: unknown): string {
  const errores: Record<string, string> = t.errores;
  return errores[(error as { tipo?: string } | null)?.tipo ?? ""] ?? explicar(error);
}

type ClaseDePaso = "lee" | "hace" | "revisa" | "Aprobar" | "Comprobar" | "Publicar";
export const ICONO_DE_PASO: Record<ClaseDePaso, LucideIcon> = { lee: BookOpen, hace: Wrench, revisa: UserCheck, Aprobar: Hand, Comprobar: SquareTerminal, Publicar: GitPullRequestArrow };
export const iconoDe = (p: PasoDePipeline): ClaseDePaso => (p.tipo !== "Ia" ? p.tipo : p.dato.tarea === "Revisar" ? "revisa" : p.dato.solo_lectura ? "lee" : "hace");
