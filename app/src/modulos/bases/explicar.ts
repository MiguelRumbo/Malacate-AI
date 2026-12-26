import { explicar, textos } from "../../textos/es";

const t = textos.bases;

export const tipoDe = (error: unknown) => ((error ?? {}) as { tipo?: string }).tipo ?? "";

export function explicarBases(error: unknown): string {
  const dato = String((error as { dato?: unknown } | null)?.dato ?? "");
  const tipo = tipoDe(error);
  if (tipo === "Fallo" || tipo === "Base") return t.fallo(dato);
  if (tipo === "NoEntra") return t.noEntra(dato);
  if (tipo === "DatoInvalido") return t.datos[dato] ?? explicar(error);
  return t.errores[tipo] ?? explicar(error);
}
